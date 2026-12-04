//! Intradiem nowcast — "observed so far + forecast GTI shape".
//!
//! # What this module is
//!
//! A self-contained estimate of today's (or any day's) PV production that
//! corrects the daily physics calculators with actual telemetry:
//!
//! ```text
//! nowcast(d, t) = observed_kwh(local midnight .. t)
//!               + daily_forecast_kwh(algorithm) × gti_remaining(d, t) / gti_day(d)
//! ```
//!
//! where `gti_*` are plane-of-array irradiance sums (kWh/m²) from the stored
//! hourly Open-Meteo forecast. Zero fitted parameters — the daily forecast
//! supplies the magnitude, the GTI shape distributes it over the day, and
//! telemetry supplies everything already produced.
//!
//! Validated 2026-12 (winter, n=8 complete days, backtest in
//! `~/.hermes/cache/scratch/ml_phase2/phase2_results.json`): daily-total MAE
//! 1.11 kWh @13:00 vs 2.81 for the raw pvlib forecast (−60%). Directional
//! only — re-run the backtest when spring data accrues.
//!
//! # Extending / changing the method
//!
//! All math lives in [`service`] as pure functions over plain inputs
//! (snapshots, hourly weather, live-recalculated predictions). To swap the method
//! (e.g. a fitted `a × GTI_remaining` model, or a trained regressor), add a
//! function there and branch in [`build_nowcast`] — the HTTP contract in
//! [`model`] and the API wiring stay untouched. New response fields should be
//! `Option`/skipped-when-empty so consumers don't break.
//!
//! # Removal checklist
//!
//! 1. `rm -rf src/nowcast/`
//! 2. Remove `pub mod nowcast;` from `src/lib.rs`.
//! 3. Remove the `/api/nowcast` route + `api_nowcast` handler + `NowcastQuery`
//!    from `src/api/mod.rs`.
//! 4. Optional: drop `Database::get_telemetry_range` from `src/db/*` if
//!    nothing else uses it (it is generic and may stay).
//!
//! No schema changes, no config, no migrations — the module only reads
//! existing tables (`sigen_telemetry_snapshots`, `weather_forecasts`,
//! `pv_predictions` via the report-day loader).

pub mod model;
pub mod service;

pub use model::{NowcastHourDetail, NowcastResponse};
pub use service::{build_nowcast, DEFAULT_CALCULATOR, METHOD};