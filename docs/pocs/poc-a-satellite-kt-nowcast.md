# POC A — Satellite clearness-index nowcast correction

**Status: PASS — validated −10% at 13:00 cutoff; NOT yet implemented in Rust.**
Run 2026-12-11. Script: `tools/analysis/b0_analysis.py`.

## Question

Production nowcast = observed kWh so far + daily pvlib forecast × remaining
GTI share. Systematic intraday error (NWP cloud errors) is not corrected.
Open-Meteo Satellite Radiation API gives observed surface irradiance at ~10 min
latency. Does observed clearness index kt = SW / SW_clearsky correct the
remaining-hours share?

## Method

- kt_sat from satellite API 10-min data (`satellite_radiation_seamless`,
  `temporal_resolution=native`); daytime gate clear-sky SW > 50 W/m².
- r = sum(sat SW, 2 h ending at cutoff) / sum(hindcast GHI, same window),
  clamped [0.3, 1.3], applied to remaining GTI share with linear decay
  (weight 1 → 0 over 4 h).
- Replay on 14 complete-telemetry days (Nov 27 – Dec 10 2026).

## Results

corr(PV hourly kWh, satellite GTI) = **0.897** vs corr(PV, hindcast GTI) =
0.670 (122 daylight hours) — the satellite sees the actual cloud state far
better than the NWP does.

Daily-kWh MAE by cutoff (n=14):

| cutoff | baseline | kt-corrected | delta |
|---|---|---|---|
| 10:00 | 2.09 | 2.09 | +0.00 |
| 11:00 | 1.83 | 1.62 | −0.21 |
| 12:00 | 1.24 | 0.94 | **−0.30 (−24%)** |
| 13:00 | 0.90 | 0.81 | −0.09 (−10%) |
| 14:00 | 0.71 | 0.58 | −0.13 (−18%) |
| 15:00 | 0.44 | 0.29 | **−0.15 (−34%)** |

Anomaly screen (sat kt high midday but actual < 15% of satellite-implied)
flagged zero days across the window — no soiling/MPPT outliers polluting the
result.

## Verdict & follow-up

PASS. Satellite kt correction beats baseline at every cutoff ≥ 11:00 and is
never worse. Implementation would extend `/api/nowcast`: fetch site satellite
10-min series at request time (or a lightweight 5-min cached job), compute the
2 h kt ratio, apply the decayed correction. Blocked on: deciding request-time
latency budget (satellite API latency ~20–60 min is acceptable for a
remaining-day correction) and one API call per request.

Caveats: n=14 winter days only; the correction is multiplicative (fails if
error is additive); hindcast GHI denominator comes from the champion model.
