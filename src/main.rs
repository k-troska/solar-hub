use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

use solar_hub::api::{build_router, spawn_scheduler};
use solar_hub::config::load_config;
use solar_hub::db::Database;
use solar_hub::forecast::report::{format_cli_report, generate_html_report};
use solar_hub::forecast::SolarEngine;
use solar_hub::sigen::gateway::RegisterWriteRequest;
use solar_hub::sigen::{RegisterCatalog, SigenGateway};

#[derive(Parser)]
#[command(name = "solar-hub", version, about = "Unified Sigenergy Modbus gateway & solar forecasting hub")]
struct Cli {
    #[arg(long, global = true, help = "Path to config.yml")]
    config: Option<PathBuf>,

    #[arg(long, global = true, help = "Override database URL (sqlite:///... or postgresql://...)")]
    db_url: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the unified HTTP API, Web UI, and background scheduler
    Serve {
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        no_scheduler: bool,
    },
    /// Fetch forecasts from Open-Meteo / Forecast.Solar and post-sunset Sigen production
    Fetch {
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        skip_production: bool,
        #[arg(long)]
        ignore_sunset: bool,
        #[arg(long, default_value_t = 1)]
        days_ahead: i64,
    },
    /// Run weather forecast + PV calculation for a date
    Forecast {
        date: Option<String>,
        #[arg(long, default_value = "all")]
        calculator: String,
    },
    /// Show sunrise, sunset, and optimal post-sunset fetch time
    FetchTime {
        #[arg(long)]
        date: Option<String>,
        #[arg(long, default_value_t = 60)]
        minutes_after_sunset: i64,
    },
    /// Record actual daily PV production (kWh)
    AddRealData {
        date: String,
        energy_kwh: f64,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// Print forecast vs. actual report and optionally write HTML report
    Report {
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Database management commands
    Db {
        #[command(subcommand)]
        action: DbCommands,
    },
    /// Sigenergy Modbus CLI commands
    Sigen {
        #[command(subcommand)]
        action: SigenCommands,
    },
}

#[derive(Subcommand)]
enum DbCommands {
    Init,
    Cleanup,
}

#[derive(Subcommand)]
enum SigenCommands {
    Telemetry,
    Device,
    Alarms,
    Ems,
    Dump,
    Catalog {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        q: Option<String>,
    },
    Read {
        #[arg(long)]
        identifier: Option<String>,
        #[arg(long)]
        address: Option<u16>,
        #[arg(long, default_value_t = 1)]
        qty: u16,
        #[arg(long)]
        slave: Option<u8>,
        #[arg(long, default_value = "U16")]
        r#type: String,
        #[arg(long, default_value_t = 1.0)]
        gain: f64,
    },
    Write {
        #[arg(long)]
        identifier: Option<String>,
        #[arg(long)]
        address: Option<u16>,
        #[arg(long)]
        value: String,
        #[arg(long)]
        slave: Option<u8>,
        #[arg(long)]
        r#type: Option<String>,
        #[arg(long)]
        gain: Option<f64>,
        #[arg(long)]
        dry_run: bool,
    },
}

fn parse_date_opt(raw: Option<&str>) -> anyhow::Result<Option<NaiveDate>> {
    match raw {
        Some(s) => Ok(Some(NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")?)),
        None => Ok(None),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mut cfg = load_config(cli.config.as_deref(), cli.db_url.as_deref())?;

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(cfg.logging.level.clone()));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let catalog = Arc::new(RegisterCatalog::load_embedded()?);
    let sigen = Arc::new(SigenGateway::new(cfg.sigen.clone(), Arc::clone(&catalog)));
    let db = Database::connect(&cfg.database.url).await?;
    let engine = Arc::new(SolarEngine::new(cfg.clone(), db, Arc::clone(&sigen)));

    match cli.command {
        Commands::Serve {
            host,
            port,
            no_scheduler,
        } => {
            if no_scheduler {
                cfg.scheduler.enabled = false;
            }
            let bind_host = host.unwrap_or_else(|| cfg.server.host.clone());
            let bind_port = port.unwrap_or(cfg.server.port);
            let addr = format!("{bind_host}:{bind_port}");

            let engine = Arc::new(SolarEngine::new(
                cfg,
                engine.db.clone(),
                Arc::clone(&sigen),
            ));
            spawn_scheduler(Arc::clone(&engine));

            let router = build_router(engine);
            let listener = TcpListener::bind(&addr).await?;
            info!("solar-hub listening on http://{addr}");
            axum::serve(listener, router).await?;
        }
        Commands::Fetch {
            date,
            force,
            skip_production,
            ignore_sunset,
            days_ahead,
        } => {
            let d = parse_date_opt(date.as_deref())?;
            let res = engine
                .fetch_daily_data(d, force, !skip_production, ignore_sunset, days_ahead)
                .await?;
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        Commands::Forecast { date, calculator } => {
            let d = parse_date_opt(date.as_deref())?;
            let res = engine.run_forecast(d, &calculator).await?;
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        Commands::FetchTime {
            date,
            minutes_after_sunset,
        } => {
            let d = parse_date_opt(date.as_deref())?;
            let info = engine.get_fetch_time(d, minutes_after_sunset);
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
        Commands::AddRealData {
            date,
            energy_kwh,
            notes,
            force,
        } => {
            let d = NaiveDate::parse_from_str(&date, "%Y-%m-%d")?;
            let saved = engine
                .add_real_production(d, energy_kwh, force, notes.as_deref())
                .await?;
            if saved {
                println!("Saved real production for {d}: {energy_kwh:.2} kWh");
            } else {
                println!("Real production already exists for {d} (use --force to overwrite)");
            }
        }
        Commands::Report {
            start_date,
            end_date,
            output,
        } => {
            let s = parse_date_opt(start_date.as_deref())?;
            let e = parse_date_opt(end_date.as_deref())?;
            let report = engine.recalculate_report_data(s, e).await?;
            println!("{}", format_cli_report(&report));
            if let Some(out_path) = output {
                std::fs::write(&out_path, generate_html_report(&report))?;
                println!("\nHTML report written to: {}", out_path.display());
            }
        }
        Commands::Db { action } => match action {
            DbCommands::Init => {
                engine.db.initialize().await?;
                println!("Database initialized ({})", engine.db.backend_name());
            }
            DbCommands::Cleanup => {
                let stats = engine.db.cleanup_orphans().await?;
                println!("{}", serde_json::to_string_pretty(&stats)?);
            }
        },
        Commands::Sigen { action } => match action {
            SigenCommands::Telemetry => {
                let t = sigen.get_realtime_telemetry(true).await?;
                println!("{}", serde_json::to_string_pretty(&t)?);
            }
            SigenCommands::Device => {
                let d = sigen.get_device_info().await?;
                println!("{}", serde_json::to_string_pretty(&d)?);
            }
            SigenCommands::Alarms => {
                let a = sigen.get_alarms().await?;
                println!("{}", serde_json::to_string_pretty(&a)?);
            }
            SigenCommands::Ems => {
                let e = sigen.get_ems_settings().await?;
                println!("{}", serde_json::to_string_pretty(&e)?);
            }
            SigenCommands::Dump => {
                let all = sigen.gather_all_data().await?;
                println!("{}", serde_json::to_string_pretty(&all)?);
            }
            SigenCommands::Catalog { category, q } => {
                let regs = catalog.search(category.as_deref(), None, q.as_deref());
                println!("{}", serde_json::to_string_pretty(&regs)?);
            }
            SigenCommands::Read {
                identifier,
                address,
                qty,
                slave,
                r#type,
                gain,
            } => {
                let res = if let Some(ident) = identifier {
                    sigen.read_register_by_identifier(&ident).await?
                } else if let Some(addr) = address {
                    sigen
                        .read_register_raw(
                            addr,
                            qty,
                            slave.unwrap_or(cfg.sigen.plant_slave_id),
                            &r#type,
                            gain,
                        )
                        .await?
                } else {
                    anyhow::bail!("Provide --identifier or --address");
                };
                println!("{}", serde_json::to_string_pretty(&res)?);
            }
            SigenCommands::Write {
                identifier,
                address,
                value,
                slave,
                r#type,
                gain,
                dry_run,
            } => {
                let parsed_val: Value = serde_json::from_str(&value)
                    .unwrap_or_else(|_| Value::String(value.clone()));
                let res = sigen
                    .write_register(RegisterWriteRequest {
                        address,
                        identifier,
                        value: parsed_val,
                        slave_id: slave,
                        data_type: r#type,
                        gain,
                        dry_run,
                    })
                    .await?;
                println!("{}", serde_json::to_string_pretty(&res)?);
            }
        },
    }

    Ok(())
}
