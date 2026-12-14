use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};
use std::collections::{BTreeMap, BTreeSet};

use crate::db::models::{
    compute_forecast_solar_content_hash, compute_weather_content_hash, DayRecord,
    ForecastSolarHour, ForecastSolarInput, ForecastSolarRecord, RealProductionRecord,
    TelemetrySnapshot, WeatherForecastRecord, WeatherHourInput,
};
use crate::error::AppResult;

pub async fn initialize(pool: &SqlitePool) -> AppResult<()> {
    let stmts = [
        "CREATE TABLE IF NOT EXISTS weather_forecasts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date DATE NOT NULL,
            latitude REAL NOT NULL,
            longitude REAL NOT NULL,
            sunrise DATETIME,
            sunset DATETIME,
            generated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            content_hash TEXT,
            UNIQUE (date, content_hash)
        )",
        "CREATE TABLE IF NOT EXISTS hourly_weather (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            forecast_id INTEGER NOT NULL,
            hour_time DATETIME NOT NULL,
            temperature_2m REAL,
            precipitation_probability REAL,
            cloud_cover INTEGER,
            cloud_cover_low INTEGER,
            cloud_cover_mid INTEGER,
            cloud_cover_high INTEGER,
            wind_speed_10m REAL,
            wind_direction_10m REAL,
            wind_speed_80m REAL,
            wind_direction_80m REAL,
            wind_speed_120m REAL,
            wind_direction_120m REAL,
            shortwave_radiation REAL,
            direct_normal_irradiance REAL,
            diffuse_radiation REAL,
            global_tilted_irradiance REAL,
            snowfall REAL,
            snow_depth REAL,
            FOREIGN KEY (forecast_id) REFERENCES weather_forecasts(id)
        )",
        "CREATE TABLE IF NOT EXISTS pv_forecast_energy (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            forecast_id INTEGER NOT NULL,
            algorithm_name TEXT NOT NULL,
            predicted_energy_kwh REAL NOT NULL,
            calculated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (forecast_id) REFERENCES weather_forecasts(id)
        )",
        "CREATE TABLE IF NOT EXISTS pv_real_production (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date DATE UNIQUE NOT NULL,
            actual_energy_kwh REAL NOT NULL,
            recorded_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            notes TEXT
        )",
        "CREATE TABLE IF NOT EXISTS forecast_solar_forecasts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date DATE NOT NULL,
            latitude REAL NOT NULL,
            longitude REAL NOT NULL,
            surface_tilt REAL NOT NULL,
            surface_azimuth REAL NOT NULL,
            system_capacity_kw REAL NOT NULL,
            watt_hours_day REAL,
            raw_json TEXT,
            fetched_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            content_hash TEXT,
            UNIQUE (date, content_hash)
        )",
        "CREATE TABLE IF NOT EXISTS forecast_solar_hourly (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            forecast_solar_id INTEGER NOT NULL,
            timestamp DATETIME NOT NULL,
            watts REAL,
            watt_hours_period REAL,
            watt_hours REAL,
            FOREIGN KEY (forecast_solar_id) REFERENCES forecast_solar_forecasts(id)
        )",
        "CREATE TABLE IF NOT EXISTS sigen_telemetry_snapshots (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            recorded_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            pv_power_kw REAL,
            battery_power_kw REAL,
            grid_power_kw REAL,
            house_load_kw REAL,
            battery_soc_percent REAL,
            pv_daily_kwh REAL,
            grid_status TEXT,
            ems_work_mode TEXT
        )",
        "CREATE INDEX IF NOT EXISTS idx_weather_forecasts_date_id ON weather_forecasts(date, id DESC)",
        "CREATE INDEX IF NOT EXISTS idx_forecast_solar_date_id ON forecast_solar_forecasts(date, id DESC)",
        "CREATE INDEX IF NOT EXISTS idx_sigen_telemetry_recorded_at ON sigen_telemetry_snapshots(recorded_at DESC)",
    ];

    for sql in stmts {
        sqlx::query(sql).execute(pool).await?;
    }

    // Migration: pre-existing hourly_weather tables lack the wind-vector
    // columns added in v0.5.0 and the snow columns added in v0.6.0. SQLite
    // has no ADD COLUMN IF NOT EXISTS, so check PRAGMA table_info and add
    // only what is missing. Old rows keep NULL and load back as None.
    let existing: Vec<String> = sqlx::query("PRAGMA table_info(hourly_weather)")
        .fetch_all(pool)
        .await?
        .iter()
        .map(|r| r.get::<String, _>("name"))
        .collect();
    for (col, ty) in [
        ("wind_direction_10m", "REAL"),
        ("wind_speed_80m", "REAL"),
        ("wind_direction_80m", "REAL"),
        ("wind_speed_120m", "REAL"),
        ("wind_direction_120m", "REAL"),
        ("snowfall", "REAL"),
        ("snow_depth", "REAL"),
    ] {
        if !existing.iter().any(|c| c == col) {
            sqlx::query(&format!("ALTER TABLE hourly_weather ADD COLUMN {col} {ty}"))
                .execute(pool)
                .await?;
        }
    }
    Ok(())
}

async fn load_hourly_weather(pool: &SqlitePool, forecast_id: i64) -> AppResult<Vec<WeatherHourInput>> {
    let rows = sqlx::query(
        "SELECT hour_time, temperature_2m, precipitation_probability, cloud_cover,
                cloud_cover_low, cloud_cover_mid, cloud_cover_high, wind_speed_10m,
                wind_direction_10m, wind_speed_80m, wind_direction_80m,
                wind_speed_120m, wind_direction_120m,
                shortwave_radiation, direct_normal_irradiance, diffuse_radiation, global_tilted_irradiance,
                snowfall, snow_depth
         FROM hourly_weather
         WHERE forecast_id = ?
         ORDER BY hour_time ASC",
    )
    .bind(forecast_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| WeatherHourInput {
            time: r.get("hour_time"),
            temperature_2m: r.get("temperature_2m"),
            precipitation_probability: r.get("precipitation_probability"),
            cloud_cover: r.get("cloud_cover"),
            cloud_cover_low: r.get("cloud_cover_low"),
            cloud_cover_mid: r.get("cloud_cover_mid"),
            cloud_cover_high: r.get("cloud_cover_high"),
            wind_speed_10m: r.get("wind_speed_10m"),
            wind_direction_10m: r.get("wind_direction_10m"),
            wind_speed_80m: r.get("wind_speed_80m"),
            wind_direction_80m: r.get("wind_direction_80m"),
            wind_speed_120m: r.get("wind_speed_120m"),
            wind_direction_120m: r.get("wind_direction_120m"),
            shortwave_radiation: r.get("shortwave_radiation"),
            direct_normal_irradiance: r.get("direct_normal_irradiance"),
            diffuse_radiation: r.get("diffuse_radiation"),
            global_tilted_irradiance: r.get("global_tilted_irradiance"),
            snowfall: r.get("snowfall"),
            snow_depth: r.get("snow_depth"),
        })
        .collect())
}

pub async fn save_weather_forecast(
    pool: &SqlitePool,
    date: NaiveDate,
    latitude: f64,
    longitude: f64,
    sunrise: Option<&str>,
    sunset: Option<&str>,
    hourly: &[WeatherHourInput],
) -> AppResult<(i64, bool)> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let day_hours: Vec<WeatherHourInput> = {
        let matching: Vec<_> = hourly
            .iter()
            .filter(|h| h.time.starts_with(&date_str))
            .cloned()
            .collect();
        if matching.is_empty() {
            hourly.to_vec()
        } else {
            matching
        }
    };
    let content_hash = compute_weather_content_hash(&day_hours);

    if let Some(existing) = sqlx::query(
        "SELECT id FROM weather_forecasts WHERE date = ? AND content_hash = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(&date_str)
    .bind(&content_hash)
    .fetch_optional(pool)
    .await?
    {
        return Ok((existing.get::<i64, _>("id"), false));
    }

    let mut tx = pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO weather_forecasts (date, latitude, longitude, sunrise, sunset, content_hash)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&date_str)
    .bind(latitude)
    .bind(longitude)
    .bind(sunrise)
    .bind(sunset)
    .bind(&content_hash)
    .execute(&mut *tx)
    .await?;

    let forecast_id = res.last_insert_rowid();
    for h in &day_hours {
        sqlx::query(
            "INSERT INTO hourly_weather (
                forecast_id, hour_time, temperature_2m, precipitation_probability, cloud_cover,
                cloud_cover_low, cloud_cover_mid, cloud_cover_high, wind_speed_10m,
                wind_direction_10m, wind_speed_80m, wind_direction_80m,
                wind_speed_120m, wind_direction_120m,
                shortwave_radiation, direct_normal_irradiance, diffuse_radiation, global_tilted_irradiance,
                snowfall, snow_depth
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(forecast_id)
        .bind(&h.time)
        .bind(h.temperature_2m)
        .bind(h.precipitation_probability)
        .bind(h.cloud_cover)
        .bind(h.cloud_cover_low)
        .bind(h.cloud_cover_mid)
        .bind(h.cloud_cover_high)
        .bind(h.wind_speed_10m)
        .bind(h.wind_direction_10m)
        .bind(h.wind_speed_80m)
        .bind(h.wind_direction_80m)
        .bind(h.wind_speed_120m)
        .bind(h.wind_direction_120m)
        .bind(h.shortwave_radiation)
        .bind(h.direct_normal_irradiance)
        .bind(h.diffuse_radiation)
        .bind(h.global_tilted_irradiance)
        .bind(h.snowfall)
        .bind(h.snow_depth)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok((forecast_id, true))
}

pub async fn get_weather_forecast(
    pool: &SqlitePool,
    date: NaiveDate,
) -> AppResult<Option<WeatherForecastRecord>> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let row = sqlx::query(
        "SELECT id, CAST(date AS TEXT) AS date_str, latitude, longitude, CAST(sunrise AS TEXT) AS sunrise,
                CAST(sunset AS TEXT) AS sunset, CAST(generated_at AS TEXT) AS generated_at, content_hash
         FROM weather_forecasts WHERE date = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(&date_str)
    .fetch_optional(pool)
    .await?;

    let Some(r) = row else {
        return Ok(None);
    };
    let id: i64 = r.get("id");
    let hourly = load_hourly_weather(pool, id).await?;
    Ok(Some(WeatherForecastRecord {
        id,
        date: r.get("date_str"),
        latitude: r.get("latitude"),
        longitude: r.get("longitude"),
        sunrise: r.get("sunrise"),
        sunset: r.get("sunset"),
        generated_at: r.get("generated_at"),
        content_hash: r.get("content_hash"),
        hourly,
    }))
}

pub async fn list_weather_snapshots(
    pool: &SqlitePool,
    date: NaiveDate,
) -> AppResult<Vec<WeatherForecastRecord>> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let rows = sqlx::query(
        "SELECT id, CAST(date AS TEXT) AS date_str, latitude, longitude, CAST(sunrise AS TEXT) AS sunrise,
                CAST(sunset AS TEXT) AS sunset, CAST(generated_at AS TEXT) AS generated_at, content_hash
         FROM weather_forecasts WHERE date = ? ORDER BY id ASC",
    )
    .bind(&date_str)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let id: i64 = r.get("id");
        let hourly = load_hourly_weather(pool, id).await?;
        out.push(WeatherForecastRecord {
            id,
            date: r.get("date_str"),
            latitude: r.get("latitude"),
            longitude: r.get("longitude"),
            sunrise: r.get("sunrise"),
            sunset: r.get("sunset"),
            generated_at: r.get("generated_at"),
            content_hash: r.get("content_hash"),
            hourly,
        });
    }
    Ok(out)
}

pub async fn save_pv_prediction(
    pool: &SqlitePool,
    forecast_id: i64,
    algorithm_name: &str,
    predicted_energy_kwh: f64,
) -> AppResult<()> {
    if let Some(existing) = sqlx::query(
        "SELECT id FROM pv_forecast_energy WHERE forecast_id = ? AND algorithm_name = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(forecast_id)
    .bind(algorithm_name)
    .fetch_optional(pool)
    .await?
    {
        let id: i64 = existing.get("id");
        sqlx::query(
            "UPDATE pv_forecast_energy SET predicted_energy_kwh = ?, calculated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(predicted_energy_kwh)
        .bind(id)
        .execute(pool)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO pv_forecast_energy (forecast_id, algorithm_name, predicted_energy_kwh) VALUES (?, ?, ?)",
        )
        .bind(forecast_id)
        .bind(algorithm_name)
        .bind(predicted_energy_kwh)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn save_real_production(
    pool: &SqlitePool,
    date: NaiveDate,
    actual_energy_kwh: f64,
    notes: Option<&str>,
) -> AppResult<()> {
    let date_str = date.format("%Y-%m-%d").to_string();
    if let Some(existing) =
        sqlx::query("SELECT id FROM pv_real_production WHERE date = ?")
            .bind(&date_str)
            .fetch_optional(pool)
            .await?
    {
        let id: i64 = existing.get("id");
        if let Some(n) = notes {
            sqlx::query(
                "UPDATE pv_real_production SET actual_energy_kwh = ?, recorded_at = CURRENT_TIMESTAMP, notes = ? WHERE id = ?",
            )
            .bind(actual_energy_kwh)
            .bind(n)
            .bind(id)
            .execute(pool)
            .await?;
        } else {
            sqlx::query(
                "UPDATE pv_real_production SET actual_energy_kwh = ?, recorded_at = CURRENT_TIMESTAMP WHERE id = ?",
            )
            .bind(actual_energy_kwh)
            .bind(id)
            .execute(pool)
            .await?;
        }
    } else {
        sqlx::query(
            "INSERT INTO pv_real_production (date, actual_energy_kwh, recorded_at, notes) VALUES (?, ?, CURRENT_TIMESTAMP, ?)",
        )
        .bind(&date_str)
        .bind(actual_energy_kwh)
        .bind(notes)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn get_real_production(
    pool: &SqlitePool,
    date: NaiveDate,
) -> AppResult<Option<RealProductionRecord>> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let row = sqlx::query(
        "SELECT id, CAST(date AS TEXT) AS date_str, actual_energy_kwh, CAST(recorded_at AS TEXT) AS recorded_at, notes
         FROM pv_real_production WHERE date = ?",
    )
    .bind(&date_str)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| RealProductionRecord {
        id: r.get("id"),
        date: r.get("date_str"),
        actual_energy_kwh: r.get("actual_energy_kwh"),
        recorded_at: r.get("recorded_at"),
        notes: r.get("notes"),
    }))
}

pub async fn save_forecast_solar(
    pool: &SqlitePool,
    input: &ForecastSolarInput,
) -> AppResult<Option<(i64, bool)>> {
    let payload = &input.result_payload;
    let watts_map = payload.get("watts").and_then(|v| v.as_object());
    let wh_period_map = payload.get("watt_hours_period").and_then(|v| v.as_object());
    let wh_cum_map = payload.get("watt_hours").and_then(|v| v.as_object());
    let wh_day_map = payload.get("watt_hours_day").and_then(|v| v.as_object());

    let mut target_dates = vec![input.target_date.clone()];
    if let Some(day_map) = wh_day_map {
        for k in day_map.keys() {
            let d = k.chars().take(10).collect::<String>();
            if d.len() == 10 && !target_dates.contains(&d) {
                target_dates.push(d);
            }
        }
    }

    let mut all_ts = BTreeSet::new();
    for map in [watts_map, wh_period_map, wh_cum_map].into_iter().flatten() {
        for k in map.keys() {
            all_ts.insert(k.clone());
        }
    }

    let raw_json_str = serde_json::to_string(payload).unwrap_or_default();
    let mut primary_id: Option<i64> = None;
    let mut any_created = false;

    for d_str in target_dates {
        let wh_day_val = wh_day_map
            .and_then(|m| m.get(&d_str))
            .and_then(|v| v.as_f64());

        let mut hourly = Vec::new();
        for ts in &all_ts {
            if ts.starts_with(&d_str) {
                hourly.push(ForecastSolarHour {
                    timestamp: ts.clone(),
                    watts: watts_map.and_then(|m| m.get(ts)).and_then(|v| v.as_f64()),
                    watt_hours_period: wh_period_map.and_then(|m| m.get(ts)).and_then(|v| v.as_f64()),
                    watt_hours: wh_cum_map.and_then(|m| m.get(ts)).and_then(|v| v.as_f64()),
                });
            }
        }

        let content_hash = compute_forecast_solar_content_hash(&d_str, wh_day_val, &hourly);
        if let Some(existing) = sqlx::query(
            "SELECT id FROM forecast_solar_forecasts WHERE date = ? AND content_hash = ? ORDER BY id DESC LIMIT 1",
        )
        .bind(&d_str)
        .bind(&content_hash)
        .fetch_optional(pool)
        .await?
        {
            let fs_id: i64 = existing.get("id");
            if primary_id.is_none() || d_str == input.target_date {
                primary_id = Some(fs_id);
            }
            continue;
        }

        let mut tx = pool.begin().await?;
        let res = sqlx::query(
            "INSERT INTO forecast_solar_forecasts (
                date, latitude, longitude, surface_tilt, surface_azimuth,
                system_capacity_kw, watt_hours_day, raw_json, content_hash
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&d_str)
        .bind(input.latitude)
        .bind(input.longitude)
        .bind(input.surface_tilt)
        .bind(input.surface_azimuth)
        .bind(input.system_capacity_kw)
        .bind(wh_day_val)
        .bind(&raw_json_str)
        .bind(&content_hash)
        .execute(&mut *tx)
        .await?;

        let fs_id = res.last_insert_rowid();
        for h in &hourly {
            sqlx::query(
                "INSERT INTO forecast_solar_hourly (forecast_solar_id, timestamp, watts, watt_hours_period, watt_hours)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(fs_id)
            .bind(&h.timestamp)
            .bind(h.watts)
            .bind(h.watt_hours_period)
            .bind(h.watt_hours)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        any_created = true;
        if primary_id.is_none() || d_str == input.target_date {
            primary_id = Some(fs_id);
        }
    }

    Ok(primary_id.map(|id| (id, any_created)))
}

async fn load_forecast_solar_hourly(pool: &SqlitePool, fs_id: i64) -> AppResult<Vec<ForecastSolarHour>> {
    let rows = sqlx::query(
        "SELECT CAST(timestamp AS TEXT) AS ts, watts, watt_hours_period, watt_hours
         FROM forecast_solar_hourly WHERE forecast_solar_id = ? ORDER BY timestamp ASC",
    )
    .bind(fs_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| ForecastSolarHour {
            timestamp: r.get("ts"),
            watts: r.get("watts"),
            watt_hours_period: r.get("watt_hours_period"),
            watt_hours: r.get("watt_hours"),
        })
        .collect())
}

pub async fn get_forecast_solar(
    pool: &SqlitePool,
    date: NaiveDate,
) -> AppResult<Option<ForecastSolarRecord>> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let row = sqlx::query(
        "SELECT id, CAST(date AS TEXT) AS date_str, latitude, longitude, surface_tilt, surface_azimuth,
                system_capacity_kw, watt_hours_day, raw_json, CAST(fetched_at AS TEXT) AS fetched_at, content_hash
         FROM forecast_solar_forecasts WHERE date = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(&date_str)
    .fetch_optional(pool)
    .await?;
    let Some(r) = row else {
        return Ok(None);
    };
    let id: i64 = r.get("id");
    let hourly = load_forecast_solar_hourly(pool, id).await?;
    Ok(Some(ForecastSolarRecord {
        id,
        date: r.get("date_str"),
        latitude: r.get("latitude"),
        longitude: r.get("longitude"),
        surface_tilt: r.get("surface_tilt"),
        surface_azimuth: r.get("surface_azimuth"),
        system_capacity_kw: r.get("system_capacity_kw"),
        watt_hours_day: r.get("watt_hours_day"),
        raw_json: r.get("raw_json"),
        fetched_at: r.get("fetched_at"),
        content_hash: r.get("content_hash"),
        hourly,
    }))
}

pub async fn list_forecast_solar_snapshots(
    pool: &SqlitePool,
    date: NaiveDate,
) -> AppResult<Vec<ForecastSolarRecord>> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let rows = sqlx::query(
        "SELECT id, CAST(date AS TEXT) AS date_str, latitude, longitude, surface_tilt, surface_azimuth,
                system_capacity_kw, watt_hours_day, raw_json, CAST(fetched_at AS TEXT) AS fetched_at, content_hash
         FROM forecast_solar_forecasts WHERE date = ? ORDER BY id ASC",
    )
    .bind(&date_str)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let id: i64 = r.get("id");
        let hourly = load_forecast_solar_hourly(pool, id).await?;
        out.push(ForecastSolarRecord {
            id,
            date: r.get("date_str"),
            latitude: r.get("latitude"),
            longitude: r.get("longitude"),
            surface_tilt: r.get("surface_tilt"),
            surface_azimuth: r.get("surface_azimuth"),
            system_capacity_kw: r.get("system_capacity_kw"),
            watt_hours_day: r.get("watt_hours_day"),
            raw_json: r.get("raw_json"),
            fetched_at: r.get("fetched_at"),
            content_hash: r.get("content_hash"),
            hourly,
        });
    }
    Ok(out)
}

pub async fn load_report_days(
    pool: &SqlitePool,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
) -> AppResult<Vec<DayRecord>> {
    let start_s = start_date.map(|d| d.format("%Y-%m-%d").to_string());
    let end_s = end_date.map(|d| d.format("%Y-%m-%d").to_string());

    let wf_rows = sqlx::query(
        "SELECT wf.id, CAST(wf.date AS TEXT) AS date_str, wf.latitude, wf.longitude,
                CAST(wf.sunrise AS TEXT) AS sunrise, CAST(wf.sunset AS TEXT) AS sunset,
                CAST(wf.generated_at AS TEXT) AS generated_at,
                (SELECT COUNT(*) FROM weather_forecasts wf2 WHERE wf2.date = wf.date) AS snap_cnt
         FROM weather_forecasts wf
         WHERE wf.id IN (SELECT MAX(id) FROM weather_forecasts GROUP BY date)
           AND (? IS NULL OR wf.date >= ?)
           AND (? IS NULL OR wf.date <= ?)
         ORDER BY wf.date DESC",
    )
    .bind(&start_s)
    .bind(&start_s)
    .bind(&end_s)
    .bind(&end_s)
    .fetch_all(pool)
    .await?;

    let mut day_map: BTreeMap<String, DayRecord> = BTreeMap::new();
    for r in wf_rows {
        let fid: i64 = r.get("id");
        let d_str: String = r.get("date_str");
        let hourly = load_hourly_weather(pool, fid).await?;

        let clouds: Vec<f64> = hourly
            .iter()
            .filter_map(|h| h.cloud_cover.map(|c| c as f64))
            .collect();
        let temps: Vec<f64> = hourly.iter().filter_map(|h| h.temperature_2m).collect();
        let avg_cloud = if !clouds.is_empty() {
            Some((clouds.iter().sum::<f64>() / clouds.len() as f64 * 10.0).round() / 10.0)
        } else {
            None
        };
        let avg_temp = if !temps.is_empty() {
            Some((temps.iter().sum::<f64>() / temps.len() as f64 * 10.0).round() / 10.0)
        } else {
            None
        };

        let pred_rows = sqlx::query(
            "SELECT algorithm_name, predicted_energy_kwh FROM pv_forecast_energy WHERE forecast_id = ?",
        )
        .bind(fid)
        .fetch_all(pool)
        .await?;
        let mut predictions = BTreeMap::new();
        for pr in pred_rows {
            predictions.insert(pr.get::<String, _>("algorithm_name"), pr.get::<f64, _>("predicted_energy_kwh"));
        }

        day_map.insert(
            d_str.clone(),
            DayRecord {
                date: d_str,
                forecast_id: Some(fid),
                latitude: Some(r.get("latitude")),
                longitude: Some(r.get("longitude")),
                sunrise: r.get("sunrise"),
                sunset: r.get("sunset"),
                generated_at: r.get("generated_at"),
                predictions,
                actual_energy_kwh: None,
                notes: None,
                recorded_at: None,
                avg_cloud_cover: avg_cloud,
                avg_temp_c: avg_temp,
                hours_count: hourly.len(),
                snapshots_count: r.get("snap_cnt"),
                has_forecast_solar: false,
                comparisons: BTreeMap::new(),
                hourly,
            },
        );
    }

    let fs_rows = sqlx::query(
        "SELECT DISTINCT CAST(date AS TEXT) AS date_str FROM forecast_solar_forecasts
         WHERE (? IS NULL OR date >= ?) AND (? IS NULL OR date <= ?)",
    )
    .bind(&start_s)
    .bind(&start_s)
    .bind(&end_s)
    .bind(&end_s)
    .fetch_all(pool)
    .await?;
    for r in fs_rows {
        let d_str: String = r.get("date_str");
        if let Some(entry) = day_map.get_mut(&d_str) {
            entry.has_forecast_solar = true;
        }
    }

    let real_rows = sqlx::query(
        "SELECT CAST(date AS TEXT) AS date_str, actual_energy_kwh, CAST(recorded_at AS TEXT) AS recorded_at, notes
         FROM pv_real_production
         WHERE (? IS NULL OR date >= ?) AND (? IS NULL OR date <= ?)",
    )
    .bind(&start_s)
    .bind(&start_s)
    .bind(&end_s)
    .bind(&end_s)
    .fetch_all(pool)
    .await?;
    for r in real_rows {
        let d_str: String = r.get("date_str");
        let actual: f64 = r.get("actual_energy_kwh");
        let rec_at: Option<String> = r.get("recorded_at");
        let notes: Option<String> = r.get("notes");
        let entry = day_map.entry(d_str.clone()).or_insert(DayRecord {
            date: d_str,
            forecast_id: None,
            latitude: None,
            longitude: None,
            sunrise: None,
            sunset: None,
            generated_at: None,
            predictions: BTreeMap::new(),
            actual_energy_kwh: None,
            notes: None,
            recorded_at: None,
            avg_cloud_cover: None,
            avg_temp_c: None,
            hours_count: 0,
            snapshots_count: 0,
            has_forecast_solar: false,
            comparisons: BTreeMap::new(),
            hourly: Vec::new(),
        });
        entry.actual_energy_kwh = Some(actual);
        entry.recorded_at = rec_at;
        entry.notes = notes;
    }

    let mut days: Vec<DayRecord> = day_map.into_values().collect();
    days.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(days)
}

pub async fn cleanup_orphans(pool: &SqlitePool) -> AppResult<Value> {
    let r1 = sqlx::query("DELETE FROM hourly_weather WHERE forecast_id NOT IN (SELECT id FROM weather_forecasts)")
        .execute(pool)
        .await?
        .rows_affected();
    let r2 = sqlx::query("DELETE FROM pv_forecast_energy WHERE forecast_id NOT IN (SELECT id FROM weather_forecasts)")
        .execute(pool)
        .await?
        .rows_affected();
    let r3 = sqlx::query(
        "DELETE FROM pv_forecast_energy WHERE id NOT IN (SELECT MAX(id) FROM pv_forecast_energy GROUP BY forecast_id, algorithm_name)",
    )
    .execute(pool)
    .await?
    .rows_affected();
    let r4 = sqlx::query("DELETE FROM forecast_solar_hourly WHERE forecast_solar_id NOT IN (SELECT id FROM forecast_solar_forecasts)")
        .execute(pool)
        .await?
        .rows_affected();

    Ok(json!({
        "orphan_hourly": r1,
        "orphan_forecasts": r2,
        "duplicate_forecasts": r3,
        "orphan_forecast_solar_hourly": r4,
    }))
}

pub async fn save_telemetry_snapshot(pool: &SqlitePool, snap: &TelemetrySnapshot) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO sigen_telemetry_snapshots (
            recorded_at, pv_power_kw, battery_power_kw, grid_power_kw, house_load_kw,
            battery_soc_percent, pv_daily_kwh, grid_status, ems_work_mode
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&snap.recorded_at)
    .bind(snap.pv_power_kw)
    .bind(snap.battery_power_kw)
    .bind(snap.grid_power_kw)
    .bind(snap.house_load_kw)
    .bind(snap.battery_soc_percent)
    .bind(snap.pv_daily_kwh)
    .bind(&snap.grid_status)
    .bind(&snap.ems_work_mode)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_telemetry_history(
    pool: &SqlitePool,
    hours: i64,
) -> AppResult<Vec<TelemetrySnapshot>> {
    let modifier = format!("-{} hours", hours.clamp(1, 720));
    let rows = sqlx::query(
        "SELECT CAST(recorded_at AS TEXT) AS recorded_at, pv_power_kw, battery_power_kw,
                grid_power_kw, house_load_kw, battery_soc_percent, pv_daily_kwh,
                grid_status, ems_work_mode
         FROM sigen_telemetry_snapshots
         WHERE recorded_at >= datetime('now', ?)
         ORDER BY recorded_at ASC",
    )
    .bind(&modifier)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| TelemetrySnapshot {
            recorded_at: r.get("recorded_at"),
            pv_power_kw: r.get("pv_power_kw"),
            battery_power_kw: r.get("battery_power_kw"),
            grid_power_kw: r.get("grid_power_kw"),
            house_load_kw: r.get("house_load_kw"),
            battery_soc_percent: r.get("battery_soc_percent"),
            pv_daily_kwh: r.get("pv_daily_kwh"),
            grid_status: r.get("grid_status"),
            ems_work_mode: r.get("ems_work_mode"),
        })
        .collect())
}

pub async fn get_telemetry_range(
    pool: &SqlitePool,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> AppResult<Vec<TelemetrySnapshot>> {
    // recorded_at is stored as RFC 3339 UTC text; identically shaped strings
    // sort chronologically, so a plain TEXT range comparison is safe.
    let rows = sqlx::query(
        "SELECT CAST(recorded_at AS TEXT) AS recorded_at, pv_power_kw, battery_power_kw,
                grid_power_kw, house_load_kw, battery_soc_percent, pv_daily_kwh,
                grid_status, ems_work_mode
         FROM sigen_telemetry_snapshots
         WHERE recorded_at >= ? AND recorded_at <= ?
         ORDER BY recorded_at ASC",
    )
    .bind(start.to_rfc3339())
    .bind(end.to_rfc3339())
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| TelemetrySnapshot {
            recorded_at: r.get("recorded_at"),
            pv_power_kw: r.get("pv_power_kw"),
            battery_power_kw: r.get("battery_power_kw"),
            grid_power_kw: r.get("grid_power_kw"),
            house_load_kw: r.get("house_load_kw"),
            battery_soc_percent: r.get("battery_soc_percent"),
            pv_daily_kwh: r.get("pv_daily_kwh"),
            grid_status: r.get("grid_status"),
            ems_work_mode: r.get("ems_work_mode"),
        })
        .collect())
}
