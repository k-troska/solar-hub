pub mod models;
pub mod postgres;
pub mod sqlite;

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::{PgPool, SqlitePool};
use std::path::Path;

use crate::error::{AppError, AppResult};
use models::{
    DayRecord, ForecastSolarInput, ForecastSolarRecord, RealProductionRecord, ReportData,
    TelemetrySnapshot, WeatherForecastRecord, WeatherHourInput,
};

#[derive(Clone)]
pub enum Database {
    Sqlite(SqlitePool),
    Postgres(PgPool),
}

impl Database {
    pub fn backend_name(&self) -> &'static str {
        match self {
            Database::Sqlite(_) => "sqlite",
            Database::Postgres(_) => "postgresql",
        }
    }

    pub async fn connect(url: &str) -> AppResult<Self> {
        let trimmed = url.trim();
        if trimmed.starts_with("postgres://") || trimmed.starts_with("postgresql://") {
            let pool = PgPool::connect(trimmed).await?;
            let db = Database::Postgres(pool);
            db.initialize().await?;
            Ok(db)
        } else {
            let sqlite_url = if trimmed == "sqlite::memory:" {
                "sqlite::memory:".to_string()
            } else if let Some(rest) = trimmed.strip_prefix("sqlite://") {
                let p = Path::new(rest);
                if let Some(parent) = p.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent).map_err(|e| {
                            AppError::Config(format!(
                                "Failed to create SQLite dir {}: {e}",
                                parent.display()
                            ))
                        })?;
                    }
                }
                if trimmed.contains("?mode=") {
                    trimmed.to_string()
                } else {
                    format!("{trimmed}?mode=rwc")
                }
            } else {
                format!("sqlite://{trimmed}?mode=rwc")
            };
            let pool = SqlitePool::connect(&sqlite_url).await?;
            let db = Database::Sqlite(pool);
            db.initialize().await?;
            Ok(db)
        }
    }

    pub async fn ping(&self) -> AppResult<()> {
        match self {
            Database::Sqlite(pool) => {
                sqlx::query("SELECT 1").execute(pool).await?;
            }
            Database::Postgres(pool) => {
                sqlx::query("SELECT 1").execute(pool).await?;
            }
        }
        Ok(())
    }

    pub async fn initialize(&self) -> AppResult<()> {
        match self {
            Database::Sqlite(pool) => sqlite::initialize(pool).await,
            Database::Postgres(pool) => postgres::initialize(pool).await,
        }
    }

    pub async fn save_weather_forecast(
        &self,
        date: NaiveDate,
        latitude: f64,
        longitude: f64,
        sunrise: Option<&str>,
        sunset: Option<&str>,
        hourly: &[WeatherHourInput],
    ) -> AppResult<(i64, bool)> {
        match self {
            Database::Sqlite(pool) => {
                sqlite::save_weather_forecast(pool, date, latitude, longitude, sunrise, sunset, hourly).await
            }
            Database::Postgres(pool) => {
                postgres::save_weather_forecast(pool, date, latitude, longitude, sunrise, sunset, hourly).await
            }
        }
    }

    pub async fn get_weather_forecast(&self, date: NaiveDate) -> AppResult<Option<WeatherForecastRecord>> {
        match self {
            Database::Sqlite(pool) => sqlite::get_weather_forecast(pool, date).await,
            Database::Postgres(pool) => postgres::get_weather_forecast(pool, date).await,
        }
    }

    pub async fn list_weather_snapshots(&self, date: NaiveDate) -> AppResult<Vec<WeatherForecastRecord>> {
        match self {
            Database::Sqlite(pool) => sqlite::list_weather_snapshots(pool, date).await,
            Database::Postgres(pool) => postgres::list_weather_snapshots(pool, date).await,
        }
    }

    pub async fn save_pv_prediction(
        &self,
        forecast_id: i64,
        algorithm_name: &str,
        predicted_energy_kwh: f64,
    ) -> AppResult<()> {
        match self {
            Database::Sqlite(pool) => {
                sqlite::save_pv_prediction(pool, forecast_id, algorithm_name, predicted_energy_kwh).await
            }
            Database::Postgres(pool) => {
                postgres::save_pv_prediction(pool, forecast_id, algorithm_name, predicted_energy_kwh).await
            }
        }
    }

    pub async fn save_real_production(
        &self,
        date: NaiveDate,
        actual_energy_kwh: f64,
        notes: Option<&str>,
    ) -> AppResult<()> {
        match self {
            Database::Sqlite(pool) => sqlite::save_real_production(pool, date, actual_energy_kwh, notes).await,
            Database::Postgres(pool) => postgres::save_real_production(pool, date, actual_energy_kwh, notes).await,
        }
    }

    pub async fn get_real_production(&self, date: NaiveDate) -> AppResult<Option<RealProductionRecord>> {
        match self {
            Database::Sqlite(pool) => sqlite::get_real_production(pool, date).await,
            Database::Postgres(pool) => postgres::get_real_production(pool, date).await,
        }
    }

    pub async fn has_real_production(&self, date: NaiveDate) -> AppResult<bool> {
        Ok(self.get_real_production(date).await?.is_some())
    }

    pub async fn save_forecast_solar(
        &self,
        input: &ForecastSolarInput,
    ) -> AppResult<Option<(i64, bool)>> {
        match self {
            Database::Sqlite(pool) => sqlite::save_forecast_solar(pool, input).await,
            Database::Postgres(pool) => postgres::save_forecast_solar(pool, input).await,
        }
    }

    pub async fn get_forecast_solar(&self, date: NaiveDate) -> AppResult<Option<ForecastSolarRecord>> {
        match self {
            Database::Sqlite(pool) => sqlite::get_forecast_solar(pool, date).await,
            Database::Postgres(pool) => postgres::get_forecast_solar(pool, date).await,
        }
    }

    pub async fn list_forecast_solar_snapshots(&self, date: NaiveDate) -> AppResult<Vec<ForecastSolarRecord>> {
        match self {
            Database::Sqlite(pool) => sqlite::list_forecast_solar_snapshots(pool, date).await,
            Database::Postgres(pool) => postgres::list_forecast_solar_snapshots(pool, date).await,
        }
    }

    pub async fn load_report_days(
        &self,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
    ) -> AppResult<Vec<DayRecord>> {
        match self {
            Database::Sqlite(pool) => sqlite::load_report_days(pool, start_date, end_date).await,
            Database::Postgres(pool) => postgres::load_report_days(pool, start_date, end_date).await,
        }
    }

    pub async fn get_report_data(
        &self,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
    ) -> AppResult<ReportData> {
        let days = self.load_report_days(start_date, end_date).await?;
        Ok(models::summarize_report_days(days))
    }

    pub async fn cleanup_orphans(&self) -> AppResult<Value> {
        match self {
            Database::Sqlite(pool) => sqlite::cleanup_orphans(pool).await,
            Database::Postgres(pool) => postgres::cleanup_orphans(pool).await,
        }
    }

    pub async fn save_telemetry_snapshot(&self, snap: &TelemetrySnapshot) -> AppResult<()> {
        match self {
            Database::Sqlite(pool) => sqlite::save_telemetry_snapshot(pool, snap).await,
            Database::Postgres(pool) => postgres::save_telemetry_snapshot(pool, snap).await,
        }
    }

    pub async fn get_telemetry_history(&self, hours: i64) -> AppResult<Vec<TelemetrySnapshot>> {
        match self {
            Database::Sqlite(pool) => sqlite::get_telemetry_history(pool, hours).await,
            Database::Postgres(pool) => postgres::get_telemetry_history(pool, hours).await,
        }
    }

    /// Telemetry snapshots with `recorded_at` in `[start, end]` (UTC),
    /// ascending. Generic helper — used by the nowcast module, useful for
    /// any backfill/evaluation tooling.
    pub async fn get_telemetry_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> AppResult<Vec<TelemetrySnapshot>> {
        match self {
            Database::Sqlite(pool) => sqlite::get_telemetry_range(pool, start, end).await,
            Database::Postgres(pool) => postgres::get_telemetry_range(pool, start, end).await,
        }
    }
}
