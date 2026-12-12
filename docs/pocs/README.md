# Forecast POC archive

One file per proof-of-concept, with methodology, results tables, and a verdict —
so we never re-run what has already been settled. Scripts live in
`tools/analysis/`; results quoted here are real runs against production data
(winter 2026, 38 labeled days at the deployment site — coordinates live only
in the untracked production config, never in this directory).

## Shared harness

- **Labeled data:** 38 days with real daily kWh (Nov 3 – Dec 10 2026); 14 of
  those have complete 5-min telemetry (Nov 27 – Dec 10) for intraday tests.
- **Champion:** `pvlib_irradiance_custom` (Hay-Davies POA + Faiman + PVWatts,
  tilt 40, az 225, albedo 0.20, PR 0.82) on Open-Meteo best_match hindcast.
  Winter daily MAE ≈ 2.2–2.3 kWh. A Python port (validated to 0.017 kWh/day
  vs the Rust output) underpins every POC: `tools/analysis/phase0_ensemble.py`.
- **Metric:** daily kWh MAE against actual production (and kt MAE for
  intraday cloud tests).
- **Reproduce:** set `POC_DATA` to a dir containing the fetched inputs
  (`telemetry_history.json`, `report_full.json`, `days/*.json` from the
  production API; `satellite_10min.json`, `ring_satellite.json`,
  `ring_wind.json`, `hist_*.json` re-fetchable via the phase scripts, which
  take coordinates through `SITE_LAT`/`SITE_LON` env vars), then run the
  script named in each POC.

## Results summary

| POC | Question | Verdict | Key numbers |
|---|---|---|---|
| [A — satellite kt nowcast correction](poc-a-satellite-kt-nowcast.md) | Does observed satellite clearness index correct the intraday nowcast? | **PASS** — not yet implemented | −10% MAE @ 13:00 (0.90→0.81 kWh), −34% @ 15:00 |
| [B — day-ahead ensemble](poc-b-day-ahead-ensemble.md) | Do ensemble members beat the champion at 1–3 d? | **FAIL** | ens-mean 3.07 vs champion 2.23 kWh; spread corr +0.11 |
| [C — multi-model blend](poc-c-multimodel-blend.md) | Does blending ICON/ECMWF/GFS/AROME help? | **FAIL** | every blend worse than ICON alone (2.20) |
| [D — sky-sector advection](poc-d-sky-sector-advection.md) | Do upwind-ring clouds improve the 1–4 h nowcast? | **UNPROVEN, promising** | kt MAE: adv 0.17 vs NWP 0.28 @ 1 h; kWh @13: 0.73 (bias×adv) vs 0.81 (B0) vs 0.90 (base), n=14 |

## Cloud/sky data granularity facts (measured 2026-12-11)

- NWP cloud (low/mid/high) is **grid-cell point data**: ~2 km (ICON-D2 via
  Open-Meteo best_match), ~2.5 km (AROME), ~1 km (MET Norway), 25 km
  (ECMWF/GFS). No angular "window of sky" exists in any API.
- Open-Meteo accepts **comma-separated multi-coordinates** in one request
  (forecast + historical-forecast + satellite APIs) — the way to build a
  directional sky sample.
- Satellite Radiation API: 2.5 km grid, native ~10-min, ~20–60 min latency
  (archive lag longer), irradiance only (no per-layer cloud). Gotcha: dates
  must be zero-padded (`2026-12-01`, not `2026-12-1`) or it returns a 400
  "Invalid date format".
- Sun geometry at the site: noon elevation 13.9° Dec vs 60.7° Jun — a 2 km
  cloud base on the sun ray sits ~8.1 km away in winter vs ~1.1 km in summer.
  A "sun window" sampler must be season-aware; an **advection** (wind-vector)
  sampler is what actually predicted cloud changes (POC D).
