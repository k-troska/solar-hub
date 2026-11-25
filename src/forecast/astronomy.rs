use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use serde::Serialize;

use crate::config::LocationConfig;
use crate::db::models::WeatherHourInput;

#[derive(Debug, Clone, Serialize)]
pub struct FetchTimeInfo {
    pub date: String,
    pub sunrise: String,
    pub sunset: String,
    pub fetch_time: String,
    pub minutes_after_sunset: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct SolarPosition {
    pub apparent_zenith: f64,
    pub azimuth: f64,
}

pub fn parse_tz(tz_str: &str) -> Tz {
    tz_str.parse::<Tz>().unwrap_or(chrono_tz::UTC)
}

/// NOAA solar position (zenith and azimuth in degrees, 0=N, 90=E, 180=S, 270=W).
pub fn solar_position(dt_utc: DateTime<Utc>, lat_deg: f64, lon_deg: f64) -> SolarPosition {
    let jd = (dt_utc.timestamp() as f64) / 86400.0 + 2440587.5;
    let jc = (jd - 2451545.0) / 36525.0;

    let l0 = (280.46646 + jc * (36000.76983 + jc * 0.0003032)).rem_euclid(360.0);
    let m = (357.52911 + jc * (35999.05029 - 0.0001537 * jc)).rem_euclid(360.0);
    let m_rad = m.to_radians();
    let e = 0.016708634 - jc * (0.000042037 + 0.0000001267 * jc);

    let eq_center = m_rad.sin() * (1.914602 - jc * (0.004817 + 0.000014 * jc))
        + (2.0 * m_rad).sin() * (0.019993 - 0.000101 * jc)
        + (3.0 * m_rad).sin() * 0.000289;

    let sun_true_lon = l0 + eq_center;
    let omega = (125.04 - 1934.136 * jc).to_radians();
    let sun_app_lon = sun_true_lon - 0.00569 - 0.00478 * omega.sin();

    let mean_obliq = 23.0 + (26.0 + (21.448 - jc * (46.815 + jc * (0.00059 - jc * 0.001813))) / 60.0) / 60.0;
    let obliq_corr = mean_obliq + 0.00256 * omega.cos();
    let obliq_rad = obliq_corr.to_radians();
    let app_lon_rad = sun_app_lon.to_radians();

    let decl_rad = (obliq_rad.sin() * app_lon_rad.sin()).asin();

    let y = (obliq_rad / 2.0).tan().powi(2);
    let l0_rad = l0.to_radians();
    let eq_time = 4.0
        * (y * (2.0 * l0_rad).sin()
            - 2.0 * e * m_rad.sin()
            + 4.0 * e * y * m_rad.sin() * (2.0 * l0_rad).cos()
            - 0.5 * y * y * (4.0 * l0_rad).sin()
            - 1.25 * e * e * (2.0 * m_rad).sin())
        .to_degrees();

    let mins_utc = (dt_utc.timestamp().rem_euclid(86400)) as f64 / 60.0;
    let true_solar_time = (mins_utc + eq_time + 4.0 * lon_deg).rem_euclid(1440.0);
    let hour_angle = if true_solar_time / 4.0 < 0.0 {
        true_solar_time / 4.0 + 180.0
    } else {
        true_solar_time / 4.0 - 180.0
    };
    let ha_rad = hour_angle.to_radians();
    let lat_rad = lat_deg.to_radians();

    let cos_zenith = (lat_rad.sin() * decl_rad.sin() + lat_rad.cos() * decl_rad.cos() * ha_rad.cos())
        .clamp(-1.0, 1.0);
    let zenith_deg = cos_zenith.acos().to_degrees();
    let elev_deg = 90.0 - zenith_deg;

    // Approximate atmospheric refraction
    let refraction = if elev_deg > 85.0 {
        0.0
    } else if elev_deg > 5.0 {
        let te = elev_deg.to_radians().tan();
        (58.1 / te - 0.07 / te.powi(3) + 0.000086 / te.powi(5)) / 3600.0
    } else if elev_deg > -0.575 {
        (1735.0 + elev_deg * (-518.2 + elev_deg * (103.4 + elev_deg * (-12.79 + elev_deg * 0.711))))
            / 3600.0
    } else {
        (-20.774 / elev_deg.to_radians().tan()) / 3600.0
    };
    let apparent_zenith = (zenith_deg - refraction).clamp(0.0, 180.0);

    let zen_rad = zenith_deg.to_radians();
    let denom = lat_rad.cos() * zen_rad.sin();
    let azimuth = if denom.abs() < 1e-9 {
        180.0
    } else {
        let arg = ((lat_rad.sin() * cos_zenith - decl_rad.sin()) / denom).clamp(-1.0, 1.0);
        let base = arg.acos().to_degrees();
        if hour_angle > 0.0 {
            (base + 180.0).rem_euclid(360.0)
        } else {
            (540.0 - base).rem_euclid(360.0)
        }
    };

    SolarPosition {
        apparent_zenith,
        azimuth,
    }
}

/// NOAA sunrise/sunset calculation for `date` in `tz_str`.
pub fn get_sunrise_sunset(
    latitude: f64,
    longitude: f64,
    date: NaiveDate,
    timezone_str: &str,
) -> (DateTime<Tz>, DateTime<Tz>) {
    let tz = parse_tz(timezone_str);
    let noon_utc = Utc
        .from_utc_datetime(&date.and_hms_opt(12, 0, 0).unwrap());
    let jd = (noon_utc.timestamp() as f64) / 86400.0 + 2440587.5;
    let jc = (jd - 2451545.0) / 36525.0;

    let l0 = (280.46646 + jc * (36000.76983 + jc * 0.0003032)).rem_euclid(360.0);
    let m = (357.52911 + jc * (35999.05029 - 0.0001537 * jc)).rem_euclid(360.0);
    let m_rad = m.to_radians();
    let e = 0.016708634 - jc * (0.000042037 + 0.0000001267 * jc);
    let eq_center = m_rad.sin() * (1.914602 - jc * (0.004817 + 0.000014 * jc))
        + (2.0 * m_rad).sin() * (0.019993 - 0.000101 * jc)
        + (3.0 * m_rad).sin() * 0.000289;
    let sun_app_lon = l0 + eq_center - 0.00569 - 0.00478 * (125.04 - 1934.136 * jc).to_radians().sin();
    let mean_obliq = 23.0 + (26.0 + (21.448 - jc * 46.815) / 60.0) / 60.0;
    let obliq_rad = (mean_obliq + 0.00256 * (125.04 - 1934.136 * jc).to_radians().cos()).to_radians();
    let decl_rad = (obliq_rad.sin() * sun_app_lon.to_radians().sin()).asin();

    let y = (obliq_rad / 2.0).tan().powi(2);
    let l0_rad = l0.to_radians();
    let eq_time = 4.0
        * (y * (2.0 * l0_rad).sin()
            - 2.0 * e * m_rad.sin()
            + 4.0 * e * y * m_rad.sin() * (2.0 * l0_rad).cos()
            - 0.5 * y * y * (4.0 * l0_rad).sin()
            - 1.25 * e * e * (2.0 * m_rad).sin())
        .to_degrees();

    let lat_rad = latitude.to_radians();
    let cos_ha = ((90.833f64.to_radians().cos() / (lat_rad.cos() * decl_rad.cos()))
        - lat_rad.tan() * decl_rad.tan())
        .clamp(-1.0, 1.0);
    let ha_deg = cos_ha.acos().to_degrees();

    let solar_noon_utc_min = 720.0 - 4.0 * longitude - eq_time;
    let sunrise_utc_min = solar_noon_utc_min - ha_deg * 4.0;
    let sunset_utc_min = solar_noon_utc_min + ha_deg * 4.0;

    let day_start_utc = Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap());
    let sr_utc = day_start_utc + Duration::seconds((sunrise_utc_min * 60.0).round() as i64);
    let ss_utc = day_start_utc + Duration::seconds((sunset_utc_min * 60.0).round() as i64);

    (sr_utc.with_timezone(&tz), ss_utc.with_timezone(&tz))
}

pub fn calculate_fetch_time(
    location: &LocationConfig,
    target_date: Option<NaiveDate>,
    minutes_after_sunset: i64,
) -> FetchTimeInfo {
    let tz = parse_tz(&location.timezone);
    let day = target_date.unwrap_or_else(|| Utc::now().with_timezone(&tz).date_naive());
    let (sr, ss) = get_sunrise_sunset(location.latitude, location.longitude, day, &location.timezone);

    let mut fetch_dt = ss + Duration::minutes(minutes_after_sunset);
    let max_dt = ss
        .date_naive()
        .and_hms_opt(23, 59, 0)
        .and_then(|ndt| tz.from_local_datetime(&ndt).single())
        .unwrap_or(fetch_dt);
    if fetch_dt > max_dt {
        fetch_dt = max_dt;
    }

    FetchTimeInfo {
        date: day.format("%Y-%m-%d").to_string(),
        sunrise: sr.format("%H:%M").to_string(),
        sunset: ss.format("%H:%M").to_string(),
        fetch_time: fetch_dt.format("%H:%M").to_string(),
        minutes_after_sunset,
    }
}

pub fn parse_timestamp_to_utc(raw: &str, default_tz: Tz) -> Option<DateTime<Utc>> {
    let s = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    for fmt in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(s, fmt) {
            if let Some(local) = default_tz.from_local_datetime(&ndt).earliest() {
                return Some(local.with_timezone(&Utc));
            }
        }
    }
    None
}

pub fn filter_daylight_hours(
    sunrise: DateTime<Tz>,
    sunset: DateTime<Tz>,
    hourly: &[WeatherHourInput],
    tz: Tz,
) -> Vec<WeatherHourInput> {
    let sr_naive = sunrise.naive_local();
    let ss_naive = sunset.naive_local();

    hourly
        .iter()
        .filter(|item| {
            if let Some(dt_utc) = parse_timestamp_to_utc(&item.time, tz) {
                let local_naive = dt_utc.with_timezone(&tz).naive_local();
                local_naive >= sr_naive && local_naive <= ss_naive
            } else {
                false
            }
        })
        .cloned()
        .collect()
}

pub fn day_of_year(dt: DateTime<Utc>, tz: Tz) -> u32 {
    dt.with_timezone(&tz).ordinal()
}
