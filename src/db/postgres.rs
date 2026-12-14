use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use std::collections::{BTreeMap, BTreeSet};

use crate::db::models::{
    compute_forecast_solar_content_hash, compute_weather_content_hash, DayRecord,
    ForecastSolarHour, ForecastSolarInput, ForecastSolarRecord, RealProductionRecord,
    TelemetrySnapshot, WeatherForecastRecord, WeatherHourInput,
};
use crate::error::AppResult;

pub async fn initialize(pool: &PgPool) -> AppResult<()> {
    let stmts = [
        "CREATE TABLE IF NOT EXISTS weather_forecasts (
            id SERIAL PRIMARY KEY,
            date DATE NOT NULL,
            latitude DOUBLE PRECISION NOT NULL,
            longitude DOUBLE PRECISION NOT NULL,
            sunrise TEXT,
            sunset TEXT,
            generated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
            content_hash TEXT,
            UNIQUE (date, content_hash)
        )",
        "CREATE TABLE IF NOT EXISTS hourly_weather (
            id SERIAL PRIMARY KEY,
            forecast_id INTEGER NOT NULL REFERENCES weather_forecasts(id),
            hour_time TEXT NOT NULL,
            temperature_2m DOUBLE PRECISION,
            precipitation_probability DOUBLE PRECISION,
            cloud_cover INTEGER,
            cloud_cover_low INTEGER,
            cloud_cover_mid INTEGER,
            cloud_cover_high INTEGER,
            wind_speed_10m DOUBLE PRECISION,
            wind_direction_10m DOUBLE PRECISION,
            wind_speed_80m DOUBLE PRECISION,
            wind_direction_80m DOUBLE PRECISION,
            wind_speed_120m DOUBLE PRECISION,
            wind_direction_120m DOUBLE PRECISION,
            shortwave_radiation DOUBLE PRECISION,
            direct_normal_irradiance DOUBLE PRECISION,
            diffuse_radiation DOUBLE PRECISION,
            global_tilted_irradiance DOUBLE PRECISION,
            snowfall DOUBLE PRECISION,
            snow_depth DOUBLE PRECISION
        )",
        // Migration for pre-v0.5.0 databases: idempotent column adds (old rows keep NULL).
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS wind_direction_10m DOUBLE PRECISION",
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS wind_speed_80m DOUBLE PRECISION",
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS wind_direction_80m DOUBLE PRECISION",
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS wind_speed_120m DOUBLE PRECISION",
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS wind_direction_120m DOUBLE PRECISION",
        // v0.6.0: snow data collection for snow-cover loss research.
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS snowfall DOUBLE PRECISION",
        "ALTER TABLE hourly_weather ADD COLUMN IF NOT EXISTS snow_depth DOUBLE PRECISION",
        "CREATE TABLE IF NOT EXISTS pv_forecast_energy (
            id SERIAL PRIMARY KEY,
            forecast_id INTEGER NOT NULL REFERENCES weather_forecasts(id),
            algorithm_name TEXT NOT NULL,
            predicted_energy_kwh DOUBLE PRECISION NOT NULL,
            calculated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
        )",
        "CREATE TABLE IF NOT EXISTS pv_real_production (
            id SERIAL PRIMARY KEY,
            date DATE UNIQUE NOT NULL,
            actual_energy_kwh DOUBLE PRECISION NOT NULL,
            recorded_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
            notes TEXT
        )",
        "CREATE TABLE IF NOT EXISTS forecast_solar_forecasts (
            id SERIAL PRIMARY KEY,
            date DATE NOT NULL,
            latitude DOUBLE PRECISION NOT NULL,
            longitude DOUBLE PRECISION NOT NULL,
            surface_tilt DOUBLE PRECISION NOT NULL,
            surface_azimuth DOUBLE PRECISION NOT NULL,
            system_capacity_kw DOUBLE PRECISION NOT NULL,
            watt_hours_day DOUBLE PRECISION,
            raw_json TEXT,
            fetched_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
            content_hash TEXT,
            UNIQUE (date, content_hash)
        )",
        "CREATE TABLE IF NOT EXISTS forecast_solar_hourly (
            id SERIAL PRIMARY KEY,
            forecast_solar_id INTEGER NOT NULL REFERENCES forecast_solar_forecasts(id),
            timestamp TEXT NOT NULL,
            watts DOUBLE PRECISION,
            watt_hours_period DOUBLE PRECISION,
            watt_hours DOUBLE PRECISION
        )",
        "CREATE TABLE IF NOT EXISTS sigen_telemetry_snapshots (
            id SERIAL PRIMARY KEY,
            recorded_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
            pv_power_kw DOUBLE PRECISION,
            battery_power_kw DOUBLE PRECISION,
            grid_power_kw DOUBLE PRECISION,
            house_load_kw DOUBLE PRECISION,
            battery_soc_percent DOUBLE PRECISION,
            pv_daily_kwh DOUBLE PRECISION,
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
    Ok(())
}

async fn load_hourly_weather(pool: &PgPool, forecast_id: i32) -> AppResult<Vec<WeatherHourInput>> {
    let rows = sqlx::query(
        "SELECT hour_time, temperature_2m, precipitation_probability, cloud_cover,
                cloud_cover_low, cloud_cover_mid, cloud_cover_high, wind_speed_10m,
                wind_direction_10m, wind_speed_80m, wind_direction_80m,
                wind_speed_120m, wind_direction_120m,
                shortwave_radiation, direct_normal_irradiance, diffuse_radiation, global_tilted_irradiance,
                snowfall, snow_depth
         FROM hourly_weather
         WHERE forecast_id = $1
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
    pool: &PgPool,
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
        "SELECT id FROM weather_forecasts WHERE date = $1 AND content_hash = $2 ORDER BY id DESC LIMIT 1",
    )
    .bind(date)
    .bind(&content_hash)
    .fetch_optional(pool)
    .await?
    {
        return Ok((existing.get::<i32, _>("id") as i64, false));
    }

    let mut tx = pool.begin().await?;
    let row = sqlx::query(
        "INSERT INTO weather_forecasts (date, latitude, longitude, sunrise, sunset, content_hash)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(date)
    .bind(latitude)
    .bind(longitude)
    .bind(sunrise)
    .bind(sunset)
    .bind(&content_hash)
    .fetch_one(&mut *tx)
    .await?;

    let forecast_id: i32 = row.get("id");
    for h in &day_hours {
        sqlx::query(
            "INSERT INTO hourly_weather (
                forecast_id, hour_time, temperature_2m, precipitation_probability, cloud_cover,
                cloud_cover_low, cloud_cover_mid, cloud_cover_high, wind_speed_10m,
                wind_direction_10m, wind_speed_80m, wind_direction_80m,
                wind_speed_120m, wind_direction_120m,
                shortwave_radiation, direct_normal_irradiance, diffuse_radiation, global_tilted_irradiance,
                snowfall, snow_depth
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)",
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
    Ok((forecast_id as i64, true))
}

pub async fn get_weather_forecast(
    pool: &PgPool,
    date: NaiveDate,
) -> AppResult<Option<WeatherForecastRecord>> {
    let row = sqlx::query(
        "SELECT id, to_char(date, 'YYYY-MM-DD') AS date_str, latitude, longitude, sunrise, sunset,
                to_char(generated_at, 'YYYY-MM-DD HH24:MI:SS') AS generated_at, content_hash
         FROM weather_forecasts WHERE date = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(date)
    .fetch_optional(pool)
    .await?;

    let Some(r) = row else {
        return Ok(None);
    };
    let id: i32 = r.get("id");
    let hourly = load_hourly_weather(pool, id).await?;
    Ok(Some(WeatherForecastRecord {
        id: id as i64,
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
    pool: &PgPool,
    date: NaiveDate,
) -> AppResult<Vec<WeatherForecastRecord>> {
    let rows = sqlx::query(
        "SELECT id, to_char(date, 'YYYY-MM-DD') AS date_str, latitude, longitude, sunrise, sunset,
                to_char(generated_at, 'YYYY-MM-DD HH24:MI:SS') AS generated_at, content_hash
         FROM weather_forecasts WHERE date = $1 ORDER BY id ASC",
    )
    .bind(date)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let id: i32 = r.get("id");
        let hourly = load_hourly_weather(pool, id).await?;
        out.push(WeatherForecastRecord {
            id: id as i64,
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
    pool: &PgPool,
    forecast_id: i64,
    algorithm_name: &str,
    predicted_energy_kwh: f64,
) -> AppResult<()> {
    let fid = forecast_id as i32;
    if let Some(existing) = sqlx::query(
        "SELECT id FROM pv_forecast_energy WHERE forecast_id = $1 AND algorithm_name = $2 ORDER BY id DESC LIMIT 1",
    )
    .bind(fid)
    .bind(algorithm_name)
    .fetch_optional(pool)
    .await?
    {
        let id: i32 = existing.get("id");
        sqlx::query(
            "UPDATE pv_forecast_energy SET predicted_energy_kwh = $1, calculated_at = CURRENT_TIMESTAMP WHERE id = $2",
        )
        .bind(predicted_energy_kwh)
        .bind(id)
        .execute(pool)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO pv_forecast_energy (forecast_id, algorithm_name, predicted_energy_kwh) VALUES ($1, $2, $3)",
        )
        .bind(fid)
        .bind(algorithm_name)
        .bind(predicted_energy_kwh)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn save_real_production(
    pool: &PgPool,
    date: NaiveDate,
    actual_energy_kwh: f64,
    notes: Option<&str>,
) -> AppResult<()> {
    if let Some(n) = notes {
        sqlx::query(
            "INSERT INTO pv_real_production (date, actual_energy_kwh, recorded_at, notes)
             VALUES ($1, $2, CURRENT_TIMESTAMP, $3)
             ON CONFLICT (date) DO UPDATE
             SET actual_energy_kwh = EXCLUDED.actual_energy_kwh,
                 recorded_at = CURRENT_TIMESTAMP,
                 notes = EXCLUDED.notes",
        )
        .bind(date)
        .bind(actual_energy_kwh)
        .bind(n)
        .execute(pool)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO pv_real_production (date, actual_energy_kwh, recorded_at, notes)
             VALUES ($1, $2, CURRENT_TIMESTAMP, NULL)
             ON CONFLICT (date) DO UPDATE
             SET actual_energy_kwh = EXCLUDED.actual_energy_kwh,
                 recorded_at = CURRENT_TIMESTAMP",
        )
        .bind(date)
        .bind(actual_energy_kwh)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn get_real_production(
    pool: &PgPool,
    date: NaiveDate,
) -> AppResult<Option<RealProductionRecord>> {
    let row = sqlx::query(
        "SELECT id, to_char(date, 'YYYY-MM-DD') AS date_str, actual_energy_kwh,
                to_char(recorded_at, 'YYYY-MM-DD HH24:MI:SS') AS recorded_at, notes
         FROM pv_real_production WHERE date = $1",
    )
    .bind(date)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| RealProductionRecord {
        id: r.get::<i32, _>("id") as i64,
        date: r.get("date_str"),
        actual_energy_kwh: r.get("actual_energy_kwh"),
        recorded_at: r.get("recorded_at"),
        notes: r.get("notes"),
    }))
}

pub async fn save_forecast_solar(
    pool: &PgPool,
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
        let Ok(d_naive) = NaiveDate::parse_from_str(&d_str, "%Y-%m-%d") else {
            continue;
        };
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
            "SELECT id FROM forecast_solar_forecasts WHERE date = $1 AND content_hash = $2 ORDER BY id DESC LIMIT 1",
        )
        .bind(d_naive)
        .bind(&content_hash)
        .fetch_optional(pool)
        .await?
        {
            let fs_id = existing.get::<i32, _>("id") as i64;
            if primary_id.is_none() || d_str == input.target_date {
                primary_id = Some(fs_id);
            }
            continue;
        }

        let mut tx = pool.begin().await?;
        let row = sqlx::query(
            "INSERT INTO forecast_solar_forecasts (
                date, latitude, longitude, surface_tilt, surface_azimuth,
                system_capacity_kw, watt_hours_day, raw_json, content_hash
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id",
        )
        .bind(d_naive)
        .bind(input.latitude)
        .bind(input.longitude)
        .bind(input.surface_tilt)
        .bind(input.surface_azimuth)
        .bind(input.system_capacity_kw)
        .bind(wh_day_val)
        .bind(&raw_json_str)
        .bind(&content_hash)
        .fetch_one(&mut *tx)
        .await?;

        let fs_id: i32 = row.get("id");
        for h in &hourly {
            sqlx::query(
                "INSERT INTO forecast_solar_hourly (forecast_solar_id, timestamp, watts, watt_hours_period, watt_hours)
                 VALUES ($1, $2, $3, $4, $5)",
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
            primary_id = Some(fs_id as i64);
        }
    }

    Ok(primary_id.map(|id| (id, any_created)))
}

async fn load_forecast_solar_hourly(pool: &PgPool, fs_id: i32) -> AppResult<Vec<ForecastSolarHour>> {
    let rows = sqlx::query(
        "SELECT timestamp, watts, watt_hours_period, watt_hours
         FROM forecast_solar_hourly WHERE forecast_solar_id = $1 ORDER BY timestamp ASC",
    )
    .bind(fs_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| ForecastSolarHour {
            timestamp: r.get("timestamp"),
            watts: r.get("watts"),
            watt_hours_period: r.get("watt_hours_period"),
            watt_hours: r.get("watt_hours"),
        })
        .collect())
}

pub async fn get_forecast_solar(
    pool: &PgPool,
    date: NaiveDate,
) -> AppResult<Option<ForecastSolarRecord>> {
    let row = sqlx::query(
        "SELECT id, to_char(date, 'YYYY-MM-DD') AS date_str, latitude, longitude, surface_tilt, surface_azimuth,
                system_capacity_kw, watt_hours_day, raw_json,
                to_char(fetched_at, 'YYYY-MM-DD HH24:MI:SS') AS fetched_at, content_hash
         FROM forecast_solar_forecasts WHERE date = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(date)
    .fetch_optional(pool)
    .await?;
    let Some(r) = row else {
        return Ok(None);
    };
    let id: i32 = r.get("id");
    let hourly = load_forecast_solar_hourly(pool, id).await?;
    Ok(Some(ForecastSolarRecord {
        id: id as i64,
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
    pool: &PgPool,
    date: NaiveDate,
) -> AppResult<Vec<ForecastSolarRecord>> {
    let rows = sqlx::query(
        "SELECT id, to_char(date, 'YYYY-MM-DD') AS date_str, latitude, longitude, surface_tilt, surface_azimuth,
                system_capacity_kw, watt_hours_day, raw_json,
                to_char(fetched_at, 'YYYY-MM-DD HH24:MI:SS') AS fetched_at, content_hash
         FROM forecast_solar_forecasts WHERE date = $1 ORDER BY id ASC",
    )
    .bind(date)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let id: i32 = r.get("id");
        let hourly = load_forecast_solar_hourly(pool, id).await?;
        out.push(ForecastSolarRecord {
            id: id as i64,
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
    pool: &PgPool,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
) -> AppResult<Vec<DayRecord>> {
    let wf_rows = sqlx::query(
        "SELECT wf.id, to_char(wf.date, 'YYYY-MM-DD') AS date_str, wf.latitude, wf.longitude,
                wf.sunrise, wf.sunset, to_char(wf.generated_at, 'YYYY-MM-DD HH24:MI:SS') AS generated_at,
                (SELECT COUNT(*) FROM weather_forecasts wf2 WHERE wf2.date = wf.date) AS snap_cnt
         FROM weather_forecasts wf
         WHERE wf.id IN (SELECT MAX(id) FROM weather_forecasts GROUP BY date)
           AND ($1::date IS NULL OR wf.date >= $1)
           AND ($2::date IS NULL OR wf.date <= $2)
         ORDER BY wf.date DESC",
    )
    .bind(start_date)
    .bind(end_date)
    .fetch_all(pool)
    .await?;

    let mut day_map: BTreeMap<String, DayRecord> = BTreeMap::new();
    for r in wf_rows {
        let fid: i32 = r.get("id");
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
            "SELECT algorithm_name, predicted_energy_kwh FROM pv_forecast_energy WHERE forecast_id = $1",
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
                forecast_id: Some(fid as i64),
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
        "SELECT DISTINCT to_char(date, 'YYYY-MM-DD') AS date_str FROM forecast_solar_forecasts
         WHERE ($1::date IS NULL OR date >= $1) AND ($2::date IS NULL OR date <= $2)",
    )
    .bind(start_date)
    .bind(end_date)
    .fetch_all(pool)
    .await?;
    for r in fs_rows {
        let d_str: String = r.get("date_str");
        if let Some(entry) = day_map.get_mut(&d_str) {
            entry.has_forecast_solar = true;
        }
    }

    let real_rows = sqlx::query(
        "SELECT to_char(date, 'YYYY-MM-DD') AS date_str, actual_energy_kwh,
                to_char(recorded_at, 'YYYY-MM-DD HH24:MI:SS') AS recorded_at, notes
         FROM pv_real_production
         WHERE ($1::date IS NULL OR date >= $1) AND ($2::date IS NULL OR date <= $2)",
    )
    .bind(start_date)
    .bind(end_date)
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

pub async fn cleanup_orphans(pool: &PgPool) -> AppResult<Value> {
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

pub async fn save_telemetry_snapshot(pool: &PgPool, snap: &TelemetrySnapshot) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO sigen_telemetry_snapshots (
            pv_power_kw, battery_power_kw, grid_power_kw, house_load_kw,
            battery_soc_percent, pv_daily_kwh, grid_status, ems_work_mode
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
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
    pool: &PgPool,
    hours: i64,
) -> AppResult<Vec<TelemetrySnapshot>> {
    let hrs = hours.clamp(1, 720);
    let rows = sqlx::query(
        "SELECT to_char(recorded_at, 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS recorded_at,
                pv_power_kw, battery_power_kw, grid_power_kw, house_load_kw,
                battery_soc_percent, pv_daily_kwh, grid_status, ems_work_mode
         FROM sigen_telemetry_snapshots
         WHERE recorded_at >= NOW() - ($1 || ' hours')::INTERVAL
         ORDER BY recorded_at ASC",
    )
    .bind(hrs.to_string())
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
    pool: &PgPool,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> AppResult<Vec<TelemetrySnapshot>> {
    let rows = sqlx::query(
        "SELECT to_char(recorded_at, 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS recorded_at,
                pv_power_kw, battery_power_kw, grid_power_kw, house_load_kw,
                battery_soc_percent, pv_daily_kwh, grid_status, ems_work_mode
         FROM sigen_telemetry_snapshots
         WHERE recorded_at >= $1 AND recorded_at <= $2
         ORDER BY recorded_at ASC",
    )
    .bind(start)
    .bind(end)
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
