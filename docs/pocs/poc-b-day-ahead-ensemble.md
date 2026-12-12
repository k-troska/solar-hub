# POC B — Day-ahead ensemble forecasting (Phase 0)

**Status: FAILED the gate — do not ship an ensemble calculator.**
Run 2026-12-11. Scripts: `tools/analysis/phase0_ensemble.py`,
`phase0b_ensmean.py`, `phase0_validate.py`. Full plan + API archaeology:
`docs/plans/day-ahead-ensemble.md`.

## Question

Could Open-Meteo ensemble members (ECMWF IFS025 51 members, ICON 40, GFS 31)
beat the champion `pvlib_irradiance_custom` (2.2–2.3 kWh winter MAE) at the
1–3 day mission horizon, or provide calibrated P10/P90 bands?

## Method

Per-member hindcast fetch (`past_days` up to ~92, one request per model),
Python port of the champion physics (validated to 0.017 kWh/day vs Rust),
per-member daily kWh → mean / P10 / P50 / P90, compared on 38 labeled days.

## Results

| variant | daily MAE kWh |
|---|---|
| champion (Open-Meteo blend hindcast) | **2.23** |
| ECMWF ensemble mean | 3.07 (LOO-recalibrated 3.16, bias ≈ 0) |
| 50/50 blend champion+ensmean | 2.51 |
| 25% ensmean weight | 2.29 |
| corr(spread, \|champion error\|) | +0.11 (unusable) |

Failure mode: ensemble-mean cloud smoothing over-predicts dark days against
our nonlinear cloud transmittance; confounded by ECMWF 0.25° grid vs the
blend's ~2 km. True 3–7 day ensemble advantage is untestable from archives
(no run-time retention on free API) — only prospective run-tagged collection
(~2 req/day, ≥8 weeks) could test it.

## Verdict

Ensemble mean and spread bands: dead at 1–3 d. Keep raw ensemble fetch as
passive data collection only if we ever want the prospective experiment.
