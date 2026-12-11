# Plan: Day-Ahead Ensemble Forecasting

Status: Phase 0 RUN 2026-12-11 — **FAILED THE GATE on current data** (see
Phase 0 Results below). Recommendation: do not ship an ensemble calculator
now; optionally run the cheap run-tagged prospective collector to test the
3–7 day hypothesis later; pursue load forecasting instead.

## Phase 0 Results (executed 2026-12-11, winter n=38, ported champion physics)

API facts corrected vs this plan's assumptions: per-member ensemble history is
kept only ~3 days on the free API; long history exists only for pre-computed
means via `models=<model>_ensemble_mean` on the ensemble endpoint (ECMWF mean:
full cloud layers + `shortwave_radiation_spread` since Mar 2026; ICON/GFS means
lack cloud layers).

Ran `pvlib_irradiance_custom` (Python port validated to 0.017 kWh/day vs the
Rust output) on ECMWF ensemble-mean cloud layers vs the deployed champion on
the same 38 labeled days:
- champion (Open-Meteo blend hindcast): **2.23 kWh MAE**
- ECMWF ensemble-mean: **3.07 kWh MAE** (LOO-recalibrated 3.16; bias ≈ 0 — the
  error is variance, not bias)
- 50/50 blend 2.51, 25%-weight 2.29 — blends do not help either
- systematic failure: ensemble mean over-predicts dark days (member-mean cloud
  smoothing vs our nonlinear cloud transmittance); confounded by ECMWF 0.25°
  grid vs the blend's ~2 km
- spread → uncertainty bands: corr(spread, |champion error|) = +0.11 — not
  usable at current lead times
- true 3–7 day lead advantage is UNTESTABLE from archives (no run-time/lead
  retention); only prospective run-tagged collection could test it (~2 req/day,
  mean+spread only, ≥8 weeks)

Scripts: `scratch/pv_backdata/phase0_ensemble.py`, `phase0b_ensmean.py`.

## Phase 0c: multi-model deterministic blend — also FAILED (2026-12-11)

Per-model hindcasts (historical-forecast API `models=`, ported champion
physics, same 38 days): icon_seamless **2.20**, ecmwf_ifs025 2.97,
meteofrance_seamless 3.28, gfs_seamless 4.83 (bias +3.08). Champion
(best_match) 2.23 — best_match effectively tracks ICON. Every blend was
worse (icon+ecmwf 2.42; +gfs 2.94; 4-model 2.99; 50/50 champion+blend 2.49;
weight grid optimum = icon 100%). Blending only decorrelates when models are
of comparable skill; here the weak models drag ICON down. Script:
`scratch/pv_backdata/phase0c_multimodel.py`.

## Alternative per-layer cloud sources (research 2026-12-11)

- MET Norway locationforecast 2.0 (verified at site): `cloud_area_fraction_
  low/medium/high` + air_temperature + wind_speed — exactly the champion
  physics inputs; hourly steps to ~60 h (2.5 d, covers mission horizon), 6-h
  to 10 d; hourly updates; free, no key (UA header); NO archive (Nordic/
  Arctic Thredds only) → prospective collection only.
- DWD Open Data: raw ICON-D2 GRIB2 (2.2 km, hourly, incl. Poland) — free but
  needs GRIB parsing; Open-Meteo already repackages it as `icon_seamless`.
- Commercial (keys): Tomorrow.io (per-layer clouds), Visual Crossing /
  OpenWeather One Call (total cloud only).

## Why ensembles (original rationale, kept for context)

`pvlib_irradiance_custom` MAE (2.26 kWh, winter n=37) is dominated by
single-model NWP error: we ingest exactly one deterministic Open-Meteo blend.
Ensemble models quantify and average away precisely that error. Open-Meteo
Ensemble API (verified live 2026-12-11, free, no API key):

- `https://ensemble-api.open-meteo.com/v1/ensemble`
- Models available: `ecmwf_ifs025` (51 members), `icon_seamless` (40),
  `gfs_seamless` (31) — one comma-separated `models=` request.
- Hourly per-member `shortwave_radiation`, `direct_radiation`,
  `diffuse_radiation` — NO GTI/tilt support; POA must be computed locally
  (we already have Hay-Davies + Faiman + PVWatts in `src/forecast/physics.rs`).
- `forecast_days` up to 7; `past_days` up to ~92 (a 37-day hindcast window
  returned in ONE request → cheap backtesting and ML replay).
- Old past_days hours can be NULL per member — percentiles must skip nulls.

## Phase 0 — validation gate BEFORE any Rust (Python, offline)

Goal: prove ensemble mean beats 2.26 kWh MAE, and that P10/P90 bands are
calibrated, using the 38 labeled days (2026-11-03 … 2026-12-10).

1. Fetch ensemble hindcast for the labeled window: members × hourly GHI/DNI/DHI
   at site coords, `past_days` covering Nov 3 → today (2 requests: 3 models).
2. Port `compute_pvlib_irradiance_custom_hourly` math to Python (or call pvlib
   equivalently: Hay-Davies POA, Faiman cell temp, PVWatts, same constants
   albedo 0.20 / PR 0.82, tilt 40 az 225) and run per member → per-member
   daily kWh; aggregate to mean / P10 / P50 / P90 per day.
   Bias caveat: 0.25° grid ≠ site; check per-model mean bias vs actual, note
   whether a simple per-model recalibration (fit yield factor on stored days)
   is required — same fit the pv-forecast-ml skill uses (a = Σ(act·g)/Σ(g²)).
3. Compare vs `pvlib_irradiance_custom` MAE and `forecast_solar` MAE on the
   same days; report PIT/coverage of the P10–P90 band.
4. GATE: ship only if ensemble-mean MAE < current best, OR bands add
   calibrated decision value (e.g. EMS uses P10) even at parity. Otherwise
   keep the raw fetch as data collection only and stop.

## Phase 1 — ingestion (v0.6.0, new self-contained `src/ensemble/` module)

- Removable module per repo convention (`mod.rs` docs + removal checklist,
  `service.rs` pure math, thin API glue).
- Scheduler: fetch after ECMWF run cycles land (~03:30 and ~15:30 UTC,
  config `ensemble.enabled`, `ensemble.models`, `ensemble.fetch_hours_utc`),
  2 requests/day total.
- Storage (keep it small; hourly-per-member is re-derivable from the API for
  92 days, so do NOT hoard it):
  - `ensemble_daily(model, member, target_date, predicted_kwh, fetched_at,
     run_tag, UNIQUE(model,member,target_date,fetched_at))` — ~860 rows/fetch.
  - `ensemble_hourly_percentiles(target_date, hour, model, p10, p50, p90,
     ghi_mean, fetched_at)` — 504 rows/fetch.
  - Both SQLite + Postgres + migration pattern from v0.5.0 (PRAGMA /
    ADD COLUMN IF NOT EXISTS; new tables in both `initialize()` stmt lists).
  - Retention: prune `fetched_at` older than 120 days (add to `db cleanup`).

## Phase 2 — calculators & reporting

- Register `ensemble_mean`, `ensemble_p50`, `ensemble_p10`, `ensemble_p90`
  in `CALCULATOR_NAMES` so `/api/report` ranks them against real production
  automatically (existing comparison loop — zero new eval code).
  These read `ensemble_daily` instead of `hourly_weather`; `calculate_all`
  dispatch extended with an Option lookup, graceful absence → skip (existing
  pattern).
- Daily summary keeps working for old days (no ensemble rows → calculators
  absent from comparisons, as today for pre-backfill dates).

## Phase 3 — API + dashboard

- `GET /api/forecast/ensemble?date=YYYY-MM-DD`: per model member spread +
  P10/P50/P90 kWh, degraded `reason` field when no data (module convention).
- Dashboard: extend Solar Forecast tab with a spread band for days 1–3
  (separate PR, test via `tools/frontend_mock_server.py`).

## Phase 4 — config: days-ahead = 3  ⚠ USER REMINDER

After the ensemble feature ships and deploys: raise `scheduler.days_ahead: 1`
→ `3` in the solar-hub config (ansible group `solar_hub` group_vars → redeploy
via `./run.sh --limit solar_hub --tags solar_hub -K`). This extends the
deterministic Open-Meteo/Forecast.Solar fetches to 3 days so /api/forecast and
the report cover the full mission horizon; the ensemble already fetches 7 days
internally. Without this step the service still only *reports* day+1.

## Phase 5 — ship & watch

- SemVer MINOR (v0.6.0), full test suite, CI, interactive ansible deploy
  (user-driven), then watch `/api/report` algorithm ranking for 2–4 weeks and
  re-run Phase-0-style comparison when spring/summer days exist (winter-only
  numbers are directional).

## Risks / notes

- Ensemble members are biased (esp. ICON at 0.25°); Phase 0 must quantify —
  mean-of-bias-corrected members usually beats raw mean.
- 0.25° grid vs site: same limitation today (Open-Meteo blend ~2 km vs 0.25°
  for ECMWF); note in docs.
- API latency: ensemble requests are slower (~seconds); scheduler is async —
  fine, but keep them out of the request path (fetch-time compute, API reads
  stored rows only).
- Privacy: no real coordinates in fixtures/tests (repo rule).
- ML later: per-member daily kWh + actuals across ≥92 days is directly
  LightGBM-ready (features = member spread/mean/bias), no extra ingestion.
