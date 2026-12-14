//! Nowcast math + assembly. Pure functions operate on plain inputs so the
//! method can be swapped or unit-tested without a database (see `tests` at
//! the bottom and the removal checklist in `super` docs).

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use chrono_tz::Tz;

use crate::error::{AppError, AppResult};
use crate::forecast::SolarEngine;
use crate::forecast::astronomy::parse_tz;

use super::model::{NowcastHourDetail, NowcastResponse};

/// Calculator used to anchor the estimate when `?calculator=` is omitted.
/// Phase-1 leave-one-out winner on the 2026-11/12 dataset (LOO MAE 2.39 kWh).
pub const DEFAULT_CALCULATOR: &str = "pvlib_irradiance_custom";

/// Method identifier reported in responses.
pub const METHOD: &str = "observed_plus_forecast_gti_shape";

/// Trapezoid segments longer than this are treated as gaps and skipped
/// (telemetry lands every ~60 s; longer holes mean an outage, not production).
const MAX_GAP_SECS: i64 = 300;

const HOUR_SECS: f64 = 3600.0;

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Trapezoid-integrate PV power (kW) over `(timestamp, power)` samples.
/// Samples must be sorted ascending; segments spanning a gap > MAX_GAP_SECS
/// are skipped instead of fabricating energy.
pub fn integrate_pv_kwh(samples: &[(DateTime<Utc>, f64)]) -> f64 {
    let mut energy = 0.0;
    for w in samples.windows(2) {
        let (t0, p0) = w[0];
        let (t1, p1) = w[1];
        let dt = (t1 - t0).num_seconds();
        if dt <= 0 || dt > MAX_GAP_SECS {
            continue;
        }
        energy += (p0 + p1) / 2.0 * dt as f64 / 3600.0;
    }
    energy
}

/// Linearly interpolate PV power at an instant from surrounding samples.
pub fn power_at(samples: &[(DateTime<Utc>, f64)], t: DateTime<Utc>) -> Option<f64> {
    if samples.is_empty() {
        return None;
    }
    if t <= samples[0].0 {
        return Some(samples[0].1);
    }
    if t >= samples[samples.len() - 1].0 {
        return Some(samples[samples.len() - 1].1);
    }
    let mut prev: Option<&(DateTime<Utc>, f64)> = None;
    let mut next: Option<&(DateTime<Utc>, f64)> = None;
    for s in samples {
        if s.0 <= t {
            prev = Some(s);
        } else {
            next = Some(s);
            break;
        }
    }
    match (prev, next) {
        (Some(a), Some(b)) => {
            let span = (b.0 - a.0).num_seconds();
            if span <= 0 {
                Some(a.1)
            } else {
                let frac = (t - a.0).num_seconds() as f64 / span as f64;
                Some(a.1 + (b.1 - a.1) * frac)
            }
        }
        _ => None,
    }
}

/// Energy (kWh) between two UTC instants, linearly interpolating power at the
/// window edges when samples fall outside. `None` when no sample overlaps.
pub fn energy_between(
    samples: &[(DateTime<Utc>, f64)],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Option<f64> {
    if to <= from {
        return Some(0.0);
    }
    let in_window: Vec<&(DateTime<Utc>, f64)> =
        samples.iter().filter(|(t, _)| *t >= from && *t <= to).collect();
    if in_window.is_empty() {
        return None;
    }
    let mut pts: Vec<(DateTime<Utc>, f64)> = Vec::with_capacity(in_window.len() + 2);
    if in_window[0].0 > from {
        if let Some(p) = power_at(samples, from) {
            pts.push((from, p));
        }
    }
    pts.extend(in_window.iter().map(|&&(t, p)| (t, p)));
    if in_window.last().unwrap().0 < to {
        if let Some(p) = power_at(samples, to) {
            pts.push((to, p));
        }
    }
    Some(integrate_pv_kwh(&pts))
}

/// Hourly GTI (W/m² average) converted to kWh/m² for the full hour.
pub fn hour_gti_kwhm2(h: &crate::db::models::WeatherHourInput) -> f64 {
    h.global_tilted_irradiance.unwrap_or(0.0).max(0.0) / 1000.0
}

/// Parse a stored hourly `time` field (`YYYY-MM-DDTHH:00`, site-local naive).
pub fn parse_hour_time(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GtiShares {
    /// Full-day GTI sum, kWh/m².
    pub day: f64,
    /// GTI sum accumulated up to `now_local`, kWh/m².
    pub elapsed: f64,
    /// `day - elapsed`, clamped at 0.
    pub remaining: f64,
}

/// Split the day's GTI into elapsed/remaining shares at `now_local` (must lie
/// within `[day_start, day_end]`; the current hour is split proportionally).
pub fn gti_shares(
    hourly: &[crate::db::models::WeatherHourInput],
    day: NaiveDate,
    now_local: NaiveDateTime,
) -> GtiShares {
    let day_start = day.and_hms_opt(0, 0, 0).expect("valid date");
    let mut day_sum = 0.0;
    let mut elapsed = 0.0;
    for h in hourly {
        let Some(h_start) = parse_hour_time(&h.time) else {
            continue;
        };
        if h_start.date() != day {
            continue;
        }
        let kwhm2 = hour_gti_kwhm2(h);
        day_sum += kwhm2;
        let h_end = h_start + Duration::hours(1);
        let overlap_start = h_start.max(day_start);
        let overlap_end = now_local.min(h_end);
        let secs = (overlap_end - overlap_start).num_seconds().max(0) as f64;
        elapsed += kwhm2 * (secs / HOUR_SECS).min(1.0);
    }
    GtiShares {
        day: day_sum,
        elapsed: elapsed.min(day_sum),
        remaining: (day_sum - elapsed).max(0.0),
    }
}

/// The nowcast formula. Returns `(nowcast_kwh, reason)`; `reason` explains
/// fallbacks (dark day, missing prediction) and is `None` on the happy path.
pub fn compute_nowcast(
    observed_kwh: f64,
    daily_pred: Option<f64>,
    shares: GtiShares,
) -> (Option<f64>, Option<&'static str>) {
    let Some(pred) = daily_pred else {
        return (
            None,
            Some("no daily forecast available for the requested calculator"),
        );
    };
    if shares.day <= 0.0 {
        return (
            Some(round3(observed_kwh)),
            Some("dark day: forecast shape undefined, observed only"),
        );
    }
    let share = shares.remaining / shares.day;
    (Some(round3(observed_kwh + pred * share)), None)
}

/// Bucket telemetry into per-local-hour kWh for `?detail=true` output.
fn hourly_observed(
    samples: &[(DateTime<Utc>, f64)],
    tz: Tz,
    day: NaiveDate,
    hour: u32,
) -> Option<f64> {
    let start_local = day.and_hms_opt(hour, 0, 0)?;
    let end_local = start_local + Duration::hours(1);
    let start_utc = tz
        .from_local_datetime(&start_local)
        .earliest()?
        .with_timezone(&Utc);
    let end_utc = tz
        .from_local_datetime(&end_local)
        .latest()?
        .with_timezone(&Utc);
    energy_between(samples, start_utc, end_utc)
}

/// Build the full nowcast response for `day`.
///
/// - `today` is the caller's notion of the current local date (site tz).
/// - `algorithm` selects which calculator prediction anchors the
///   estimate; it must match a key in the recalculated `DayRecord.predictions`.
pub async fn build_nowcast(
    engine: &SolarEngine,
    timezone: &str,
    today: NaiveDate,
    day: NaiveDate,
    algorithm: &str,
    detail: bool,
) -> AppResult<NowcastResponse> {
    let tz = parse_tz(timezone);
    let day_start_local = day
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| AppError::Validation(format!("invalid date {day}")))?;
    let day_end_local = (day + Duration::days(1)).and_hms_opt(0, 0, 0).expect("valid date");
    let start_utc = tz
        .from_local_datetime(&day_start_local)
        .earliest()
        .ok_or_else(|| {
            AppError::Config(format!("cannot resolve local midnight for {day} in {timezone}"))
        })?
        .with_timezone(&Utc);
    let end_utc = tz
        .from_local_datetime(&day_end_local)
        .latest()
        .ok_or_else(|| {
            AppError::Config(format!("cannot resolve local end-of-day for {day} in {timezone}"))
        })?
        .with_timezone(&Utc);

    let now_utc = Utc::now();
    let cutoff_utc = now_utc.min(end_utc);

    // --- observed so far (telemetry) -------------------------------------
    let snaps_raw = engine.db.get_telemetry_range(start_utc, cutoff_utc).await?;
    let mut samples: Vec<(DateTime<Utc>, f64)> = Vec::new();
    for s in &snaps_raw {
        if let (Ok(t), Some(pv)) = (
            DateTime::parse_from_rfc3339(&s.recorded_at),
            s.pv_power_kw,
        ) {
            let t = t.with_timezone(&Utc);
            if t >= start_utc && t <= cutoff_utc {
                samples.push((t, pv));
            }
        }
    }
    samples.sort_by_key(|(t, _)| *t);
    let observed_kwh = energy_between(&samples, start_utc, cutoff_utc).unwrap_or(0.0);
    let observed_samples = samples.len();

    // Clamp "now" into the day for GTI-share math.
    let now_local = now_utc.with_timezone(&tz).naive_local();
    let cutoff_local = now_local.max(day_start_local).min(day_end_local);

    // --- weather + daily predictions --------------------------------------
    let weather = engine.db.get_weather_forecast(day).await?;
    // Same prediction source as /api/report: recalculated live from the
    // stored weather. (Deployments may not persist `pv_forecast_energy`
    // rows at all — the scheduler only refreshes weather/FS snapshots.)
    let report = engine
        .recalculate_report_data(Some(day), Some(day))
        .await?;
    let predictions: BTreeMap<String, f64> = report
        .days
        .first()
        .map(|d| d.predictions.clone())
        .unwrap_or_default();
    let daily_pred = predictions.get(algorithm).copied();

    let shares = weather
        .as_ref()
        .map(|w| gti_shares(&w.hourly, day, cutoff_local))
        .unwrap_or(GtiShares {
            day: 0.0,
            elapsed: 0.0,
            remaining: 0.0,
        });

    // --- method dispatch by day kind -------------------------------------
    let (nowcast_kwh, reason) = if weather.is_none() {
        (None, Some("no weather forecast stored for date"))
    } else if day < today {
        if observed_samples > 0 {
            (
                Some(round3(observed_kwh)),
                Some("past day: observed total from telemetry"),
            )
        } else {
            (None, Some("past day without telemetry samples"))
        }
    } else if day > today {
        match daily_pred {
            Some(p) => (
                Some(round3(p)),
                Some("future day: daily forecast passthrough (no observations yet)"),
            ),
            None => (
                None,
                Some("no daily forecast available for the requested calculator"),
            ),
        }
    } else {
        compute_nowcast(observed_kwh, daily_pred, shares)
    };

    // --- optional hourly detail ------------------------------------------
    let hourly = if detail {
        let mut out = Vec::new();
        if let Some(w) = &weather {
            for h in &w.hourly {
                let Some(h_start) = parse_hour_time(&h.time) else {
                    continue;
                };
                if h_start.date() != day {
                    continue;
                }
                let h_end = h_start + Duration::hours(1);
                let overlap_start = h_start.max(day_start_local);
                let overlap_end = cutoff_local.min(h_end);
                let frac = ((overlap_end - overlap_start).num_seconds().max(0) as f64
                    / HOUR_SECS)
                    .min(1.0);
                let observed = hourly_observed(&samples, tz, day, h_start.hour());
                out.push(NowcastHourDetail {
                    time: h.time.clone(),
                    gti_wm2: h.global_tilted_irradiance,
                    gti_kwhm2: round3(hour_gti_kwhm2(h)),
                    elapsed_fraction: (frac * 1000.0).round() / 1000.0,
                    observed_kwh: observed.map(round3),
                });
            }
        }
        Some(out)
    } else {
        None
    };

    Ok(NowcastResponse {
        date: day.format("%Y-%m-%d").to_string(),
        as_of: now_utc.with_timezone(&tz).to_rfc3339(),
        timezone: timezone.to_string(),
        algorithm: algorithm.to_string(),
        observed_kwh: round3(observed_kwh),
        observed_samples,
        daily_forecast_kwh: predictions,
        gti_day_kwhm2: round3(shares.day),
        gti_elapsed_kwhm2: round3(shares.elapsed),
        gti_remaining_kwhm2: round3(shares.remaining),
        nowcast_kwh,
        method: METHOD,
        reason,
        hourly,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::models::WeatherHourInput;

    fn utc(h: u32, m: u32, s: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 4, h, m, s).unwrap()
    }

    fn hour(time: &str, gti: Option<f64>) -> WeatherHourInput {
        WeatherHourInput {
            time: time.to_string(),
            temperature_2m: None,
            precipitation_probability: None,
            cloud_cover: None,
            cloud_cover_low: None,
            cloud_cover_mid: None,
            cloud_cover_high: None,
            wind_speed_10m: None,
            wind_direction_10m: None,
            wind_speed_80m: None,
            wind_direction_80m: None,
            wind_speed_120m: None,
            wind_direction_120m: None,
            shortwave_radiation: None,
            direct_normal_irradiance: None,
            diffuse_radiation: None,
            global_tilted_irradiance: gti,
            snowfall: None,
            snow_depth: None,
        }
    }

    /// Dense 60 s samples ramping power linearly from p0 to p1 over one hour.
    fn ramp_hour(h: u32, p0: f64, p1: f64) -> Vec<(DateTime<Utc>, f64)> {
        (0..=60)
            .map(|i| {
                let t = utc(h, 0, 0) + Duration::seconds(i * 60);
                let p = p0 + (p1 - p0) * i as f64 / 60.0;
                (t, p)
            })
            .collect()
    }

    #[test]
    fn integrate_constant_power() {
        // 2 kW constant for one hour at 60 s cadence -> 2 kWh.
        let samples: Vec<(DateTime<Utc>, f64)> =
            (0..=60).map(|i| (utc(10, 0, 0) + Duration::seconds(i * 60), 2.0)).collect();
        let e = integrate_pv_kwh(&samples);
        assert!((e - 2.0).abs() < 1e-9, "got {e}");
    }

    #[test]
    fn integrate_skips_long_gaps() {
        // Two points an hour apart: outage gap, no fabricated energy.
        let samples = vec![(utc(10, 0, 0), 3.0), (utc(11, 0, 0), 3.0)];
        assert_eq!(integrate_pv_kwh(&samples), 0.0);
    }

    #[test]
    fn energy_between_interpolates_edges() {
        // Ramp 1->3 kW over 10:00..11:00; window 10:15..10:45 has mean ~2 kW.
        let samples = ramp_hour(10, 1.0, 3.0);
        let e = energy_between(&samples, utc(10, 15, 0), utc(10, 45, 0)).unwrap();
        assert!((e - 1.0).abs() < 0.02, "got {e}"); // ~2 kW * 0.5 h
    }

    #[test]
    fn energy_between_gap_before_first_sample_is_not_fabricated() {
        let mut samples = ramp_hour(10, 1.0, 3.0);
        samples.push((utc(11, 0, 0), 3.0));
        let e = energy_between(&samples, utc(9, 0, 0), utc(10, 30, 0)).unwrap();
        // The synthesized 9:00->10:00 edge segment spans a >5min gap and is
        // skipped; only the dense 10:00..10:30 trapezoid (1->2 kW) counts.
        assert!((e - 0.75).abs() < 0.02, "got {e}");
    }

    #[test]
    fn energy_between_empty_window_is_none() {
        let samples = vec![(utc(9, 0, 0), 1.0)];
        assert!(energy_between(&samples, utc(12, 0, 0), utc(13, 0, 0)).is_none());
    }

    #[test]
    fn gti_shares_splits_current_hour() {
        // 500 W/m² for hours 08..15 -> 8 * 0.5 = 4.0 kWh/m² day.
        let hourly: Vec<WeatherHourInput> = (8..16)
            .map(|h| hour(&format!("2026-12-04T{h:02}:00"), Some(500.0)))
            .collect();
        let day = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        let now = day.and_hms_opt(12, 30, 0).unwrap();
        let s = gti_shares(&hourly, day, now);
        // Elapsed: 08-11 full (2.0) + 12:00 half (0.25) = 2.25.
        assert!((s.day - 4.0).abs() < 1e-9, "day {}", s.day);
        assert!((s.elapsed - 2.25).abs() < 1e-9, "elapsed {}", s.elapsed);
        assert!((s.remaining - 1.75).abs() < 1e-9, "remaining {}", s.remaining);
    }

    #[test]
    fn gti_shares_before_daylight_is_zero_elapsed() {
        let hourly = vec![hour("2026-12-04T12:00", Some(500.0))];
        let day = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        let now = day.and_hms_opt(7, 0, 0).unwrap();
        let s = gti_shares(&hourly, day, now);
        assert_eq!(s.elapsed, 0.0);
        assert!((s.remaining - s.day).abs() < 1e-9);
    }

    #[test]
    fn compute_nowcast_formula() {
        let shares = GtiShares {
            day: 4.0,
            elapsed: 2.25,
            remaining: 1.75,
        };
        let (nc, reason) = compute_nowcast(2.0, Some(8.0), shares);
        // 2.0 + 8.0 * 1.75/4.0 = 5.5
        assert!((nc.unwrap() - 5.5).abs() < 1e-9);
        assert!(reason.is_none());
    }

    #[test]
    fn compute_nowcast_dark_day() {
        let shares = GtiShares {
            day: 0.0,
            elapsed: 0.0,
            remaining: 0.0,
        };
        let (nc, reason) = compute_nowcast(0.3, Some(5.0), shares);
        assert!((nc.unwrap() - 0.3).abs() < 1e-9);
        assert!(reason.unwrap().contains("dark day"));
    }

    #[test]
    fn compute_nowcast_missing_prediction() {
        let shares = GtiShares {
            day: 4.0,
            elapsed: 1.0,
            remaining: 3.0,
        };
        let (nc, reason) = compute_nowcast(1.0, None, shares);
        assert!(nc.is_none());
        assert!(reason.unwrap().contains("no daily forecast"));
    }

    #[test]
    fn parse_hour_time_format() {
        assert!(parse_hour_time("2026-12-04T13:00").is_some());
        assert!(parse_hour_time("2026-12-04T13").is_none());
    }
}