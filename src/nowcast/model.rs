//! Response shapes for the nowcast endpoint.
//!
//! `nowcast_kwh` is `Option` on purpose: a day can lack telemetry, weather or
//! a stored prediction, and the `reason` field then explains why instead of
//! failing the request.

use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct NowcastResponse {
    pub date: String,
    /// RFC 3339 timestamp (site-local offset) the estimate is as of.
    pub as_of: String,
    pub timezone: String,
    /// Calculator whose stored daily prediction anchors the estimate.
    pub algorithm: String,
    /// kWh measured from local midnight until `as_of` (telemetry trapezoid).
    pub observed_kwh: f64,
    pub observed_samples: usize,
    /// Every stored daily prediction for the date, keyed by calculator name.
    pub daily_forecast_kwh: BTreeMap<String, f64>,
    /// Plane-of-array irradiance sums for the day, kWh/m².
    pub gti_day_kwhm2: f64,
    pub gti_elapsed_kwhm2: f64,
    pub gti_remaining_kwhm2: f64,
    /// `observed_kwh + algorithm × gti_remaining / gti_day`, or the
    /// passthrough/observed value when the shape cannot be applied.
    pub nowcast_kwh: Option<f64>,
    pub method: &'static str,
    /// Set when `nowcast_kwh` is a fallback or `None` (dark day, missing
    /// prediction, past day without telemetry, ...).
    pub reason: Option<&'static str>,
    /// Per-hour breakdown, only present when `?detail=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hourly: Option<Vec<NowcastHourDetail>>,
}

#[derive(Debug, Serialize)]
pub struct NowcastHourDetail {
    /// Local hour start, `YYYY-MM-DDTHH:00`.
    pub time: String,
    pub gti_wm2: Option<f64>,
    /// Hourly GTI as kWh/m² for the full hour.
    pub gti_kwhm2: f64,
    /// Fraction of the hour counted as elapsed at `as_of` (0..1).
    pub elapsed_fraction: f64,
    /// kWh measured in this hour from telemetry (None when no samples).
    pub observed_kwh: Option<f64>,
}