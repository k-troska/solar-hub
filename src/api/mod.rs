use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::NaiveDate;
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::{error, info, warn};

use crate::db::models::TelemetrySnapshot;
use crate::error::{AppError, AppResult};
use crate::forecast::report::generate_html_report;
use crate::forecast::SolarEngine;
use crate::sigen::gateway::{EmsControlRequest, RegisterWriteRequest, SocControlRequest};

#[derive(RustEmbed)]
#[folder = "frontend/"]
struct FrontendAssets;

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<SolarEngine>,
}

#[derive(Deserialize)]
pub struct ReportQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Deserialize)]
pub struct FetchTimeQuery {
    pub date: Option<String>,
    pub minutes_after_sunset: Option<i64>,
}

#[derive(Deserialize)]
pub struct ForecastBody {
    pub date: Option<String>,
    pub calculator: Option<String>,
}

#[derive(Deserialize)]
pub struct FetchBody {
    pub date: Option<String>,
    #[serde(default)]
    pub force: bool,
    #[serde(default)]
    pub skip_production: bool,
    #[serde(default)]
    pub ignore_sunset: bool,
    pub days_ahead: Option<i64>,
}

#[derive(Deserialize)]
pub struct RealDataBody {
    pub date: String,
    pub actual_energy_kwh: f64,
    pub notes: Option<String>,
}

#[derive(Deserialize)]
pub struct FreshQuery {
    #[serde(default)]
    pub fresh: bool,
}

#[derive(Deserialize)]
pub struct CatalogQuery {
    pub category: Option<String>,
    pub perm: Option<String>,
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub struct ReadRegQuery {
    pub identifier: Option<String>,
    pub address: Option<u16>,
    pub qty: Option<u16>,
    pub slave_id: Option<u8>,
    pub data_type: Option<String>,
    pub gain: Option<f64>,
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    pub hours: Option<i64>,
}

#[derive(Deserialize)]
pub struct NowcastQuery {
    /// Target date (YYYY-MM-DD); defaults to today in the site timezone.
    pub date: Option<String>,
    /// Which stored calculator prediction anchors the estimate
    /// (default: `pvlib_irradiance_custom`).
    pub calculator: Option<String>,
    /// Include a per-hour GTI / observed breakdown (`?detail=true`).
    #[serde(default)]
    pub detail: bool,
}

fn parse_opt_date(raw: Option<&str>) -> AppResult<Option<NaiveDate>> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| AppError::Validation(format!("Invalid date '{s}', expected YYYY-MM-DD")))
}

async fn api_health(State(state): State<AppState>) -> Json<Value> {
    let db_ok = state.engine.db.ping().await.is_ok();
    let sigen = state.engine.sigen.health().await;
    Json(json!({
        "ok": db_ok,
        "service": "solar-hub",
        "version": env!("CARGO_PKG_VERSION"),
        "database_backend": state.engine.db.backend_name(),
        "database_connected": db_ok,
        "sigen": sigen,
    }))
}

async fn api_config(State(state): State<AppState>) -> Json<Value> {
    let cfg = &state.engine.config;
    Json(json!({
        "location": cfg.location,
        "pv_system": cfg.pv_system,
        "database_backend": state.engine.db.backend_name(),
        "sigen": {
            "enabled": cfg.sigen.enabled,
            "host": cfg.sigen.host,
            "port": cfg.sigen.port,
            "plant_slave_id": cfg.sigen.plant_slave_id,
            "inverter_slave_id": cfg.sigen.inverter_slave_id,
            "allow_writes": cfg.sigen.allow_writes,
            "allow_dangerous_writes": cfg.sigen.allow_dangerous_writes,
        },
        "scheduler": cfg.scheduler,
    }))
}

async fn api_report(
    State(state): State<AppState>,
    Query(q): Query<ReportQuery>,
) -> AppResult<Json<Value>> {
    let start = parse_opt_date(q.start_date.as_deref())?;
    let end = parse_opt_date(q.end_date.as_deref())?;
    let report = state.engine.recalculate_report_data(start, end).await?;
    Ok(Json(serde_json::to_value(report).map_err(|e| AppError::Internal(e.to_string()))?))
}

async fn api_day_details(
    State(state): State<AppState>,
    Path(date_str): Path<String>,
) -> AppResult<Json<Value>> {
    let day = parse_opt_date(Some(&date_str))?
        .ok_or_else(|| AppError::Validation("Date is required".to_string()))?;
    let data = state.engine.get_day_details(day).await?;
    Ok(Json(data))
}

async fn api_fetch_time(
    State(state): State<AppState>,
    Query(q): Query<FetchTimeQuery>,
) -> AppResult<Json<Value>> {
    let day = parse_opt_date(q.date.as_deref())?;
    let info = state
        .engine
        .get_fetch_time(day, q.minutes_after_sunset.unwrap_or(60));
    Ok(Json(serde_json::to_value(info).map_err(|e| AppError::Internal(e.to_string()))?))
}

async fn api_forecast(
    State(state): State<AppState>,
    Json(body): Json<ForecastBody>,
) -> AppResult<Json<Value>> {
    let day = parse_opt_date(body.date.as_deref())?;
    let calc = body.calculator.as_deref().unwrap_or("all");
    let res = state.engine.run_forecast(day, calc).await?;
    Ok(Json(res))
}

async fn api_fetch(
    State(state): State<AppState>,
    Json(body): Json<FetchBody>,
) -> AppResult<Json<Value>> {
    let day = parse_opt_date(body.date.as_deref())?;
    let res = state
        .engine
        .fetch_daily_data(
            day,
            body.force,
            !body.skip_production,
            body.ignore_sunset,
            body.days_ahead.unwrap_or(state.engine.config.scheduler.days_ahead),
        )
        .await?;
    Ok(Json(res))
}

async fn api_real_data(
    State(state): State<AppState>,
    Json(body): Json<RealDataBody>,
) -> AppResult<Json<Value>> {
    let day = parse_opt_date(Some(&body.date))?
        .ok_or_else(|| AppError::Validation("Date is required".to_string()))?;
    let notes = body.notes.as_deref().map(str::trim).filter(|s| !s.is_empty());
    state
        .engine
        .add_real_production(day, body.actual_energy_kwh, true, notes)
        .await?;
    Ok(Json(json!({
        "status": "ok",
        "date": day.format("%Y-%m-%d").to_string(),
        "actual_energy_kwh": (body.actual_energy_kwh * 100.0).round() / 100.0,
        "notes": notes,
    })))
}

async fn export_report_html(
    State(state): State<AppState>,
    Query(q): Query<ReportQuery>,
) -> AppResult<Response> {
    let start = parse_opt_date(q.start_date.as_deref())?;
    let end = parse_opt_date(q.end_date.as_deref())?;
    let report = state.engine.recalculate_report_data(start, end).await?;
    let html = generate_html_report(&report);
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"solar_report.html\"",
            ),
        ],
        html,
    )
        .into_response())
}

// --- Sigen Endpoints ---

async fn sigen_health(State(state): State<AppState>) -> Json<Value> {
    let h = state.engine.sigen.health().await;
    Json(serde_json::to_value(h).unwrap_or_else(|_| json!({"status": "error"})))
}

async fn sigen_device(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let d = state.engine.sigen.get_device_info().await?;
    Ok(Json(serde_json::to_value(d).map_err(|e| AppError::Internal(e.to_string()))?))
}

async fn sigen_telemetry(
    State(state): State<AppState>,
    Query(q): Query<FreshQuery>,
) -> AppResult<Json<Value>> {
    let t = state.engine.sigen.get_realtime_telemetry(q.fresh).await?;
    Ok(Json(serde_json::to_value(t).map_err(|e| AppError::Internal(e.to_string()))?))
}

async fn sigen_alarms(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let a = state.engine.sigen.get_alarms().await?;
    Ok(Json(serde_json::to_value(a).map_err(|e| AppError::Internal(e.to_string()))?))
}

async fn sigen_ems(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let e = state.engine.sigen.get_ems_settings().await?;
    Ok(Json(serde_json::to_value(e).map_err(|err| AppError::Internal(err.to_string()))?))
}

async fn sigen_all(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let all = state.engine.sigen.gather_all_data().await?;
    Ok(Json(all))
}

async fn sigen_catalog(
    State(state): State<AppState>,
    Query(q): Query<CatalogQuery>,
) -> Json<Value> {
    let items = state
        .engine
        .sigen
        .catalog
        .search(q.category.as_deref(), q.perm.as_deref(), q.q.as_deref());
    let categories: Vec<&String> = state.engine.sigen.catalog.by_category.keys().collect();
    Json(json!({
        "total": items.len(),
        "categories": categories,
        "registers": items,
    }))
}

async fn sigen_read_category(
    State(state): State<AppState>,
    Path(category): Path<String>,
) -> AppResult<Json<Value>> {
    let data = state.engine.sigen.read_category(&category).await?;
    Ok(Json(json!({ "category": category, "registers": data })))
}

async fn sigen_read_register(
    State(state): State<AppState>,
    Query(q): Query<ReadRegQuery>,
) -> AppResult<Json<Value>> {
    if let Some(ref ident) = q.identifier {
        let data = state.engine.sigen.read_register_by_identifier(ident).await?;
        return Ok(Json(data));
    }
    let addr = q
        .address
        .ok_or_else(|| AppError::Validation("Provide 'identifier' or 'address'".to_string()))?;
    let data = state
        .engine
        .sigen
        .read_register_raw(
            addr,
            q.qty.unwrap_or(1),
            q.slave_id.unwrap_or(state.engine.config.sigen.plant_slave_id),
            q.data_type.as_deref().unwrap_or("U16"),
            q.gain.unwrap_or(1.0),
        )
        .await?;
    Ok(Json(data))
}

async fn sigen_history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> AppResult<Json<Value>> {
    let rows = state.engine.db.get_telemetry_history(q.hours.unwrap_or(24)).await?;
    Ok(Json(json!({ "count": rows.len(), "snapshots": rows })))
}

async fn sigen_write_register(
    State(state): State<AppState>,
    Json(req): Json<RegisterWriteRequest>,
) -> AppResult<Json<Value>> {
    let res = state.engine.sigen.write_register(req).await?;
    Ok(Json(res))
}

async fn sigen_control_soc(
    State(state): State<AppState>,
    Json(req): Json<SocControlRequest>,
) -> AppResult<Json<Value>> {
    let res = state.engine.sigen.set_ess_soc_limits(req).await?;
    Ok(Json(res))
}

async fn sigen_control_ems(
    State(state): State<AppState>,
    Json(req): Json<EmsControlRequest>,
) -> AppResult<Json<Value>> {
    let res = state.engine.sigen.set_ems_control(req).await?;
    Ok(Json(res))
}

async fn serve_static(State(state): State<AppState>, path: Option<Path<String>>) -> Response {
    let rel = path
        .map(|Path(p)| p.trim_start_matches('/').to_string())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "index.html".to_string());

    if let Some(ref dir) = state.engine.config.server.frontend_dir {
        let candidate = dir.join(&rel);
        if candidate.is_file() {
            if let Ok(bytes) = std::fs::read(&candidate) {
                let mime = mime_for(&rel);
                return (StatusCode::OK, [(header::CONTENT_TYPE, mime)], bytes).into_response();
            }
        }
    }

    match FrontendAssets::get(&rel) {
        Some(file) => {
            let mime = mime_for(&rel);
            (StatusCode::OK, [(header::CONTENT_TYPE, mime)], file.data.into_owned()).into_response()
        }
        None => match FrontendAssets::get("index.html") {
            Some(idx) => Html(String::from_utf8_lossy(&idx.data).to_string()).into_response(),
            None => (StatusCode::NOT_FOUND, "Frontend not found").into_response(),
        },
    }
}

fn mime_for(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "application/octet-stream"
    }
}

/// GET /api/nowcast — intraday PV estimate: telemetry observed so far plus
/// the daily forecast scaled by the remaining GTI shape. All logic lives in
/// the self-contained `crate::nowcast` module (see its removal checklist);
/// this handler is pure wiring.
async fn api_nowcast(
    State(state): State<AppState>,
    Query(q): Query<NowcastQuery>,
) -> AppResult<Json<Value>> {
    let today = state.engine.today_local();
    let day = parse_opt_date(q.date.as_deref())?.unwrap_or(today);
    let algorithm = q
        .calculator
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(crate::nowcast::DEFAULT_CALCULATOR);
    let resp = crate::nowcast::build_nowcast(
        &state.engine.db,
        &state.engine.config.location.timezone,
        today,
        day,
        algorithm,
        q.detail,
    )
    .await?;
    Ok(Json(
        serde_json::to_value(resp).map_err(|e| AppError::Internal(e.to_string()))?,
    ))
}

pub fn build_router(engine: Arc<SolarEngine>) -> Router {
    let state = AppState { engine };
    Router::new()
        .route("/api/health", get(api_health))
        .route("/api/config", get(api_config))
        .route("/api/report", get(api_report))
        .route("/api/days/{date}", get(api_day_details))
        .route("/api/nowcast", get(api_nowcast))
        .route("/api/fetch-time", get(api_fetch_time))
        .route("/api/forecast", post(api_forecast))
        .route("/api/fetch", post(api_fetch))
        .route("/api/real_data", post(api_real_data))
        .route("/export/report.html", get(export_report_html))
        .route("/api/sigen/health", get(sigen_health))
        .route("/api/sigen/device", get(sigen_device))
        .route("/api/sigen/telemetry", get(sigen_telemetry))
        .route("/api/sigen/alarms", get(sigen_alarms))
        .route("/api/sigen/ems", get(sigen_ems))
        .route("/api/sigen/all", get(sigen_all))
        .route("/api/sigen/registers/catalog", get(sigen_catalog))
        .route("/api/sigen/registers/category/{category}", get(sigen_read_category))
        .route("/api/sigen/registers/read", get(sigen_read_register))
        .route("/api/sigen/history", get(sigen_history))
        .route("/api/sigen/registers/write", post(sigen_write_register))
        .route("/api/sigen/control/soc", post(sigen_control_soc))
        .route("/api/sigen/control/ems", post(sigen_control_ems))
        .route("/", get(|st| serve_static(st, None)))
        .route("/{*path}", get(|st, p| serve_static(st, Some(p))))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub fn spawn_scheduler(engine: Arc<SolarEngine>) {
    let cfg = engine.config.scheduler.clone();
    if !cfg.enabled {
        info!("Background scheduler is disabled");
        return;
    }

    let forecast_secs = cfg.forecast_interval_secs.max(60);
    let eng_forecast = Arc::clone(&engine);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(forecast_secs));
        loop {
            interval.tick().await;
            info!("Scheduler: running fetch_daily_data");
            match eng_forecast
                .fetch_daily_data(
                    None,
                    false,
                    eng_forecast.config.scheduler.capture_daily_production,
                    false,
                    eng_forecast.config.scheduler.days_ahead,
                )
                .await
            {
                Ok(res) => info!("Scheduler fetch_daily_data complete: {res}"),
                Err(e) => warn!("Scheduler fetch_daily_data error: {e}"),
            }
        }
    });

    if cfg.telemetry_snapshot_interval_secs > 0 && engine.config.sigen.enabled {
        let snap_secs = cfg.telemetry_snapshot_interval_secs.max(15);
        let eng_snap = Arc::clone(&engine);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(snap_secs));
            loop {
                interval.tick().await;
                match eng_snap.sigen.get_realtime_telemetry(true).await {
                    Ok(t) => {
                        let snap = TelemetrySnapshot {
                            recorded_at: chrono::Utc::now().to_rfc3339(),
                            pv_power_kw: t.powers.photovoltaic_power_kw,
                            battery_power_kw: t.powers.battery_power_kw,
                            grid_power_kw: t.powers.grid_power_kw,
                            house_load_kw: t.powers.house_load_kw,
                            battery_soc_percent: t.battery.soc_percent,
                            pv_daily_kwh: t.energy_daily.pv_daily_generation_kwh,
                            grid_status: Some(t.grid_status),
                            ems_work_mode: Some(t.ems_work_mode),
                        };
                        if let Err(e) = eng_snap.db.save_telemetry_snapshot(&snap).await {
                            error!("Failed to save telemetry snapshot: {e}");
                        }
                    }
                    Err(e) => warn!("Scheduler telemetry snapshot skipped: {e}"),
                }
            }
        });
    }
}
