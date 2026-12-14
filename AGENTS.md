# AGENTS.md

This document is the project-level operating guide for `solar-hub` contributors and AI agents.

## Mission & Architecture
`solar-hub` exists to (1) **gather** all data from the PV installation (Modbus telemetry, weather forecasts, real production), (2) **manage** the installation safely (write-gated register access), and (3) **forecast generation and consumption for the near future — the 1–3 day (12–72 h) horizon is the core requirement**. New forecasting features must demonstrate value at ≥12 h lead time (day-ahead), or be pure data-collection closing a gap toward that goal; intraday (0–12 h) improvements such as `/api/nowcast` are secondary conveniences. Consumption/load forecasting is in-mission but not yet implemented.

Architecturally, `solar-hub` is a unified Rust service combining:
1. **Sigenergy Modbus TCP Gateway** (`src/sigen/`): Single serialized connection to the inverter (`tokio::sync::Mutex`, inter-frame pacing, short-TTL cache) exposing all 279 registers in `assets/sigen_register_map.json`.
2. **Solar PV Forecasting Engine** (`src/forecast/`): Pure-Rust NOAA solar position, Haurwitz/Erbs clear-sky, Hay-Davies POA transposition, Faiman cell temperature, and PVWatts DC power, paired with Open-Meteo and Forecast.Solar APIs.
3. **Dual Database Layer** (`src/db/`): Runtime-selectable SQLite or PostgreSQL via `sqlx` with SHA-256 `content_hash` snapshot deduplication.
4. **HTTP API, Scheduler & Embedded Web UI** (`src/api/`, `frontend/`): `axum` REST server, background fetch/production scheduler, and zero-build vanilla HTML/CSS/JS dashboard.
5. **Intraday Nowcast** (`src/nowcast/`): Self-contained, removable module — `GET /api/nowcast` estimates the day's PV total as *telemetry observed so far + daily forecast × remaining GTI shape* (zero fitted parameters; validated against the 2026-11/12 dataset, MAE 1.11 kWh @13:00 vs 2.81 for the raw pvlib forecast). Pure math functions, no schema changes; see the removal checklist in `src/nowcast/mod.rs`. Surfaced in the dashboard as the "Today's PV estimate" card on the Live Energy tab (`frontend/`, 60 s refresh).
6. **Frontend mock server** (`tools/frontend_mock_server.py`): Dev-only tool — serves `frontend/` with mocked `/api/*` responses (`--mode happy|final|null|dark`) so dashboard changes can be visually tested without a live inverter/DB.

## Primary Files
- `Cargo.toml` & `VERSION`: Package metadata and authoritative SemVer version.
- `src/config.rs`: YAML + environment variable configuration (`SOLAR_HUB_*`).
- `src/sigen/`: `constants.rs`, `decoder.rs`, `registry.rs`, `modbus.rs`, `gateway.rs`.
- `src/db/`: `mod.rs`, `models.rs`, `sqlite.rs`, `postgres.rs`.
- `src/forecast/`: `astronomy.rs`, `physics.rs`, `calculators.rs`, `services.rs`, `engine.rs`, `report.rs`.
- `src/api/mod.rs` & `frontend/`: HTTP endpoints, embedded assets, and background scheduler.
- `src/nowcast/`: `mod.rs` (docs + removal checklist), `model.rs` (response shapes), `service.rs` (pure nowcast math + assembly).
- `Containerfile`, `compose.yaml`, `deploy/podman/`, `.github/workflows/container.yml`.
- `docs/pocs/README.md`: archive of every forecast proof-of-concept (method,
  measured results, verdict) — check it before prototyping any forecast idea.
- `tools/analysis/`: Python scripts reproducing those POCs (inputs via
  `POC_DATA` dir, coordinates via `SITE_LAT`/`SITE_LON` env — never hardcoded).

## Data Collection Window & Backfill Policy
- The scheduler fetches weather for **today through `today + scheduler.days_ahead`**
  (default 1) every `forecast_interval_secs`. Today's earlier hours are refetched
  on purpose (nowcast and intra-day re-forecast need them); there is **no
  automatic fetch of past days**. Forecast.Solar is intentionally prefetched up
  to 8 days ahead as outage insurance (the API cannot serve past dates).
- Actual PV production is auto-captured once per day after sunset for the
  current day only; history exists solely because the hub was running.
- **Backfill rule:** manual backfills (`POST /api/fetch` with an explicit
  `date`, or the MCP `fetch_daily_data`/`update_forecast` tools) must stay
  within the window where real production data exists (telemetry capture start
  onward). Weather snapshots without matching actual-production labels are
  forecast research dead-weight — do not fetch past data beyond that window.
- Snow research data (v0.6.0): `hourly_weather.snowfall`/`snow_depth` (cm / m,
  Open-Meteo) are recorded for the standard window only, on purpose — snow-loss
  models need forecast snow paired with same-day production, which only exists
  inside the window above.

## Version Control & Semantic Versioning 2.0.0
All changes must adhere to [Semantic Versioning 2.0.0](https://semver.org/) (`MAJOR.MINOR.PATCH`).
The version is maintained in **both** `Cargo.toml` (`version = "..."`) and `VERSION`, and enforced by `version_tests::cargo_and_version_file_match_semver` in `src/lib.rs`.

### Version Bump Rules
1. **MAJOR (`X.0.0`)**:
   - Breaking changes to HTTP API endpoints, JSON response schemas, or CLI subcommands/flags.
   - Breaking database schema changes that require manual migration.
2. **MINOR (`0.X.0` / `X.Y.0`)**:
   - Backwards-compatible new features (new API endpoints, calculators, forecast providers, or CLI options).
   - New Sigen register mappings or guarded control actions.
3. **PATCH (`0.1.X` / `X.Y.Z`)**:
   - Backwards-compatible bug fixes, performance improvements, test additions, or documentation updates.

### Version Update Procedure
1. Update `version = "X.Y.Z"` in `Cargo.toml`.
2. Update `VERSION` to `X.Y.Z`.
3. Run `cargo test --offline version_tests` (or `cargo test --locked`).
4. Tag releases as `vX.Y.Z` so `.github/workflows/container.yml` publishes matching GHCR image tags.

## Sigen Write-Safety Invariants
- `sigen.allow_writes` **must default to `false`**. When `false`, all Modbus write/control paths must return `AppError::WritesDisabled` (`403 Forbidden`) without sending `0x06`/`0x10` frames.
- `sigen.allow_dangerous_writes` **must default to `false`**. Start/Stop registers (`40000`, `40500`, `41000`, `42000`) must remain blocked unless both `allow_writes` and `allow_dangerous_writes` are explicitly enabled.
- Never allow `RO` registers to be written.

## Public Repository Privacy Rules
- Never commit personal RFC 1918 LAN IPs, personal domains, real home coordinates, usernames, emails, secrets, `config.yml`, `.db` files, or copyrighted vendor PDFs.
- Use RFC 5737 documentation IPs (`192.0.2.x`) and `UTC` / generic coordinates in examples and defaults.

## Validation Commands & Checklist
- Run full test suite: `cargo test --locked`
- Build container: `podman build -t localhost/solar-hub:latest .`
- Confirm `Cargo.toml` and `VERSION` match and `version_tests` pass.
- Confirm no private data or `config.yml` is staged before committing.
