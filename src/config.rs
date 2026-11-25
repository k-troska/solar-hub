use serde::{Deserialize, Serialize};
use std::env;
use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationConfig {
    #[serde(default = "default_lat")]
    pub latitude: f64,
    #[serde(default = "default_lon")]
    pub longitude: f64,
    #[serde(default = "default_tz")]
    pub timezone: String,
}

impl Default for LocationConfig {
    fn default() -> Self {
        Self {
            latitude: default_lat(),
            longitude: default_lon(),
            timezone: default_tz(),
        }
    }
}

fn default_lat() -> f64 {
    50.0
}
fn default_lon() -> f64 {
    10.0
}
fn default_tz() -> String {
    "UTC".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PVSystemConfig {
    #[serde(default = "default_capacity")]
    pub capacity_kw: f64,
    #[serde(default = "default_tilt")]
    pub surface_tilt: f64,
    #[serde(default = "default_azimuth")]
    pub surface_azimuth: f64,
}

impl Default for PVSystemConfig {
    fn default() -> Self {
        Self {
            capacity_kw: default_capacity(),
            surface_tilt: default_tilt(),
            surface_azimuth: default_azimuth(),
        }
    }
}

fn default_capacity() -> f64 {
    5.0
}
fn default_tilt() -> f64 {
    40.0
}
fn default_azimuth() -> f64 {
    225.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "default_db_url")]
    pub url: String,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: default_db_url(),
        }
    }
}

fn default_db_url() -> String {
    "sqlite:///data/sigen_energy.db".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigenConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_sigen_host")]
    pub host: String,
    #[serde(default = "default_sigen_port")]
    pub port: u16,
    #[serde(default = "default_plant_slave")]
    pub plant_slave_id: u8,
    #[serde(default = "default_inverter_slave")]
    pub inverter_slave_id: u8,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default = "default_inter_frame_ms")]
    pub inter_frame_delay_ms: u64,
    #[serde(default = "default_cache_ttl")]
    pub cache_ttl_secs: u64,
    #[serde(default)]
    pub allow_writes: bool,
    #[serde(default)]
    pub allow_dangerous_writes: bool,
}

impl Default for SigenConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            host: default_sigen_host(),
            port: default_sigen_port(),
            plant_slave_id: default_plant_slave(),
            inverter_slave_id: default_inverter_slave(),
            timeout_ms: default_timeout_ms(),
            inter_frame_delay_ms: default_inter_frame_ms(),
            cache_ttl_secs: default_cache_ttl(),
            allow_writes: false,
            allow_dangerous_writes: false,
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_sigen_host() -> String {
    "192.0.2.10".to_string()
}
fn default_sigen_port() -> u16 {
    502
}
fn default_plant_slave() -> u8 {
    247
}
fn default_inverter_slave() -> u8 {
    1
}
fn default_timeout_ms() -> u64 {
    5000
}
fn default_inter_frame_ms() -> u64 {
    35
}
fn default_cache_ttl() -> u64 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_server_host")]
    pub host: String,
    #[serde(default = "default_server_port")]
    pub port: u16,
    #[serde(default)]
    pub frontend_dir: Option<PathBuf>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_server_host(),
            port: default_server_port(),
            frontend_dir: None,
        }
    }
}

fn default_server_host() -> String {
    "127.0.0.1".to_string()
}
fn default_server_port() -> u16 {
    8000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_forecast_interval")]
    pub forecast_interval_secs: u64,
    #[serde(default = "default_days_ahead")]
    pub days_ahead: i64,
    #[serde(default = "default_true")]
    pub capture_daily_production: bool,
    #[serde(default)]
    pub telemetry_snapshot_interval_secs: u64,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            forecast_interval_secs: default_forecast_interval(),
            days_ahead: default_days_ahead(),
            capture_daily_production: true,
            telemetry_snapshot_interval_secs: 0,
        }
    }
}

fn default_forecast_interval() -> u64 {
    3600
}
fn default_days_ahead() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
        }
    }
}

fn default_log_level() -> String {
    "info".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub location: LocationConfig,
    #[serde(default)]
    pub pv_system: PVSystemConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub sigen: SigenConfig,
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub scheduler: SchedulerConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(skip)]
    pub config_path: Option<PathBuf>,
}

pub fn resolve_config_path(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return Some(p.to_path_buf());
    }
    if let Ok(env_p) = env::var("SOLAR_HUB_CONFIG") {
        let trimmed = env_p.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    let cwd = PathBuf::from("config.yml");
    if cwd.is_file() {
        return Some(cwd);
    }
    let etc = PathBuf::from("/etc/solar-hub/config.yml");
    if etc.is_file() {
        return Some(etc);
    }
    if let Ok(home) = env::var("HOME") {
        let xdg = PathBuf::from(home).join(".config/solar-hub/config.yml");
        if xdg.is_file() {
            return Some(xdg);
        }
    }
    None
}

pub fn normalize_db_url(raw_url: &str, base_dir: &Path) -> String {
    let trimmed = raw_url.trim();
    if trimmed == "sqlite://" || trimmed == "sqlite:///:memory:" || trimmed == "sqlite::memory:" {
        return "sqlite::memory:".to_string();
    }
    if let Some(rest) = trimmed.strip_prefix("sqlite:///") {
        if rest == ":memory:" {
            return "sqlite::memory:".to_string();
        }
        let p = Path::new(rest);
        if p.is_absolute() {
            return format!("sqlite://{}", p.display());
        }
        return format!("sqlite://{}", base_dir.join(p).display());
    }
    if !trimmed.contains("://") {
        let p = Path::new(trimmed);
        if p.is_absolute() {
            return format!("sqlite://{}", p.display());
        }
        return format!("sqlite://{}", base_dir.join(p).display());
    }
    trimmed.to_string()
}

fn parse_bool_env(key: &str) -> Option<bool> {
    env::var(key).ok().and_then(|v| match v.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    })
}

pub fn load_config(explicit_path: Option<&Path>, db_url_override: Option<&str>) -> AppResult<AppConfig> {
    let resolved = resolve_config_path(explicit_path);
    let mut cfg: AppConfig = if let Some(ref p) = resolved {
        if p.is_file() {
            let content = std::fs::read_to_string(p)
                .map_err(|e| AppError::Config(format!("Failed to read {}: {e}", p.display())))?;
            serde_yml::from_str(&content)
                .map_err(|e| AppError::Config(format!("Failed to parse {}: {e}", p.display())))?
        } else if explicit_path.is_some() {
            return Err(AppError::Config(format!("Config file not found: {}", p.display())));
        } else {
            AppConfig::default()
        }
    } else {
        AppConfig::default()
    };

    let base_dir = resolved
        .as_ref()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    if let Some(override_url) = db_url_override {
        cfg.database.url = override_url.to_string();
    } else if let Ok(env_db) = env::var("SOLAR_HUB_DB_URL") {
        if !env_db.trim().is_empty() {
            cfg.database.url = env_db;
        }
    }
    cfg.database.url = normalize_db_url(&cfg.database.url, &base_dir);

    if let Ok(v) = env::var("SOLAR_HUB_SIGEN_HOST") {
        if !v.trim().is_empty() {
            cfg.sigen.host = v.trim().to_string();
        }
    }
    if let Ok(v) = env::var("SOLAR_HUB_SIGEN_PORT") {
        if let Ok(p) = v.trim().parse::<u16>() {
            cfg.sigen.port = p;
        }
    }
    if let Some(b) = parse_bool_env("SOLAR_HUB_SIGEN_ENABLED") {
        cfg.sigen.enabled = b;
    }
    if let Some(b) = parse_bool_env("SOLAR_HUB_SIGEN_ALLOW_WRITES") {
        cfg.sigen.allow_writes = b;
    }
    if let Some(b) = parse_bool_env("SOLAR_HUB_SIGEN_ALLOW_DANGEROUS_WRITES") {
        cfg.sigen.allow_dangerous_writes = b;
    }
    if let Ok(v) = env::var("SOLAR_HUB_HOST") {
        if !v.trim().is_empty() {
            cfg.server.host = v.trim().to_string();
        }
    }
    if let Ok(v) = env::var("SOLAR_HUB_PORT") {
        if let Ok(p) = v.trim().parse::<u16>() {
            cfg.server.port = p;
        }
    }
    if let Some(b) = parse_bool_env("SOLAR_HUB_SCHEDULER_ENABLED") {
        cfg.scheduler.enabled = b;
    }
    if let Ok(v) = env::var("SOLAR_HUB_LOG_LEVEL") {
        if !v.trim().is_empty() {
            cfg.logging.level = v.trim().to_string();
        }
    }

    cfg.config_path = resolved;
    Ok(cfg)
}
