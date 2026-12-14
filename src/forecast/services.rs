use chrono::NaiveDate;
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;

use tracing::warn;

use crate::config::{LocationConfig, PVSystemConfig};
use crate::db::models::WeatherHourInput;
use crate::error::{AppError, AppResult};

pub const OPEN_METEO_URL: &str = "https://api.open-meteo.com/v1/forecast";
pub const FORECAST_SOLAR_URL: &str = "https://api.forecast.solar/estimate";
/// Max days to request per Forecast.Solar call (today + up to 7 ahead).
///
/// The DB layer (`save_forecast_solar`) persists every date contained in the
/// response payload, so pre-fetching future days on each hourly run means a
/// single-day API outage no longer creates permanent gaps in the forecast
/// archive (the API cannot serve past dates - see doc.forecast.solar).
/// The public (keyless) tier may serve fewer days; if the `limit` parameter
/// is rejected we transparently retry with the plain URL.
pub const FORECAST_SOLAR_LIMIT_DAYS: u8 = 8;

pub async fn fetch_open_meteo(
    client: &Client,
    location: &LocationConfig,
    pv: &PVSystemConfig,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> AppResult<Vec<WeatherHourInput>> {
    let om_azimuth = (pv.surface_azimuth.rem_euclid(360.0)) - 180.0;
    let params = [
        ("latitude", location.latitude.to_string()),
        ("longitude", location.longitude.to_string()),
        (
            "hourly",
            "temperature_2m,precipitation_probability,cloud_cover,cloud_cover_low,cloud_cover_mid,cloud_cover_high,wind_speed_10m,wind_direction_10m,wind_speed_80m,wind_direction_80m,wind_speed_120m,wind_direction_120m,shortwave_radiation,direct_normal_irradiance,diffuse_radiation,global_tilted_irradiance,snowfall,snow_depth".to_string(),
        ),
        ("wind_speed_unit", "ms".to_string()),
        ("tilt", pv.surface_tilt.to_string()),
        ("azimuth", om_azimuth.to_string()),
        ("start_date", start_date.format("%Y-%m-%d").to_string()),
        ("end_date", end_date.format("%Y-%m-%d").to_string()),
        ("timezone", location.timezone.clone()),
    ];

    let resp = client
        .get(OPEN_METEO_URL)
        .query(&params)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| AppError::External(format!("Open-Meteo request failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::External(format!(
            "Open-Meteo returned HTTP {}",
            resp.status()
        )));
    }

    let payload: Value = resp
        .json()
        .await
        .map_err(|e| AppError::External(format!("Open-Meteo JSON error: {e}")))?;

    let hourly = payload
        .get("hourly")
        .and_then(|v| v.as_object())
        .ok_or_else(|| AppError::External("Open-Meteo payload missing 'hourly'".to_string()))?;

    let times = hourly
        .get("time")
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::External("Open-Meteo payload missing 'hourly.time'".to_string()))?;

    let get_f64 = |key: &str, idx: usize| -> Option<f64> {
        hourly
            .get(key)
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.get(idx))
            .and_then(|v| v.as_f64())
    };
    let get_i32 = |key: &str, idx: usize| -> Option<i32> {
        hourly
            .get(key)
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.get(idx))
            .and_then(|v| v.as_i64())
            .map(|x| x as i32)
    };

    let mut out = Vec::with_capacity(times.len());
    for (idx, t_val) in times.iter().enumerate() {
        let Some(t_str) = t_val.as_str() else {
            continue;
        };
        out.push(WeatherHourInput {
            time: t_str.to_string(),
            temperature_2m: get_f64("temperature_2m", idx),
            precipitation_probability: get_f64("precipitation_probability", idx),
            cloud_cover: get_i32("cloud_cover", idx),
            cloud_cover_low: get_i32("cloud_cover_low", idx),
            cloud_cover_mid: get_i32("cloud_cover_mid", idx),
            cloud_cover_high: get_i32("cloud_cover_high", idx),
            wind_speed_10m: get_f64("wind_speed_10m", idx),
            wind_direction_10m: get_f64("wind_direction_10m", idx),
            wind_speed_80m: get_f64("wind_speed_80m", idx),
            wind_direction_80m: get_f64("wind_direction_80m", idx),
            wind_speed_120m: get_f64("wind_speed_120m", idx),
            wind_direction_120m: get_f64("wind_direction_120m", idx),
            shortwave_radiation: get_f64("shortwave_radiation", idx),
            direct_normal_irradiance: get_f64("direct_normal_irradiance", idx),
            diffuse_radiation: get_f64("diffuse_radiation", idx),
            global_tilted_irradiance: get_f64("global_tilted_irradiance", idx),
            snowfall: get_f64("snowfall", idx),
            snow_depth: get_f64("snow_depth", idx),
        });
    }
    Ok(out)
}

/// Build a Forecast.Solar estimate URL.
///
/// Compass azimuth is translated to the API convention (-180..180, 0 = south)
/// exactly as before: `rem_euclid(360) - 180`. `limit_days: None` omits the
/// `limit` query parameter (plain today+tomorrow call).
pub fn forecast_solar_url(
    location: &LocationConfig,
    pv: &PVSystemConfig,
    limit_days: Option<u8>,
) -> String {
    let fs_az = (pv.surface_azimuth.rem_euclid(360.0)) - 180.0;
    let base = format!(
        "{FORECAST_SOLAR_URL}/{:.6}/{:.6}/{}/{}/{}",
        location.latitude, location.longitude, pv.surface_tilt, fs_az, pv.capacity_kw
    );
    match limit_days {
        Some(days) => format!("{base}?limit={}", days.clamp(1, 8)),
        None => base,
    }
}

async fn fetch_forecast_solar_url(client: &Client, url: &str) -> AppResult<Value> {
    let resp = client
        .get(url)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|e| AppError::External(format!("Forecast.Solar request failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::External(format!(
            "Forecast.Solar returned HTTP {}",
            resp.status()
        )));
    }

    let payload: Value = resp
        .json()
        .await
        .map_err(|e| AppError::External(format!("Forecast.Solar JSON error: {e}")))?;

    payload
        .get("result")
        .cloned()
        .ok_or_else(|| AppError::External("Forecast.Solar payload missing 'result'".to_string()))
}

pub async fn fetch_forecast_solar(
    client: &Client,
    location: &LocationConfig,
    pv: &PVSystemConfig,
) -> AppResult<Value> {
    let limited = forecast_solar_url(location, pv, Some(FORECAST_SOLAR_LIMIT_DAYS));
    match fetch_forecast_solar_url(client, &limited).await {
        Ok(result) => Ok(result),
        Err(e) => {
            warn!(
                "Forecast.Solar prefetch (limit={FORECAST_SOLAR_LIMIT_DAYS}) failed ({e}); \
                 retrying without limit"
            );
            let plain = forecast_solar_url(location, pv, None);
            fetch_forecast_solar_url(client, &plain).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LocationConfig, PVSystemConfig};

    fn loc() -> LocationConfig {
        LocationConfig {
            latitude: 49.500000,
            longitude: 10.500000,
            timezone: "Europe/Warsaw".to_string(),
        }
    }

    fn pv() -> PVSystemConfig {
        PVSystemConfig {
            capacity_kw: 6.37,
            surface_tilt: 40.0,
            surface_azimuth: 225.0,
        }
    }

    #[test]
    fn converts_compass_azimuth_and_appends_limit() {
        let url = forecast_solar_url(&loc(), &pv(), Some(8));
        assert_eq!(
            url,
            "https://api.forecast.solar/estimate/49.500000/10.500000/40/45/6.37?limit=8"
        );
    }

    #[test]
    fn clamps_limit_to_documented_api_range() {
        assert!(forecast_solar_url(&loc(), &pv(), Some(99)).ends_with("?limit=8"));
        assert!(forecast_solar_url(&loc(), &pv(), Some(0)).ends_with("?limit=1"));
    }

    #[test]
    fn plain_url_has_no_query_string() {
        let url = forecast_solar_url(&loc(), &pv(), None);
        assert!(url.starts_with("https://api.forecast.solar/estimate/"));
        assert!(!url.contains('?'));
    }
}
