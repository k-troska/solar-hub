use chrono::{Duration, NaiveDate, Utc};
use reqwest::Client;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tracing::{info, warn};

use crate::config::AppConfig;
use crate::db::models::{summarize_report_days, ForecastSolarInput, ReportData};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::forecast::astronomy::{
    calculate_fetch_time, filter_daylight_hours, get_sunrise_sunset, parse_tz, FetchTimeInfo,
};
use crate::forecast::calculators::{calculate_all, calculate_from_hourly, CALCULATOR_NAMES};
use crate::forecast::services::{fetch_forecast_solar, fetch_open_meteo};
use crate::sigen::SigenGateway;

pub struct SolarEngine {
    pub config: AppConfig,
    pub db: Database,
    pub sigen: Arc<SigenGateway>,
    pub http: Client,
}

impl SolarEngine {
    pub fn new(config: AppConfig, db: Database, sigen: Arc<SigenGateway>) -> Self {
        Self {
            config,
            db,
            sigen,
            http: Client::new(),
        }
    }

    pub fn today_local(&self) -> NaiveDate {
        let tz = parse_tz(&self.config.location.timezone);
        Utc::now().with_timezone(&tz).date_naive()
    }

    pub fn get_fetch_time(&self, date: Option<NaiveDate>, minutes_after_sunset: i64) -> FetchTimeInfo {
        calculate_fetch_time(&self.config.location, date, minutes_after_sunset)
    }

    pub async fn run_forecast(
        &self,
        target_date: Option<NaiveDate>,
        calculator_name: &str,
    ) -> AppResult<Value> {
        if calculator_name != "all" && !CALCULATOR_NAMES.contains(&calculator_name) {
            return Err(AppError::Validation(format!(
                "Unknown calculator '{calculator_name}'. Available: {}",
                CALCULATOR_NAMES.join(", ")
            )));
        }

        let day = target_date.unwrap_or_else(|| self.today_local());
        let loc = &self.config.location;
        let pv = &self.config.pv_system;
        let tz = parse_tz(&loc.timezone);
        let (sr, ss) = get_sunrise_sunset(loc.latitude, loc.longitude, day, &loc.timezone);

        let mut source = "api";
        let mut forecast_id: Option<i64> = None;
        let mut hourly = Vec::new();

        match fetch_open_meteo(&self.http, loc, pv, day, day).await {
            Ok(fetched) if !fetched.is_empty() => {
                let (fid, _) = self
                    .db
                    .save_weather_forecast(
                        day,
                        loc.latitude,
                        loc.longitude,
                        Some(&sr.to_rfc3339()),
                        Some(&ss.to_rfc3339()),
                        &fetched,
                    )
                    .await?;
                forecast_id = Some(fid);
                hourly = fetched;
            }
            Ok(_) | Err(_) => {
                if let Some(cached) = self.db.get_weather_forecast(day).await? {
                    forecast_id = Some(cached.id);
                    hourly = cached.hourly;
                    source = "database_cache";
                }
            }
        }

        let fid = forecast_id.ok_or_else(|| {
            AppError::External(format!("Could not fetch weather and no DB cache for {day}"))
        })?;

        let mut fs_rec = self.db.get_forecast_solar(day).await?;
        if fs_rec.is_none() {
            if let Ok(payload) = fetch_forecast_solar(&self.http, loc, pv).await {
                let _ = self
                    .db
                    .save_forecast_solar(&ForecastSolarInput {
                        target_date: day.format("%Y-%m-%d").to_string(),
                        latitude: loc.latitude,
                        longitude: loc.longitude,
                        surface_tilt: pv.surface_tilt,
                        surface_azimuth: pv.surface_azimuth,
                        system_capacity_kw: pv.capacity_kw,
                        result_payload: payload,
                    })
                    .await;
                fs_rec = self.db.get_forecast_solar(day).await?;
            }
        }

        let daylight = filter_daylight_hours(sr, ss, &hourly, tz);
        let mut predictions = BTreeMap::new();
        let selected: Vec<&str> = if calculator_name == "all" {
            CALCULATOR_NAMES.to_vec()
        } else {
            vec![calculator_name]
        };

        for name in selected {
            if let Some(kwh) =
                calculate_from_hourly(name, &daylight, loc, pv, tz, fs_rec.as_ref())
            {
                self.db.save_pv_prediction(fid, name, kwh).await?;
                predictions.insert(name.to_string(), kwh);
            }
        }

        Ok(json!({
            "status": "ok",
            "date": day.format("%Y-%m-%d").to_string(),
            "forecast_id": fid,
            "source": source,
            "sunrise": sr.to_rfc3339(),
            "sunset": ss.to_rfc3339(),
            "daylight_hours": daylight.len(),
            "predictions": predictions,
        }))
    }

    pub async fn fetch_daily_data(
        &self,
        target_date: Option<NaiveDate>,
        force: bool,
        include_production: bool,
        ignore_sunset: bool,
        days_ahead: i64,
    ) -> AppResult<Value> {
        let loc = &self.config.location;
        let pv = &self.config.pv_system;
        let tz = parse_tz(&loc.timezone);
        let now_local = Utc::now().with_timezone(&tz);
        let day = target_date.unwrap_or_else(|| now_local.date_naive());
        let end_day = day + Duration::days(days_ahead.max(0));
        let (sr, ss) = get_sunrise_sunset(loc.latitude, loc.longitude, day, &loc.timezone);

        let mut services = serde_json::Map::new();
        let mut has_new_data = false;

        // Open-Meteo
        match fetch_open_meteo(&self.http, loc, pv, day, end_day).await {
            Ok(all_hours) if !all_hours.is_empty() => {
                let mut primary_id = None;
                let mut any_created = false;
                let mut cur = day;
                while cur <= end_day {
                    let cur_str = cur.format("%Y-%m-%d").to_string();
                    let has_cur = all_hours.iter().any(|h| h.time.starts_with(&cur_str));
                    if cur == day || has_cur {
                        let (csr, css) = get_sunrise_sunset(loc.latitude, loc.longitude, cur, &loc.timezone);
                        let (fid, created) = self
                            .db
                            .save_weather_forecast(
                                cur,
                                loc.latitude,
                                loc.longitude,
                                Some(&csr.to_rfc3339()),
                                Some(&css.to_rfc3339()),
                                &all_hours,
                            )
                            .await?;
                        any_created |= created;
                        if primary_id.is_none() || cur == day {
                            primary_id = Some(fid);
                        }
                    }
                    cur += Duration::days(1);
                }
                if any_created {
                    has_new_data = true;
                }
                services.insert(
                    "open_meteo".to_string(),
                    json!({
                        "status": if any_created { "saved" } else { "unchanged" },
                        "id": primary_id,
                    }),
                );
            }
            Ok(_) => {
                services.insert("open_meteo".to_string(), json!({ "status": "no_data" }));
            }
            Err(e) => {
                warn!("Open-Meteo fetch failed: {e}");
                services.insert(
                    "open_meteo".to_string(),
                    json!({ "status": "error", "error": e.to_string() }),
                );
            }
        }

        // Forecast.Solar
        match fetch_forecast_solar(&self.http, loc, pv).await {
            Ok(payload) => {
                match self
                    .db
                    .save_forecast_solar(&ForecastSolarInput {
                        target_date: day.format("%Y-%m-%d").to_string(),
                        latitude: loc.latitude,
                        longitude: loc.longitude,
                        surface_tilt: pv.surface_tilt,
                        surface_azimuth: pv.surface_azimuth,
                        system_capacity_kw: pv.capacity_kw,
                        result_payload: payload,
                    })
                    .await?
                {
                    Some((id, created)) => {
                        if created {
                            has_new_data = true;
                        }
                        services.insert(
                            "forecast_solar".to_string(),
                            json!({
                                "status": if created { "saved" } else { "unchanged" },
                                "id": id,
                            }),
                        );
                    }
                    None => {
                        services.insert("forecast_solar".to_string(), json!({ "status": "no_data" }));
                    }
                }
            }
            Err(e) => {
                warn!("Forecast.Solar fetch failed: {e}");
                services.insert(
                    "forecast_solar".to_string(),
                    json!({ "status": "error", "error": e.to_string() }),
                );
            }
        }

        // Post-sunset inverter production capture
        let production = if !include_production {
            json!({ "status": "disabled" })
        } else if !ignore_sunset && now_local < ss {
            json!({ "status": "skipped_before_sunset", "sunset": ss.format("%H:%M").to_string() })
        } else if !force && self.db.has_real_production(day).await? {
            json!({ "status": "skipped_exists" })
        } else {
            match self.sigen.get_daily_pv_kwh().await {
                Ok(kwh) => {
                    self.db
                        .save_real_production(day, kwh, Some("Sigen Modbus auto-capture"))
                        .await?;
                    info!(date = %day, kwh = kwh, "Captured real PV production from Sigen");
                    json!({ "status": "saved", "energy_kwh": (kwh * 100.0).round() / 100.0 })
                }
                Err(e) => {
                    warn!("Failed to capture Sigen daily PV kWh: {e}");
                    json!({ "status": "error", "error": e.to_string() })
                }
            }
        };

        Ok(json!({
            "date": day.format("%Y-%m-%d").to_string(),
            "end_date": end_day.format("%Y-%m-%d").to_string(),
            "sunrise": sr.to_rfc3339(),
            "sunset": ss.to_rfc3339(),
            "services": services,
            "has_new_data": has_new_data,
            "production": production,
        }))
    }

    pub async fn add_real_production(
        &self,
        date: NaiveDate,
        energy_kwh: f64,
        force: bool,
        notes: Option<&str>,
    ) -> AppResult<bool> {
        if energy_kwh < 0.0 {
            return Err(AppError::Validation(
                "actual_energy_kwh must be non-negative".to_string(),
            ));
        }
        if !force && self.db.has_real_production(date).await? {
            return Ok(false);
        }
        self.db.save_real_production(date, energy_kwh, notes).await?;
        Ok(true)
    }

    pub async fn recalculate_report_data(
        &self,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
    ) -> AppResult<ReportData> {
        let mut days = self.db.load_report_days(start_date, end_date).await?;
        let loc = &self.config.location;
        let pv = &self.config.pv_system;
        let tz = parse_tz(&loc.timezone);

        for day in &mut days {
            let Ok(day_date) = NaiveDate::parse_from_str(&day.date, "%Y-%m-%d") else {
                continue;
            };
            if day.hourly.is_empty() && !day.has_forecast_solar {
                continue;
            }
            let lat = day.latitude.unwrap_or(loc.latitude);
            let lon = day.longitude.unwrap_or(loc.longitude);
            let (sr, ss) = get_sunrise_sunset(lat, lon, day_date, &loc.timezone);
            let daylight = filter_daylight_hours(sr, ss, &day.hourly, tz);

            let fs_rec = if day.has_forecast_solar {
                self.db.get_forecast_solar(day_date).await?
            } else {
                None
            };

            let day_loc = crate::config::LocationConfig {
                latitude: lat,
                longitude: lon,
                timezone: loc.timezone.clone(),
            };
            let preds = calculate_all(
                &daylight,
                &day_loc,
                pv,
                tz,
                fs_rec.as_ref(),
                day_date,
            );
            if !preds.is_empty() {
                day.predictions = preds;
            }
        }

        Ok(summarize_report_days(days))
    }

    pub async fn get_day_details(&self, date: NaiveDate) -> AppResult<Value> {
        let weather = self.db.get_weather_forecast(date).await?;
        let weather_snaps = self.db.list_weather_snapshots(date).await?;
        let fs = self.db.get_forecast_solar(date).await?;
        let fs_snaps = self.db.list_forecast_solar_snapshots(date).await?;
        let real = self.db.get_real_production(date).await?;
        let report = self.recalculate_report_data(Some(date), Some(date)).await?;
        Ok(json!({
            "date": date.format("%Y-%m-%d").to_string(),
            "summary_day": report.days.into_iter().next(),
            "weather": weather,
            "weather_snapshots_count": weather_snaps.len(),
            "forecast_solar": fs,
            "forecast_solar_snapshots_count": fs_snaps.len(),
            "real_production": real,
        }))
    }
}
