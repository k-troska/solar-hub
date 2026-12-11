# Solar Hub

Unified Rust service combining a **Sigenergy Modbus TCP gateway**, **solar PV forecasting engine**, **dual SQLite/PostgreSQL persistence**, **background scheduler**, and **embedded web dashboard**.

---

## Mission

Solar Hub exists to:

1. **Gather** every useful signal from the PV installation — inverter telemetry (Modbus), weather forecasts, real production records, and supporting observations.
2. **Manage** the installation safely — register access with write-gating as the default posture.
3. **Forecast** what will be generated and consumed in the near future — **the 1–3 day (12–72 h) horizon is the core requirement**.

Priority filter for new work: forecasting features must earn their place at ≥12 h lead time,
or close a data gap that enables day-ahead accuracy (collecting cheap data — e.g. wind
vectors — is welcome even before it is used). Intraday tools (0–12 h, e.g. `/api/nowcast`)
are secondary conveniences, not the goal. Consumption (house load) forecasting is an
explicit part of the mission and not yet implemented.

---

## Features
- **Full Sigenergy Modbus V2.7 Support**: Embedded 279-register catalog (Plant Slave `247` + Inverter/Charger Slave `1`), serialized async TCP access with inter-frame pacing and short-TTL caching.
- **Read-Only by Default**: Inverter writes are disabled (`sigen.allow_writes: false`) and Start/Stop registers (`40000`, `40500`, `41000`, `42000`) are additionally guarded behind `allow_dangerous_writes: false`.
- **Pure-Rust Solar Physics & Forecasting**: Open-Meteo & Forecast.Solar ingestion, NOAA solar position, Haurwitz/Erbs clear-sky, Hay-Davies POA transposition, Faiman cell temperature, and PVWatts DC (`pvlib_irradiance`, `pvlib_irradiance_custom`, `forecast_solar`, `simple_cloud`).
- **Dual Database Backend**: Runtime-selectable SQLite (`sqlite:///...`) or PostgreSQL (`postgresql://...`) via `sqlx` with SHA-256 `content_hash` snapshot deduplication.
- **Embedded Web Dashboard**: Zero-build vanilla HTML/CSS/JS UI with Live Energy, Solar Forecast, and Sigen Register Explorer tabs.

---

## Quick Start

```bash
cp config.yml.example config.yml
# Edit config.yml with your location, PV system, database URL, and inverter IP
cargo run -- serve
```

### CLI Commands
```bash
solar-hub serve [--host 127.0.0.1] [--port 8000] [--no-scheduler]
solar-hub fetch [--date YYYY-MM-DD] [--days-ahead 1] [--force]
solar-hub forecast [YYYY-MM-DD] [--calculator all]
solar-hub fetch-time [--date YYYY-MM-DD] [--minutes-after-sunset 60]
solar-hub add-real-data YYYY-MM-DD 12.45 [--notes "..."]
solar-hub report [--start-date YYYY-MM-DD] [--end-date YYYY-MM-DD] [--output report.html]
solar-hub db init | cleanup
solar-hub sigen telemetry | device | alarms | ems | dump | catalog | read
```

---

## Configuration & Database
Configuration precedence: `--config` > `SOLAR_HUB_CONFIG` > `./config.yml` > `/etc/solar-hub/config.yml` > `~/.config/solar-hub/config.yml` > built-in defaults.

- **SQLite**: `database.url: sqlite:///data/sigen_energy.db`
- **PostgreSQL**: `database.url: postgresql://user:pass@host:5432/solar_hub`
- **Environment Overrides**: `SOLAR_HUB_DB_URL`, `SOLAR_HUB_SIGEN_HOST`, `SOLAR_HUB_SIGEN_PORT`, `SOLAR_HUB_SIGEN_ENABLED`, `SOLAR_HUB_SIGEN_ALLOW_WRITES`, `SOLAR_HUB_HOST`, `SOLAR_HUB_PORT`, `SOLAR_HUB_SCHEDULER_ENABLED`, `SOLAR_HUB_LOG_LEVEL`.

---

## Podman & GHCR

Local build & compose:
```bash
podman build -t localhost/solar-hub:latest .
podman compose up -d
```

GitHub Actions (`.github/workflows/container.yml`) runs `cargo test --locked` and pushes `ghcr.io/<owner>/solar-hub` (`latest`, branch, semver `vX.Y.Z`, and `sha-` tags) on pushes to `main`/`master` and `v*.*.*` tags:
```bash
podman pull ghcr.io/<owner>/solar-hub:latest
```
> **Note:** On the first push to a new repository, set the GitHub Packages container visibility to **Public** for unauthenticated pulls.

---

## Versioning & SemVer 2.0.0
This project follows [Semantic Versioning 2.0.0](https://semver.org/):
- The authoritative version lives in `Cargo.toml` and `VERSION` (verified by unit tests).
- `MAJOR` (`X.0.0`): breaking API, CLI, or database schema changes.
- `MINOR` (`0.X.0` / `X.Y.0`): backwards-compatible features, endpoints, or calculators.
- `PATCH` (`0.1.X` / `X.Y.Z`): bug fixes, internal refactors, and documentation updates.
- Tag releases as `vX.Y.Z` to trigger versioned GHCR container builds.

## Security & Privacy
- Never commit `config.yml`, `.db` files, credentials, or local network details.
- Inverter writes remain blocked (`allow_writes: false`) unless explicitly opted into.

## Testing
```bash
cargo test --locked
```
