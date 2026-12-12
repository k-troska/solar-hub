# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
"""Phase-1 sky-sector POC: fetch satellite kt field on a ring of points + wind.
Ring: site + 8 bearings x rings [15, 30, 50] km. Satellite native 15-min GHI+clear.
Wind: icon_seamless hourly wind_speed_80m / wind_direction_80m at site.
Outputs: ring_satellite.json, ring_wind.json (no coordinates of ring points stored
beyond bearing/ring labels; site coords are arguments)."""
import json, math, time, urllib.request, urllib.parse, sys

LAT = float(sys.argv[1]); LON = float(sys.argv[2])
START, END = "2026-11-26", "2026-12-10"
RINGS = [15.0, 30.0, 50.0]
BEARINGS = [0, 45, 90, 135, 180, 225, 270, 315]

def offset(lat, lon, dist_km, brg_deg):
    dN = dist_km * math.cos(math.radians(brg_deg))
    dE = dist_km * math.sin(math.radians(brg_deg))
    return lat + dN / 111.0, lon + dE / (111.0 * math.cos(math.radians(lat)))

pts = [("site", LAT, LON)]
for r in RINGS:
    for b in BEARINGS:
        la, lo = offset(LAT, LON, r, b)
        pts.append((f"r{int(r)}_b{b}", la, lo))

def get(url):
    for i in range(8):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "solar-hub/1.0"})
            return json.loads(urllib.request.urlopen(req, timeout=120).read().decode())
        except urllib.error.HTTPError as e:
            print("retry", i + 1, "HTTP", e.code, e.read().decode()[:150]); time.sleep(5 + 4 * i)
        except Exception as e:
            print("retry", i + 1, str(e)[:70]); time.sleep(5 + 4 * i)
    raise RuntimeError("fetch failed")

import os
OUT = f"{WS}/ring_satellite.json"
sat, have = [], set()
if os.path.exists(OUT):
    prev = json.load(open(OUT))
    sat = prev.get("series", [])
    have = {s["day"] for s in sat}
for day in [f"2026-11-{d}" for d in range(26, 31)] + [f"2026-12-{d:02d}" for d in range(1, 11)]:
    if day in have:
        print("sat day", day, "cached"); continue
    lats = ",".join(f"{p[1]:.4f}" for p in pts)
    lons = ",".join(f"{p[2]:.4f}" for p in pts)
    url = ("https://satellite-api.open-meteo.com/v1/archive?latitude=" + lats + "&longitude=" + lons +
           f"&start_date={day}&end_date={day}&hourly=shortwave_radiation,shortwave_radiation_clear_sky"
           "&timezone=Europe%2FWarsaw&models=satellite_radiation_seamless&temporal_resolution=native")
    d = get(url)
    d = d if isinstance(d, list) else [d]
    assert len(d) == len(pts), (day, len(d))
    for (name, _, _), loc in zip(pts, d):
        h = loc["hourly"]
        sat.append({"point": name, "day": day, "time": h["time"],
                    "sw": h["shortwave_radiation"], "clear": h["shortwave_radiation_clear_sky"]})
    print("sat day", day, "ok"); time.sleep(2.5)
    json.dump({"lat": LAT, "lon": LON, "points": [p[0] for p in pts], "rings": RINGS,
               "bearings": BEARINGS, "series": sat}, open(OUT, "w"))
json.dump({"lat": LAT, "lon": LON, "points": [p[0] for p in pts], "rings": RINGS,
           "bearings": BEARINGS, "series": sat}, open(f"{WS}/ring_satellite.json", "w"))

# wind at site
lats, lons = f"{LAT:.4f}", f"{LON:.4f}"
url = ("https://historical-forecast-api.open-meteo.com/v1/forecast?latitude=" + lats + "&longitude=" + lons +
       f"&start_date={START}&end_date={END}&hourly=wind_speed_80m,wind_direction_80m"
       "&timezone=Europe%2FWarsaw&models=icon_seamless")
w = get(url)
json.dump({"time": w["hourly"]["time"], "ws": w["hourly"]["wind_speed_80m"],
           "wd": w["hourly"]["wind_direction_80m"]}, open(f"{WS}/ring_wind.json", "w"))
print("wind ok", len(w["hourly"]["time"]))
