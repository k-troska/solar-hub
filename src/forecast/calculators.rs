use chrono::NaiveDate;
use chrono_tz::Tz;
use std::collections::BTreeMap;

use crate::config::{LocationConfig, PVSystemConfig};
use crate::db::models::{ForecastSolarRecord, WeatherHourInput};
use crate::forecast::physics::{
    compute_pvlib_custom_hourly, compute_pvlib_irradiance_hourly, compute_simple_cloud_hourly,
};

pub const CALCULATOR_NAMES: &[&str] = &[
    "pvlib_irradiance",
    "pvlib_irradiance_custom",
    "simple_cloud",
    "forecast_solar",
];

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn calculate_from_hourly(
    name: &str,
    daylight_hours: &[WeatherHourInput],
    loc: &LocationConfig,
    pv: &PVSystemConfig,
    tz: Tz,
    forecast_solar_rec: Option<&ForecastSolarRecord>,
) -> Option<f64> {
    match name {
        "pvlib_irradiance" => {
            let h = compute_pvlib_irradiance_hourly(
                daylight_hours,
                loc.latitude,
                loc.longitude,
                pv.surface_tilt,
                pv.surface_azimuth,
                pv.capacity_kw,
                tz,
                0.20,
                0.82,
            );
            Some(round2(h.iter().sum()))
        }
        "pvlib_irradiance_custom" => {
            let h = compute_pvlib_custom_hourly(
                daylight_hours,
                loc.latitude,
                loc.longitude,
                pv.surface_tilt,
                pv.surface_azimuth,
                pv.capacity_kw,
                tz,
                0.20,
                0.82,
            );
            Some(round2(h.iter().sum()))
        }
        "simple_cloud" => {
            let h = compute_simple_cloud_hourly(daylight_hours, pv.capacity_kw);
            Some(round2(h.iter().sum()))
        }
        "forecast_solar" => forecast_solar_rec.and_then(|rec| {
            if let Some(wh) = rec.watt_hours_day {
                Some(round2((wh / 1000.0).max(0.0)))
            } else if !rec.hourly.is_empty() {
                let sum_wh: f64 = rec
                    .hourly
                    .iter()
                    .filter_map(|h| h.watt_hours_period)
                    .map(|v| v.max(0.0))
                    .sum();
                Some(round2(sum_wh / 1000.0))
            } else {
                None
            }
        }),
        _ => None,
    }
}

pub fn calculate_all(
    daylight_hours: &[WeatherHourInput],
    loc: &LocationConfig,
    pv: &PVSystemConfig,
    tz: Tz,
    forecast_solar_rec: Option<&ForecastSolarRecord>,
    _target_date: NaiveDate,
) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for &name in CALCULATOR_NAMES {
        if let Some(val) = calculate_from_hourly(name, daylight_hours, loc, pv, tz, forecast_solar_rec) {
            out.insert(name.to_string(), val);
        }
    }
    out
}
