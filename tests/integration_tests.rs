use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tower::ServiceExt;

use solar_hub::api::build_router;
use solar_hub::config::AppConfig;
use solar_hub::db::models::{ForecastSolarInput, TelemetrySnapshot, WeatherHourInput};
use solar_hub::db::Database;
use solar_hub::forecast::SolarEngine;
use solar_hub::sigen::gateway::{RegisterWriteRequest, SocControlRequest};
use solar_hub::sigen::{RegisterCatalog, SigenGateway};

async fn spawn_mock_modbus() -> (u16, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut header = [0u8; 7];
                while sock.read_exact(&mut header).await.is_ok() {
                    let tx_id = u16::from_be_bytes([header[0], header[1]]);
                    let len = u16::from_be_bytes([header[4], header[5]]) as usize;
                    let unit_id = header[6];
                    let mut pdu = vec![0u8; len - 1];
                    if sock.read_exact(&mut pdu).await.is_err() {
                        break;
                    }
                    let fc = pdu[0];
                    let resp_pdu = if fc == 0x03 {
                        let addr = u16::from_be_bytes([pdu[1], pdu[2]]);
                        let qty = u16::from_be_bytes([pdu[3], pdu[4]]);
                        let mut out = vec![0x03, (qty * 2) as u8];
                        for i in 0..qty {
                            let val: u16 = match (unit_id, addr + i) {
                                (247, 30014) => 555, // 55.5% SOC
                                (247, 30009) => 0,   // ON_GRID
                                (247, 30003) => 0,   // MAX_SELF_CONSUMPTION
                                (247, 30051) => 1,   // RUNNING
                                (247, 30035) => 0,
                                (247, 30036) => 3250, // 3.25 kW
                                (1, 31509) => 0,
                                (1, 31510) => 450,    // 4.50 kWh daily
                                (1, 30500) => 0x5369, // "Si"
                                (1, 30501) => 0x6765, // "ge"
                                (1, 30502) => 0x6e00, // "n\0"
                                _ => 0,
                            };
                            out.extend_from_slice(&val.to_be_bytes());
                        }
                        out
                    } else if fc == 0x06 {
                        pdu.clone()
                    } else if fc == 0x10 {
                        pdu[..5].to_vec()
                    } else {
                        vec![fc | 0x80, 0x01]
                    };

                    let mut frame = Vec::with_capacity(7 + resp_pdu.len());
                    frame.extend_from_slice(&tx_id.to_be_bytes());
                    frame.extend_from_slice(&0u16.to_be_bytes());
                    frame.extend_from_slice(&((1 + resp_pdu.len()) as u16).to_be_bytes());
                    frame.push(unit_id);
                    frame.extend_from_slice(&resp_pdu);
                    if sock.write_all(&frame).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    (port, handle)
}

#[tokio::test]
async fn test_mock_modbus_reads_and_write_guard() {
    let (port, _srv) = spawn_mock_modbus().await;
    let mut cfg = AppConfig::default();
    cfg.sigen.host = "127.0.0.1".to_string();
    cfg.sigen.port = port;
    cfg.sigen.inter_frame_delay_ms = 0;
    cfg.sigen.allow_writes = false;

    let catalog = Arc::new(RegisterCatalog::load_embedded().unwrap());
    let gw = SigenGateway::new(cfg.sigen.clone(), catalog);

    let tel = gw.get_realtime_telemetry(true).await.unwrap();
    assert_eq!(tel.battery.soc_percent, Some(55.5));
    assert_eq!(tel.powers.photovoltaic_power_kw, Some(3.25));
    assert_eq!(tel.energy_daily.pv_daily_generation_kwh, Some(4.5));
    assert_eq!(tel.plant_state, "RUNNING");

    let dev = gw.get_device_info().await.unwrap();
    assert_eq!(dev.model.as_deref(), Some("Sigen"));

    // Writes must be rejected by default
    let err = gw
        .write_register(RegisterWriteRequest {
            address: Some(40046),
            identifier: None,
            value: json!(20.0),
            slave_id: Some(247),
            data_type: Some("U16".to_string()),
            gain: Some(10.0),
            dry_run: false,
        })
        .await
        .unwrap_err();
    assert!(err.to_string().contains("WritesDisabled") || err.to_string().contains("disabled"));

    // When allow_writes is enabled, dry_run works & dangerous register 40000 is blocked
    let mut cfg_w = cfg.sigen.clone();
    cfg_w.allow_writes = true;
    let gw_w = SigenGateway::new(cfg_w, Arc::new(RegisterCatalog::load_embedded().unwrap()));
    let dry = gw_w
        .set_ess_soc_limits(SocControlRequest {
            backup_soc_percent: Some(25.0),
            charge_cutoff_soc_percent: None,
            discharge_cutoff_soc_percent: None,
            dry_run: true,
        })
        .await
        .unwrap();
    assert_eq!(dry["status"], "dry_run");

    let blocked = gw_w
        .write_register(RegisterWriteRequest {
            address: Some(40000),
            identifier: None,
            value: json!(1),
            slave_id: Some(247),
            data_type: Some("U16".to_string()),
            gain: Some(1.0),
            dry_run: false,
        })
        .await
        .unwrap_err();
    assert!(blocked.to_string().contains("Dangerous"));
}

#[tokio::test]
async fn test_sqlite_dedup_and_api_routes() {
    let (port, _srv) = spawn_mock_modbus().await;
    let mut cfg = AppConfig::default();
    cfg.sigen.host = "127.0.0.1".to_string();
    cfg.sigen.port = port;
    cfg.sigen.inter_frame_delay_ms = 0;
    cfg.sigen.allow_writes = false;

    let db = Database::connect("sqlite::memory:").await.unwrap();
    let date = chrono::NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
    let hours = vec![WeatherHourInput {
        time: "2026-11-25T12:00".to_string(),
        temperature_2m: Some(5.0),
        precipitation_probability: Some(10.0),
        cloud_cover: Some(20),
        cloud_cover_low: Some(10),
        cloud_cover_mid: Some(10),
        cloud_cover_high: Some(10),
        wind_speed_10m: Some(2.0),
        wind_direction_10m: Some(270.0),
        wind_speed_80m: Some(8.0),
        wind_direction_80m: Some(275.0),
        wind_speed_120m: Some(9.5),
        wind_direction_120m: Some(278.0),
        shortwave_radiation: Some(300.0),
        direct_normal_irradiance: Some(400.0),
        diffuse_radiation: Some(100.0),
        global_tilted_irradiance: Some(350.0),
        snowfall: Some(1.2),
        snow_depth: Some(0.04),
    }];

    let (id1, created1) = db
        .save_weather_forecast(date, 50.0, 10.0, None, None, &hours)
        .await
        .unwrap();
    let (id2, created2) = db
        .save_weather_forecast(date, 50.0, 10.0, None, None, &hours)
        .await
        .unwrap();
    assert!(created1);
    assert!(!created2);
    assert_eq!(id1, id2);

    // Wind-vector columns must round-trip through save/load.
    let rec = db
        .get_weather_forecast(date)
        .await
        .unwrap()
        .expect("forecast stored");
    let h0 = rec.hourly.first().expect("hourly row");
    assert_eq!(h0.wind_direction_10m, Some(270.0));
    assert_eq!(h0.wind_speed_80m, Some(8.0));
    assert_eq!(h0.wind_direction_80m, Some(275.0));
    assert_eq!(h0.wind_speed_120m, Some(9.5));
    assert_eq!(h0.wind_direction_120m, Some(278.0));
    assert_eq!(h0.snowfall, Some(1.2));
    assert_eq!(h0.snow_depth, Some(0.04));

    db.save_real_production(date, 4.5, Some("test")).await.unwrap();
    let _ = db
        .save_forecast_solar(&ForecastSolarInput {
            target_date: "2026-11-25".to_string(),
            latitude: 50.0,
            longitude: 10.0,
            surface_tilt: 35.0,
            surface_azimuth: 180.0,
            system_capacity_kw: 5.0,
            result_payload: json!({
                "watt_hours_day": { "2026-11-25": 3880.0 },
                "watt_hours_period": { "2026-11-25 12:00:00": 1200.0 }
            }),
        })
        .await
        .unwrap();

    let catalog = Arc::new(RegisterCatalog::load_embedded().unwrap());
    let gw = Arc::new(SigenGateway::new(cfg.sigen.clone(), catalog));
    let engine = Arc::new(SolarEngine::new(cfg, db, gw));
    let app = build_router(engine);

    let res = app
        .clone()
        .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res_write = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sigen/registers/write")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"address":40046,"value":20}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_write.status(), StatusCode::FORBIDDEN);

    let res_rep = app
        .oneshot(Request::builder().uri("/api/report").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res_rep.status(), StatusCode::OK);
    let body = res_rep.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["summary"]["total_days"], 1);
    assert_eq!(v["summary"]["days_with_actual"], 1);
}

#[tokio::test]
async fn test_nowcast_endpoint_smoke() {
    let (port, _srv) = spawn_mock_modbus().await;
    let mut cfg = AppConfig::default();
    cfg.sigen.host = "127.0.0.1".to_string();
    cfg.sigen.port = port;
    cfg.sigen.inter_frame_delay_ms = 0;
    cfg.sigen.allow_writes = false;
    cfg.location.timezone = "UTC".to_string();

    let db = Database::connect("sqlite::memory:").await.unwrap();
    let today = chrono::Utc::now().date_naive();

    // 24 h of synthetic weather with daytime GTI.
    let hours: Vec<WeatherHourInput> = (0..24)
        .map(|h| WeatherHourInput {
            time: format!("{}T{:02}:00", today.format("%Y-%m-%d"), h),
            temperature_2m: Some(5.0),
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
            global_tilted_irradiance: Some(if (8..16).contains(&h) { 400.0 } else { 0.0 }),
            snowfall: None,
            snow_depth: None,
        })
        .collect();
    let (wx_id, _created) = db
        .save_weather_forecast(today, 50.0, 10.0, None, None, &hours)
        .await
        .unwrap();
    db.save_pv_prediction(wx_id, "pvlib_irradiance_custom", 3.0)
        .await
        .unwrap();
    // Note: predictions are NOT read from pv_forecast_energy — the service
    // recalculates them live from the stored weather (same as /api/report).
    // The row above is intentionally unused; kept to prove no dependence.

    // Three telemetry samples over the last two minutes at 2 kW.
    let now = chrono::Utc::now();
    for mins in [2, 1, 0] {
        let t = now - chrono::Duration::minutes(mins);
        db.save_telemetry_snapshot(&TelemetrySnapshot {
            recorded_at: t.to_rfc3339(),
            pv_power_kw: Some(2.0),
            battery_power_kw: None,
            grid_power_kw: None,
            house_load_kw: None,
            battery_soc_percent: None,
            pv_daily_kwh: None,
            grid_status: None,
            ems_work_mode: None,
        })
        .await
        .unwrap();
    }

    let catalog = Arc::new(RegisterCatalog::load_embedded().unwrap());
    let gw = Arc::new(SigenGateway::new(cfg.sigen.clone(), catalog));
    let engine = Arc::new(SolarEngine::new(cfg, db, gw));
    let app = build_router(engine);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/nowcast?detail=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["date"], today.format("%Y-%m-%d").to_string());
    assert_eq!(v["algorithm"], "pvlib_irradiance_custom");
    assert!(v["observed_kwh"].as_f64().unwrap() > 0.0);
    assert!(v["nowcast_kwh"].as_f64().is_some());
    assert!(v["daily_forecast_kwh"]["pvlib_irradiance_custom"]
        .as_f64()
        .unwrap() > 0.0);
    let hourly = v["hourly"].as_array().unwrap();
    assert_eq!(hourly.len(), 24);

    // Invalid date -> 400 (validation), not a panic.
    let res_bad = app
        .oneshot(
            Request::builder()
                .uri("/api/nowcast?date=not-a-date")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_bad.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_compatibility_with_existing_solar_forecast_db() {
    let Ok(raw_path) = std::env::var("SOLAR_HUB_LEGACY_DB_PATH") else {
        return;
    };
    let src_db = Path::new(&raw_path);
    if !src_db.exists() {
        return;
    }
    let tmp = TempDir::new().unwrap();
    let dst_db = tmp.path().join("sigen_energy.db");
    std::fs::copy(src_db, &dst_db).unwrap();

    let mut cfg = AppConfig::default();
    if let Ok(tz) = std::env::var("SOLAR_HUB_LEGACY_TZ") {
        cfg.location.timezone = tz;
    }
    if let Ok(cap) = std::env::var("SOLAR_HUB_LEGACY_CAPACITY_KW") {
        cfg.pv_system.capacity_kw = cap.parse().unwrap();
    }
    if let Ok(tilt) = std::env::var("SOLAR_HUB_LEGACY_TILT") {
        cfg.pv_system.surface_tilt = tilt.parse().unwrap();
    }
    if let Ok(az) = std::env::var("SOLAR_HUB_LEGACY_AZIMUTH") {
        cfg.pv_system.surface_azimuth = az.parse().unwrap();
    }
    let url = format!("sqlite://{}", dst_db.display());
    let db = Database::connect(&url).await.unwrap();
    let catalog = Arc::new(RegisterCatalog::load_embedded().unwrap());
    let gw = Arc::new(SigenGateway::new(cfg.sigen.clone(), catalog));
    let engine = SolarEngine::new(cfg, db, gw);

    let report = engine.recalculate_report_data(None, None).await.unwrap();
    assert_eq!(report.summary.total_days, 24);
    assert_eq!(report.summary.days_with_actual, 19);

    let d25 = report.days.iter().find(|d| d.date == "2026-11-25").unwrap();
    let sc = d25.predictions.get("simple_cloud").copied().unwrap();
    let fs = d25.predictions.get("forecast_solar").copied().unwrap();
    let pvlib = d25.predictions.get("pvlib_irradiance").copied().unwrap();
    assert!(sc > 0.0, "simple_cloud was {sc}");
    assert!(fs > 0.0, "forecast_solar was {fs}");
    assert!(pvlib > 0.0, "pvlib_irradiance was {pvlib}");
}
