# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
import os
#!/usr/bin/env python3
"""Validate the ported pvlib_custom physics against deployed predictions."""
import json, os, sys, importlib.util
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

spec = importlib.util.spec_from_file_location("p0", os.path.join(WS, "phase0_ensemble.py"))
p0 = importlib.util.module_from_spec(spec); spec.loader.exec_module(p0)
TZ = ZoneInfo("Europe/Warsaw")

rep = json.load(open(f"{WS}/report_full.json"))
champ = {d["date"]: (d.get("predictions") or {}).get("pvlib_irradiance_custom") for d in rep["days"]}

errs = []
for fn in sorted(os.listdir(f"{WS}/days")):
    d = json.load(open(f"{WS}/days/{fn}")); date = d["date"]
    pred = champ.get(date)
    hrs = (d.get("weather") or {}).get("hourly") or []
    if pred is None or not hrs: continue
    total = 0.0
    for h in hrs:
        t = h["time"]  # naive local "YYYY-MM-DDTHH:00"
        ldt = datetime.fromisoformat(t).replace(tzinfo=TZ)
        dt_utc = ldt.astimezone(timezone.utc) - timedelta(minutes=30)
        doy = dt_utc.astimezone(TZ).timetuple().tm_yday
        az_app, _ = p0.solar_position(dt_utc)
        if az_app >= 91.0:
            continue
        total += p0.hour_kwh(dt_utc, doy, h.get("cloud_cover_low"), h.get("cloud_cover_mid"),
                             h.get("cloud_cover_high"), h.get("temperature_2m"), h.get("wind_speed_10m"))
    e = total - pred
    errs.append((date, total, pred, e))
    if abs(e) > 0.15:
        print(f"  MISMATCH {date}: ported={total:.2f} rust={pred:.2f} diff={e:+.2f}")
mae_e = sum(abs(x[3]) for x in errs)/len(errs)
worst = max(errs, key=lambda x: abs(x[3]))
print(f"days compared: {len(errs)}  mean |ported-rust| = {mae_e:.3f} kWh  worst {worst[0]} {worst[3]:+.2f}")
