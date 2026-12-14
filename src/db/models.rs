use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherHourInput {
    pub time: String,
    pub temperature_2m: Option<f64>,
    pub precipitation_probability: Option<f64>,
    pub cloud_cover: Option<i32>,
    pub cloud_cover_low: Option<i32>,
    pub cloud_cover_mid: Option<i32>,
    pub cloud_cover_high: Option<i32>,
    pub wind_speed_10m: Option<f64>,
    /// Wind direction at 10 m, degrees from which the wind blows (compass).
    pub wind_direction_10m: Option<f64>,
    pub wind_speed_80m: Option<f64>,
    /// Wind direction at 80 m hub height (cloud-steering proxy), compass deg.
    pub wind_direction_80m: Option<f64>,
    pub wind_speed_120m: Option<f64>,
    /// Wind direction at 120 m, compass deg from which the wind blows.
    pub wind_direction_120m: Option<f64>,
    pub shortwave_radiation: Option<f64>,
    pub direct_normal_irradiance: Option<f64>,
    pub diffuse_radiation: Option<f64>,
    pub global_tilted_irradiance: Option<f64>,
    /// Hourly snowfall, cm water-equivalent (Open-Meteo `snowfall`).
    /// Collected for snow-cover loss research; not consumed by any calculator yet.
    pub snowfall: Option<f64>,
    /// Ground snow depth in metres (Open-Meteo `snow_depth`). Collected for
    /// snow-cover loss research; not consumed by any calculator yet.
    pub snow_depth: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherForecastRecord {
    pub id: i64,
    pub date: String,
    pub latitude: f64,
    pub longitude: f64,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub generated_at: Option<String>,
    pub content_hash: Option<String>,
    pub hourly: Vec<WeatherHourInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealProductionRecord {
    pub id: i64,
    pub date: String,
    pub actual_energy_kwh: f64,
    pub recorded_at: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastSolarHour {
    pub timestamp: String,
    pub watts: Option<f64>,
    pub watt_hours_period: Option<f64>,
    pub watt_hours: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastSolarRecord {
    pub id: i64,
    pub date: String,
    pub latitude: f64,
    pub longitude: f64,
    pub surface_tilt: f64,
    pub surface_azimuth: f64,
    pub system_capacity_kw: f64,
    pub watt_hours_day: Option<f64>,
    pub raw_json: Option<String>,
    pub fetched_at: Option<String>,
    pub content_hash: Option<String>,
    pub hourly: Vec<ForecastSolarHour>,
}

#[derive(Debug, Clone)]
pub struct ForecastSolarInput {
    pub target_date: String,
    pub latitude: f64,
    pub longitude: f64,
    pub surface_tilt: f64,
    pub surface_azimuth: f64,
    pub system_capacity_kw: f64,
    pub result_payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayComparison {
    pub predicted_kwh: f64,
    pub diff_kwh: f64,
    pub abs_error_kwh: f64,
    pub error_pct: f64,
    pub accuracy_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayRecord {
    pub date: String,
    pub forecast_id: Option<i64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub generated_at: Option<String>,
    pub predictions: BTreeMap<String, f64>,
    pub actual_energy_kwh: Option<f64>,
    pub notes: Option<String>,
    pub recorded_at: Option<String>,
    pub avg_cloud_cover: Option<f64>,
    pub avg_temp_c: Option<f64>,
    pub hours_count: usize,
    pub snapshots_count: i64,
    pub has_forecast_solar: bool,
    pub comparisons: BTreeMap<String, DayComparison>,
    #[serde(skip_serializing)]
    pub hourly: Vec<WeatherHourInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlgorithmSummary {
    pub total_predicted_kwh: f64,
    pub paired_predicted_kwh: f64,
    pub paired_actual_kwh: f64,
    pub mae_kwh: Option<f64>,
    pub mean_error_pct: Option<f64>,
    pub mean_accuracy_pct: Option<f64>,
    pub days_count: usize,
    pub paired_days_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub total_days: usize,
    pub days_with_actual: usize,
    pub days_with_forecast: usize,
    pub total_actual_kwh: f64,
    pub algorithms: BTreeMap<String, AlgorithmSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportData {
    pub summary: ReportSummary,
    pub days: Vec<DayRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub recorded_at: String,
    pub pv_power_kw: Option<f64>,
    pub battery_power_kw: Option<f64>,
    pub grid_power_kw: Option<f64>,
    pub house_load_kw: Option<f64>,
    pub battery_soc_percent: Option<f64>,
    pub pv_daily_kwh: Option<f64>,
    pub grid_status: Option<String>,
    pub ems_work_mode: Option<String>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn canon_f64(v: Option<f64>) -> Value {
    match v {
        Some(x) => Value::from((x * 10000.0).round() / 10000.0),
        None => Value::Null,
    }
}

fn canon_i32(v: Option<i32>) -> Value {
    match v {
        Some(x) => Value::from((x as f64 * 10000.0).round() / 10000.0),
        None => Value::Null,
    }
}

pub fn compute_weather_content_hash(rows: &[WeatherHourInput]) -> String {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|a, b| a.time.cmp(&b.time));
    let canonical: Vec<Value> = sorted
        .iter()
        .map(|r| {
            Value::Array(vec![
                Value::from(r.time.clone()),
                canon_f64(r.temperature_2m),
                canon_f64(r.precipitation_probability),
                canon_i32(r.cloud_cover),
                canon_i32(r.cloud_cover_low),
                canon_i32(r.cloud_cover_mid),
                canon_i32(r.cloud_cover_high),
                canon_f64(r.wind_speed_10m),
                canon_f64(r.wind_direction_10m),
                canon_f64(r.wind_speed_80m),
                canon_f64(r.wind_direction_80m),
                canon_f64(r.wind_speed_120m),
                canon_f64(r.wind_direction_120m),
                canon_f64(r.shortwave_radiation),
                canon_f64(r.direct_normal_irradiance),
                canon_f64(r.diffuse_radiation),
                canon_f64(r.global_tilted_irradiance),
                canon_f64(r.snowfall),
                canon_f64(r.snow_depth),
            ])
        })
        .collect();
    let serialized = serde_json::to_string(&canonical).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(serialized.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn compute_forecast_solar_content_hash(
    date_str: &str,
    watt_hours_day: Option<f64>,
    hourly: &[ForecastSolarHour],
) -> String {
    let mut sorted = hourly.to_vec();
    sorted.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    let canonical_hourly: Vec<Value> = sorted
        .iter()
        .map(|h| {
            Value::Array(vec![
                Value::from(h.timestamp.clone()),
                canon_f64(h.watts),
                canon_f64(h.watt_hours_period),
                canon_f64(h.watt_hours),
            ])
        })
        .collect();
    let mut map = BTreeMap::new();
    map.insert("date", Value::from(date_str));
    map.insert("hourly", Value::Array(canonical_hourly));
    map.insert("watt_hours_day", canon_f64(watt_hours_day));
    let serialized = serde_json::to_string(&map).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(serialized.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn summarize_report_days(mut days: Vec<DayRecord>) -> ReportData {
    struct Accum {
        total_predicted: f64,
        paired_predicted: f64,
        paired_actual: f64,
        abs_errors: Vec<f64>,
        error_pcts: Vec<f64>,
        days_count: usize,
    }

    let mut algo_stats: HashMap<String, Accum> = HashMap::new();
    let mut days_with_actual = 0usize;
    let mut days_with_forecast = 0usize;
    let mut total_actual_kwh = 0.0f64;

    for day in &mut days {
        if day.forecast_id.is_some() || !day.predictions.is_empty() {
            days_with_forecast += 1;
        }
        if let Some(actual) = day.actual_energy_kwh {
            days_with_actual += 1;
            total_actual_kwh += actual;
        }

        let mut comparisons = BTreeMap::new();
        for (algo_name, &pred_kwh) in &day.predictions {
            let pred_val = round2(pred_kwh);
            let acc = algo_stats.entry(algo_name.clone()).or_insert(Accum {
                total_predicted: 0.0,
                paired_predicted: 0.0,
                paired_actual: 0.0,
                abs_errors: Vec::new(),
                error_pcts: Vec::new(),
                days_count: 0,
            });
            acc.total_predicted += pred_val;
            acc.days_count += 1;

            if let Some(actual) = day.actual_energy_kwh {
                let diff_kwh = round2(actual - pred_val);
                let abs_error_kwh = round2((actual - pred_val).abs());
                let error_pct = if actual > 0.0 {
                    let ep = round1((actual - pred_val).abs() / actual * 100.0);
                    acc.error_pcts.push(ep);
                    ep
                } else if pred_val == 0.0 {
                    0.0
                } else {
                    100.0
                };
                let accuracy_pct = round1((100.0 - error_pct).max(0.0));
                comparisons.insert(
                    algo_name.clone(),
                    DayComparison {
                        predicted_kwh: pred_val,
                        diff_kwh,
                        abs_error_kwh,
                        error_pct,
                        accuracy_pct,
                    },
                );
                acc.paired_predicted += pred_val;
                acc.paired_actual += actual;
                acc.abs_errors.push(abs_error_kwh);
            }
        }
        day.comparisons = comparisons;
    }

    let mut algorithms = BTreeMap::new();
    for (algo_name, acc) in algo_stats {
        let mae_kwh = if !acc.abs_errors.is_empty() {
            Some(round2(
                acc.abs_errors.iter().sum::<f64>() / acc.abs_errors.len() as f64,
            ))
        } else {
            None
        };
        let mean_error_pct = if !acc.error_pcts.is_empty() {
            Some(round1(
                acc.error_pcts.iter().sum::<f64>() / acc.error_pcts.len() as f64,
            ))
        } else {
            None
        };
        let mean_accuracy_pct = mean_error_pct.map(|e| round1((100.0 - e).max(0.0)));
        algorithms.insert(
            algo_name,
            AlgorithmSummary {
                total_predicted_kwh: round2(acc.total_predicted),
                paired_predicted_kwh: round2(acc.paired_predicted),
                paired_actual_kwh: round2(acc.paired_actual),
                mae_kwh,
                mean_error_pct,
                mean_accuracy_pct,
                days_count: acc.days_count,
                paired_days_count: acc.abs_errors.len(),
            },
        );
    }

    ReportData {
        summary: ReportSummary {
            total_days: days.len(),
            days_with_actual,
            days_with_forecast,
            total_actual_kwh: round2(total_actual_kwh),
            algorithms,
        },
        days,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_row() -> WeatherHourInput {
        WeatherHourInput {
            time: "2026-12-10T12:00".to_string(),
            temperature_2m: Some(3.0),
            precipitation_probability: Some(0.0),
            cloud_cover: Some(50),
            cloud_cover_low: Some(40),
            cloud_cover_mid: Some(20),
            cloud_cover_high: Some(10),
            wind_speed_10m: Some(4.0),
            wind_direction_10m: None,
            wind_speed_80m: None,
            wind_direction_80m: None,
            wind_speed_120m: None,
            wind_direction_120m: None,
            shortwave_radiation: Some(200.0),
            direct_normal_irradiance: Some(150.0),
            diffuse_radiation: Some(60.0),
            global_tilted_irradiance: Some(220.0),
            snowfall: None,
            snow_depth: None,
        }
    }

    #[test]
    fn weather_hash_is_stable_and_none_vs_value_differs() {
        let a = compute_weather_content_hash(&[base_row()]);
        let b = compute_weather_content_hash(&[base_row()]);
        assert_eq!(a, b, "hash must be deterministic");

        // Wind-vector fields participate in the hash: rows differing only in
        // wind must get different hashes (otherwise dedup would drop the
        // backfilled wind data as a "duplicate").
        let mut c = base_row();
        c.wind_direction_10m = Some(270.0);
        let mut d = base_row();
        d.wind_speed_80m = Some(8.5);
        let mut e = base_row();
        e.wind_direction_120m = Some(95.0);
        let mut f = base_row();
        f.snowfall = Some(1.5);
        let mut g = base_row();
        g.snow_depth = Some(0.06);
        assert_ne!(a, compute_weather_content_hash(&[c]));
        assert_ne!(a, compute_weather_content_hash(&[d]));
        assert_ne!(a, compute_weather_content_hash(&[e]));
        assert_ne!(a, compute_weather_content_hash(&[f]));
        assert_ne!(a, compute_weather_content_hash(&[g]));
    }
}
