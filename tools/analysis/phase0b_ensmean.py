# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
import os
#!/usr/bin/env python3
"""Phase 0b: ensemble-MEAN vs deployed champion, identical physics.

Runs the ported pvlib_irradiance_custom math on ECMWF ensemble-MEAN cloud
layers/temp/wind (ensemble-api ..._ensemble_mean, archived since Mar 2026) and
compares daily kWh MAE against the deployed champion predictions (same physics
on the Open-Meteo blend). Also reports shortwave spread for band calibration.
"""
import importlib.util, json, os, urllib.request, urllib.parse
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

spec = importlib.util.spec_from_file_location("p0", os.path.join(WS, "phase0_ensemble.py"))
p0 = importlib.util.module_from_spec(spec); spec.loader.exec_module(p0)
TZ = ZoneInfo("Europe/Warsaw")
START, END = "2026-11-03", "2026-12-10"
MODEL = "ecmwf_ifs025_ensemble_mean"
VARS = ["cloud_cover", "cloud_cover_low", "cloud_cover_mid", "cloud_cover_high",
        "temperature_2m", "wind_speed_10m", "shortwave_radiation", "shortwave_radiation_spread"]

def fetch():
    path = f"{WS}/ens_mean_ecmwf.json"
    if os.path.exists(path):
        return json.load(open(path))
    params = {"latitude": float(os.environ["SITE_LAT"]), "longitude": float(os.environ["SITE_LON"]), "hourly": ",".join(VARS),
              "models": MODEL, "start_date": START, "end_date": END,
              "timezone": "Europe/Warsaw"}
    url = "https://ensemble-api.open-meteo.com/v1/ensemble?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"User-Agent": "solar-hub-phase0/1.0"})
    with urllib.request.urlopen(req, timeout=180) as r:
        data = json.loads(r.read().decode())
    if data.get("error"):
        raise SystemExit(f"API error: {data}")
    json.dump(data, open(path, "w"))
    return data

def mae(a, b):
    e = [abs(x - y) for x, y in zip(a, b)]
    return sum(e) / len(e) if e else float("nan")

def main():
    d = fetch()
    h = d["hourly"]
    suf = "_" + MODEL
    g = lambda v, i: (h.get(v + suf) or h.get(v) or [None]*len(h["time"]))[i]

    rep = json.load(open(f"{WS}/report_full.json"))
    champ = {x["date"]: (x.get("predictions") or {}).get("pvlib_irradiance_custom") for x in rep["days"]}
    actual = {x["date"]: x.get("actual_energy_kwh") for x in rep["days"]}

    daily = {}
    for i, t in enumerate(h["time"]):
        date = t[:10]
        if not (START <= date <= END) or date not in actual:
            continue
        cl, cm, ch = g("cloud_cover_low", i), g("cloud_cover_mid", i), g("cloud_cover_high", i)
        tc, wd = g("temperature_2m", i), g("wind_speed_10m", i)
        rec = daily.setdefault(date, {"kwh": 0.0, "hours": 0, "missing": 0})
        if cl is None or tc is None:
            rec["missing"] += 1
            continue
        ldt = datetime.fromisoformat(t).replace(tzinfo=TZ)
        dt_utc = ldt.astimezone(timezone.utc) - timedelta(minutes=30)
        doy = dt_utc.astimezone(TZ).timetuple().tm_yday
        az_app, _ = p0.solar_position(dt_utc)
        if az_app >= 91.0:
            continue
        rec["kwh"] += p0.hour_kwh(dt_utc, doy, cl, cm, ch, tc, wd)
        rec["hours"] += 1

    # per-day spread stats of SW (band calibration material)
    spread_ok = any(v is not None for v in (h.get("shortwave_radiation_spread" + suf) or h.get("shortwave_radiation_spread") or []))
    print(f"spread variable present: {spread_ok}")

    ds, ens, act, cha = [], [], [], []
    skipped = []
    for date in sorted(daily):
        rec = daily[date]
        if rec["missing"] > 0 or rec["hours"] == 0 or date not in champ or champ[date] is None:
            skipped.append(date); continue
        ds.append(date); ens.append(rec["kwh"]); act.append(actual[date]); cha.append(champ[date])
    print(f"days evaluated: {len(ds)} (skipped incomplete: {skipped})")
    print(f"champion  pvlib_custom(Open-Meteo blend hindcast): MAE {mae(cha, act):.2f} kWh")
    print(f"ensemble  pvlib_custom(ECMWF ens-MEAN hindcast):   MAE {mae(ens, act):.2f} kWh")
    bias = sum(e - a for e, a in zip(ens, act)) / len(ens)
    biasc = sum(c - a for c, a in zip(cha, act)) / len(cha)
    print(f"bias ensemble {bias:+.2f} kWh | bias champion {biasc:+.2f} kWh")

    # LOO recalibration of ensemble (single scalar)
    def loo(preds, acts):
        errs = []
        for i in range(len(preds)):
            tr = [(p, a) for j, (p, a) in enumerate(zip(preds, acts)) if j != i]
            s_pa = sum(p * a for p, a in tr); s_pp = sum(p * p for p, a in tr)
            a = s_pa / s_pp if s_pp > 0 else 1.0
            errs.append(abs(a * preds[i] - acts[i]))
        return sum(errs) / len(errs)
    print(f"ensemble LOO-recalibrated MAE: {loo(ens, act):.2f} kWh")
    print("\nper-day (kWh):")
    print(f"{'date':12}{'actual':>8}{'champion':>10}{'ensemble':>10}")
    for i, dte in enumerate(ds):
        print(f"{dte:12}{act[i]:8.2f}{cha[i]:10.2f}{ens[i]:10.2f}")

if __name__ == "__main__":
    main()
