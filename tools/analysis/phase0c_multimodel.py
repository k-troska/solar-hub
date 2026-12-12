# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
import os
#!/usr/bin/env python3
"""Multi-model deterministic blend test (option 1) on the 38 labeled days.

Fetches per-model hindcasts (cloud layers + temp + wind) from the historical
forecast API and runs the ported champion physics per model, then compares:
per-model MAE, equal-weight blends, and a small weight grid (overfit caveat).
"""
import importlib.util, json, os, urllib.request, urllib.parse
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

spec = importlib.util.spec_from_file_location("p0",
    os.path.join(WS, "phase0_ensemble.py"))
p0 = importlib.util.module_from_spec(spec); spec.loader.exec_module(p0)
TZ = ZoneInfo("Europe/Warsaw")
START, END = "2026-11-03", "2026-12-10"
MODELS = ["icon_seamless", "ecmwf_ifs025", "gfs_seamless", "meteofrance_seamless"]
VARS = ["cloud_cover_low", "cloud_cover_mid", "cloud_cover_high", "temperature_2m", "wind_speed_10m"]

def fetch(model):
    path = f"{WS}/hist_{model}.json"
    if os.path.exists(path):
        return json.load(open(path))
    params = {"latitude": float(os.environ["SITE_LAT"]), "longitude": float(os.environ["SITE_LON"]), "hourly": ",".join(VARS),
              "models": model, "start_date": START, "end_date": END,
              "timezone": "Europe/Warsaw"}
    url = "https://historical-forecast-api.open-meteo.com/v1/forecast?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"User-Agent": "solar-hub-phase0/1.0"})
    with urllib.request.urlopen(req, timeout=180) as r:
        data = json.loads(r.read().decode())
    if data.get("error"):
        raise SystemExit(f"{model}: {data}")
    json.dump(data, open(path, "w"))
    return data

def daily_kwh(h):
    """Ported champion physics over the window -> {date: kwh or None if incomplete}."""
    times = h["time"]
    agg = {}
    for i, t in enumerate(times):
        date = t[:10]
        if not (START <= date <= END):
            continue
        cl = h["cloud_cover_low"][i]; cm = h["cloud_cover_mid"][i]; ch = h["cloud_cover_high"][i]
        tc = h["temperature_2m"][i]; wd = h["wind_speed_10m"][i]
        rec = agg.setdefault(date, {"kwh": 0.0, "n": 0, "missing": 0})
        if cl is None or tc is None:
            rec["missing"] += 1; continue
        ldt = datetime.fromisoformat(t).replace(tzinfo=TZ)
        dt_utc = ldt.astimezone(timezone.utc) - timedelta(minutes=30)
        doy = dt_utc.astimezone(TZ).timetuple().tm_yday
        az_app, _ = p0.solar_position(dt_utc)
        if az_app >= 91.0:
            continue
        rec["kwh"] += p0.hour_kwh(dt_utc, doy, cl, cm, ch, tc, wd)
        rec["n"] += 1
    return {d: (r["kwh"] if r["missing"] == 0 and r["n"] > 0 else None) for d, r in agg.items()}

def mae(p, a):
    e = [abs(x - y) for x, y in zip(p, a)]
    return sum(e) / len(e) if e else float("nan")

def main():
    rep = json.load(open(f"{WS}/report_full.json"))
    actual = {x["date"]: x["actual_energy_kwh"] for x in rep["days"] if x.get("actual_energy_kwh") is not None}
    champ = {x["date"]: (x.get("predictions") or {}).get("pvlib_irradiance_custom") for x in rep["days"]}

    preds = {}
    for m in MODELS:
        h = fetch(m)["hourly"]
        dk = daily_kwh(h)
        preds[m] = {d: v for d, v in dk.items() if v is not None}
        ds = [d for d in sorted(actual) if d in preds[m] and champ.get(d) is not None]
        p = [preds[m][d] for d in ds]; a = [actual[d] for d in ds]
        bias = sum(x - y for x, y in zip(p, a)) / len(p)
        print(f"{m:22} n={len(ds):2d} MAE={mae(p, a):5.2f} kWh  bias={bias:+5.2f}")

    # champion on the same day sets
    print()
    base_ds = [d for d in sorted(actual) if all(d in preds[m] for m in MODELS) and champ.get(d) is not None]
    print(f"common days across all models + champion: {len(base_ds)}")
    a = [actual[d] for d in base_ds]
    c = [champ[d] for d in base_ds]
    print(f"{'champion (best_match)':26} MAE={mae(c, a):5.2f} kWh")
    for combo in [("icon_seamless",), ("icon_seamless", "ecmwf_ifs025"),
                  ("icon_seamless", "ecmwf_ifs025", "gfs_seamless"),
                  ("icon_seamless", "ecmwf_ifs025", "gfs_seamless", "meteofrance_seamless")]:
        p = [sum(preds[m][d] for m in combo) / len(combo) for d in base_ds]
        print(f"{'blend ' + '+'.join(x.split('_')[0] for x in combo):26} MAE={mae(p, a):5.2f} kWh")

    # weight grid over 3 main models (0.0..1.0 step 0.25)
    ms = ["icon_seamless", "ecmwf_ifs025", "gfs_seamless"]
    best = (None, 1e9)
    for w1 in (0, 0.25, 0.5, 0.75, 1.0):
        for w2 in (0, 0.25, 0.5, 0.75, 1.0):
            w3 = 1.0 - w1 - w2
            if w3 < -1e-9 or w3 > 1.0:
                continue
            p = [w1 * preds[ms[0]][d] + w2 * preds[ms[1]][d] + w3 * preds[ms[2]][d] for d in base_ds]
            m = mae(p, a)
            if m < best[1]:
                best = ((w1, w2, w3), m)
    print(f"\nbest weight grid {ms}: {best[0]} -> MAE {best[1]:.2f} (grid-fit, optimistic)")
    # champion+blend combos
    p = [0.5 * champ[d] + 0.5 * sum(preds[m][d] for m in ms) / 3 for d in base_ds]
    print(f"{'50% champion + 50% blend':26} MAE={mae(p, a):5.2f} kWh")

if __name__ == "__main__":
    main()
