# POC D — Sky-sector cloud advection for intraday nowcast (Phase 1)

**Status: UNPROVEN but promising — the advection signal is real at kt level;
daily-kWh gain over POC A is within noise at n=14. Re-test in spring.**
Run 2026-12-11. Scripts: `tools/analysis/phase1_fetch_ring.py` (data),
`phase1_skysector.py` (analysis). Results CSV: `poc-d-results.csv` (this directory).

## Question

Cloud data is grid-point data (~2 km cells), not an angular "window of the
sky". Can we approximate a sky window by sampling a ring of satellite points
around the site and advecting it along the wind vector — and does that beat
POC A's single-point satellite correction for the 0–4 h remaining-day
nowcast? Motivated by the sun-geometry fact: a cloud base on the beam path is
~8× farther away at winter noon than summer noon.

## Setup

- 25 points: site + 8 compass bearings × 3 rings (15/30/50 km).
- Satellite Radiation API, multi-coordinate (one request/day, 25 locations),
  10-min native kt. 14 telemetry days (Nov 27 – Dec 10 2026).
- Wind: ICON `wind_speed_80m`/`wind_direction_80m` historical-forecast API.
- Advection predictor: kt sampled upwind at distance `wind_speed × lead`
  (clamped 8–50 km), interpolated between bearings/rings (frozen field).
- Predictors for kt(T+L), target = observed site kt: `persist` (last 45 min),
  `nwp` (hindcast GHI/clear-sky), `adv` (upwind kt), `blend50`.
- End-to-end: B0-style daily replay (cutoffs 10–15h) with correction
  variants: b0 (2 h kt bias ratio), adv (upwind/persist ratio, leads ≤4 h),
  blend50, **biasXadv** = b0 ratio × advection ratio (multiplicative).

## Results — kt prediction (MAE, n = advection-available samples)

| lead h | n | persist | nwp | adv | blend50 | corr(adv−persist, Δtarget) |
|---|---|---|---|---|---|---|
| 1 | 69 | 0.196 | 0.278 | **0.169** | 0.182 | +0.59 |
| 2 | 55 | 0.216 | 0.309 | **0.174** | 0.188 | +0.64 |
| 3 | 41 | 0.240 | 0.373 | **0.215** | 0.221 | +0.48 |
| 4 | 28 | 0.286 | 0.460 | **0.267** | 0.272 | +0.49 |

The upwind ring **beats both persistence and NWP at every lead** — the
observed cloud field advecting in carries real 1–4 h signal.

Sun-ray diagnostic (sampling along the ~south beam direction at cloud-base
distance): corr +0.18 — beam-direction geometry adds little in winter
(overcast diffuse regime); the **wind vector is the useful direction**.

## Results — end-to-end daily-kWh MAE (n=14)

| cutoff | baseline | b0 (POC A) | adv only | blend50 | biasXadv |
|---|---|---|---|---|---|
| 10:00 | 2.088 | 2.089 | 2.133 | 2.111 | 2.124 |
| 11:00 | 1.833 | **1.620** | 1.892 | 1.756 | 1.635 |
| 12:00 | 1.240 | 0.943 | 1.226 | 1.080 | **0.936** |
| 13:00 | 0.903 | 0.810 | 0.907 | 0.805 | **0.730 (−10% vs B0)** |
| 14:00 | 0.713 | 0.579 | 0.761 | 0.636 | **0.563** |
| 15:00 | 0.438 | **0.285** | 0.434 | 0.360 | 0.289 |

Adv-only is worse than B0 everywhere: the ring ratio captures the *cloud
trend* but not the *model bias* (tilt/soiling/diffuse errors). Multiplying
the two corrections (biasXadv) wins at 12:00–14:00 (−10% at 13:00) and ties
elsewhere. At n=14 winter days that is **not** a statistically solid win.

## Verdict & follow-ups

1. **Do not ship yet.** The kt-level win is solid physics; the kWh win over
   POC A is real but small and within noise. POC A remains the intraday pick.
2. Re-run in spring with n≥30 days including convective/partial-cloud days —
   advection should matter more when the sky is broken (December was
   stratiform-dominated; corr was strongest at lead 1–2 h).
3. If it ships later: biasXadv form (bias ratio × advection ratio, decay as
   in POC A), ring fetch = 1 extra satellite request/day (25 coords),
   wind already ingested.
4. Dead ends recorded: sun-ray-direction sampling (winter), blend50 of the
   two ratios (dominated by multiplicative form).
