# POC C — Multi-model deterministic blend (Phase 0c)

**Status: FAILED — every blend worse than ICON alone.**
Run 2026-12-11. Script: `tools/analysis/phase0c_multimodel.py`.

## Question

Does blending deterministic NWP models (ICON / ECMWF IFS025 / AROME / GFS via
historical-forecast API `models=`) beat the single best model, per the usual
"diversity decorrelates error" argument?

## Results (same 38 labeled days, ported champion physics)

| source | daily MAE kWh |
|---|---|
| icon_seamless | **2.20** |
| champion (best_match) | 2.23 |
| ecmwf_ifs025 | 2.97 |
| meteofrance_seamless | 3.28 |
| gfs_seamless | 4.83 (bias +3.08) |
| icon+ecmwf blend | 2.42 |
| icon+ecmwf+gfs | 2.94 |
| 4-model blend | 2.99 |
| 50/50 champion+blend | 2.49 |
| weight-grid optimum | ICON 100% |

## Verdict

Blending only helps between models of comparable skill; here the weaker
models drag ICON down. best_match effectively already tracks ICON. Dead end;
don't re-litigate without new models in the mix.
