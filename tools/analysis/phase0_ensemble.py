# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
import os
#!/usr/bin/env python3
"""Phase 0 gate for day-ahead ensemble forecasting (docs/plans/day-ahead-ensemble.md).

Ports src/forecast/physics.rs compute_pvlib_custom_hourly EXACTLY (NOAA solar
position, Haurwitz/Erbs clear-sky, custom layered-cloud transmittance,
Hay-Davies POA, Faiman, PVWatts; albedo 0.20, PR 0.82) and runs it per
ensemble member using Open-Meteo Ensemble API cloud layers / temperature /
wind, then compares member-mean / P10-P90 daily kWh against real production
on the labeled days, vs the deployed champion MAE.

Caveat: ensemble API hourly radiation-family conventions vs hourly means add a
small bias vs the main API used by the service; per-model bias recalibration
(LOO scalar) is reported alongside raw numbers.
"""
import json, math, os, urllib.request, urllib.parse
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

LAT = float(os.environ["SITE_LAT"]); LON = float(os.environ["SITE_LON"])
TZ = ZoneInfo(os.environ.get("SITE_TZ", "Europe/Warsaw"))
TILT, AZ, CAP, ALBEDO, PR = 40.0, 225.0, 6.37, 0.20, 0.82
START, END = "2026-11-03", "2026-12-10"
MODELS = ["ecmwf_ifs025", "icon_seamless", "gfs_seamless"]
VARS = ["cloud_cover", "cloud_cover_low", "cloud_cover_mid", "cloud_cover_high",
        "temperature_2m", "wind_speed_10m"]

def fetch(model):
    path = f"{WS}/ens_{model}.json"
    if os.path.exists(path):
        return json.load(open(path))
    params = {"latitude": LAT, "longitude": LON, "hourly": ",".join(VARS),
              "models": model, "past_days": 40, "forecast_days": 1,
              "timezone": "Europe/Warsaw"}
    url = "https://ensemble-api.open-meteo.com/v1/ensemble?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"User-Agent": "solar-hub-phase0/1.0"})
    with urllib.request.urlopen(req, timeout=180) as r:
        data = json.loads(r.read().decode())
    json.dump(data, open(path, "w"))
    return data

# ---- ported physics (mirror of physics.rs / astronomy.rs) -------------------
def extraterrestrial(doy):
    b = 2.0 * math.pi * (doy - 1.0) / 365.0
    return 1366.1 * (1.000110 + 0.034221*math.cos(b) + 0.001280*math.sin(b)
                     + 0.000719*math.cos(2*b) + 0.000077*math.sin(2*b))

def clearsky_haurwitz_erbs(az_deg, doy):
    cos_z = math.cos(math.radians(az_deg))
    if cos_z <= 0.01: return 0.0, 0.0, 0.0
    ghi = max((1098.0 * cos_z * math.exp(-0.057 / cos_z)), 0.0)
    dni_extra = extraterrestrial(doy)
    kt = max(0.0, min(1.0, ghi / (dni_extra * cos_z)))
    if kt <= 0.22: df = 1.0 - 0.09*kt
    elif kt <= 0.80: df = 0.9511 - 0.1604*kt + 4.388*kt**2 - 16.638*kt**3 + 12.336*kt**4
    else: df = 0.165
    dhi = max(df*ghi, 0.0); dni = max((ghi - dhi)/cos_z, 0.0)
    return ghi, dni, dhi

def solar_position(dt_utc):
    jd = dt_utc.timestamp()/86400.0 + 2440587.5
    jc = (jd - 2451545.0)/36525.0
    l0 = (280.46646 + jc*(36000.76983 + jc*0.0003032)) % 360.0
    m = (357.52911 + jc*(35999.05029 - 0.0001537*jc)) % 360.0
    mr = math.radians(m)
    e = 0.016708634 - jc*(0.000042037 + 0.0000001267*jc)
    eqc = math.sin(mr)*(1.914602 - jc*(0.004817 + 0.000014*jc)) + math.sin(2*mr)*(0.019993 - 0.000101*jc) + math.sin(3*mr)*0.000289
    stl = l0 + eqc
    om = math.radians(125.04 - 1934.136*jc)
    sal = stl - 0.00569 - 0.00478*math.sin(om)
    mo = 23.0 + (26.0 + (21.448 - jc*(46.815 + jc*(0.00059 - jc*0.001813)))/60.0)/60.0
    oc = mo + 0.00256*math.cos(om); orad = math.radians(oc)
    decl = math.asin(math.sin(orad)*math.sin(math.radians(sal)))
    y = math.tan(orad/2.0)**2; l0r = math.radians(l0)
    eqt = 4.0*math.degrees(y*math.sin(2*l0r) - 2*e*math.sin(mr) + 4*e*y*math.sin(mr)*math.cos(2*l0r)
                           - 0.5*y*y*math.sin(4*l0r) - 1.25*e*e*math.sin(2*mr))
    mu = (dt_utc.timestamp() % 86400)/60.0
    tst = (mu + eqt + 4.0*LON) % 1440.0
    ha = tst/4.0 - 180.0 if tst/4.0 >= 0 else tst/4.0 + 180.0
    hr = math.radians(ha); lr = math.radians(LAT)
    cz = max(-1.0, min(1.0, math.sin(lr)*math.sin(decl) + math.cos(lr)*math.cos(decl)*math.cos(hr)))
    z = math.degrees(math.acos(cz)); el = 90.0 - z
    if el > 85.0: ref = 0.0
    elif el > 5.0:
        te = math.tan(math.radians(el)); ref = (58.1/te - 0.07/te**3 + 0.000086/te**5)/3600.0
    elif el > -0.575:
        ref = (1735.0 + el*(-518.2 + el*(103.4 + el*(-12.79 + el*0.711))))/3600.0
    else:
        ref = (-20.774/math.tan(math.radians(el)))/3600.0
    az_app = max(0.0, min(180.0, z - ref))
    den = math.cos(lr)*math.sin(math.radians(z))
    if abs(den) < 1e-9: az = 180.0
    else:
        arg = max(-1.0, min(1.0, (math.sin(lr)*cz - math.sin(decl))/den))
        base = math.degrees(math.acos(arg))
        az = (base+180.0) % 360.0 if ha > 0 else (540.0 - base) % 360.0
    return az_app, az

def hay_davies_poa(zen_app, sol_az, dni, ghi, dhi, dni_extra):
    tilt = math.radians(TILT); zen = math.radians(zen_app)
    sa = math.radians(AZ); soa = math.radians(sol_az)
    cos_aoi = max(0.0, math.cos(zen)*math.cos(tilt) + math.sin(zen)*math.sin(tilt)*math.cos(soa - sa))
    poa_beam = max(dni, 0.0)*cos_aoi
    cz = max(0.0, math.cos(zen))
    ai = max(0.0, min(1.0, max(dni, 0.0)/dni_extra)) if dni_extra > 1.0 else 0.0
    rb = min(cos_aoi/cz, 5.0) if cz > 0.0175 else 0.0
    sv = (1.0 + math.cos(tilt))/2.0
    return max(poa_beam + max(dhi,0.0)*(ai*rb + (1-ai)*sv) + max(ghi,0.0)*ALBEDO*(1.0-math.cos(tilt))/2.0, 0.0)

def poa_to_kwh(poa, t_c, wind):
    poa = max(poa, 0.0)
    if poa <= 0: return 0.0
    w = max(wind, 0.0)
    tc = t_c + poa/(25.0 + 6.84*w)
    dc = (poa/1000.0)*(CAP*1000.0)*(1.0 - 0.004*(tc - 25.0))
    return round(max(dc/1000.0*PR, 0.0)*100.0)/100.0

def hour_kwh(dt_utc, doy, cl, cm, ch, t_c, wind):
    az_app, sol_az = solar_position(dt_utc)
    if az_app > 91.0:  # below horizon-ish; daylight filter applied separately
        pass
    ghi_c, dni_c, _ = clearsky_haurwitz_erbs(az_app, doy)
    if cl is None and cm is None and ch is None:
        return 0.0
    cl = (cl or 0)/100.0; cm = (cm or 0)/100.0; ch = (ch or 0)/100.0
    cl = max(0.0, min(1.0, cl)); cm = max(0.0, min(1.0, cm)); ch = max(0.0, min(1.0, ch))
    dni_t = max(0.0, min(1.0, (1-0.85*cl)*(1-0.65*cm)*(1-0.25*ch)))
    ghi_t = max(0.08, min(1.0, (1-0.72*cl)*(1-0.45*cm)*(1-0.15*ch)))
    ghi_e, dni_e = ghi_c*ghi_t, dni_c*dni_t
    cos_z = math.cos(math.radians(az_app)); cos_z = max(0.0, cos_z)
    dhi_e = max(ghi_e - dni_e*cos_z, 0.0)
    poa = hay_davies_poa(az_app, sol_az, dni_e, ghi_e, dhi_e, extraterrestrial(doy))
    return poa_to_kwh(poa, t_c if t_c is not None else 15.0, wind if wind is not None else 1.0)

def mae(preds, acts):
    e = [abs(a - p) for p, a in zip(preds, acts)]
    return sum(e)/len(e) if e else float("nan")

def main():
    rep = json.load(open(f"{WS}/report_full.json"))
    actual = {d["date"]: d["actual_energy_kwh"] for d in rep["days"] if d.get("actual_energy_kwh") is not None}
    champ = {d["date"]: (d.get("predictions") or {}).get("pvlib_irradiance_custom") for d in rep["days"]}

    # daylight windows per day (NOAA sunrise..sunset via zenith test is enough for sum window;
    # mirror Rust: hour labels within [sunrise, sunset] local)
    data = {m: fetch(m) for m in MODELS}
    days = [d for d in actual if START <= d <= END]

    results = {}   # model -> {date: [member daily kwh]}
    excluded = {}
    for m in MODELS:
        h = data[m]["hourly"]
        times = h["time"]
        vkeys = list(h.keys())
        series = {}
        for v in VARS:
            series[v] = {k: h[k] for k in vkeys if k == v or k.startswith(v + "_member")}
        # member suffix list: "" (control) or "_memberNN"
        members = sorted({k[len(VARS[0]):] for k in series[VARS[0]]})
        results[m] = {}
        excluded[m] = 0
        # index times by date
        idx = {}
        for i, t in enumerate(times):
            idx.setdefault(t[:10], []).append(i)
        for d in days:
            idxs = idx.get(d, [])
            if not idxs:
                continue
            mdaily = []
            for suf in members:
                tot = 0.0; ok = True
                for i in idxs:
                    t = times[i]
                    clh = series["cloud_cover"].get("cloud_cover" + suf)[i]
                    cmh = series["cloud_cover_mid"].get("cloud_cover_mid" + suf)[i]
                    chh = series["cloud_cover_high"].get("cloud_cover_high" + suf)[i]
                    tch = series["temperature_2m"].get("temperature_2m" + suf)[i]
                    wnd = series["wind_speed_10m"].get("wind_speed_10m" + suf)[i]
                    if clh is None or tch is None:
                        ok = False; break
                    ldt = datetime.fromisoformat(t).replace(tzinfo=TZ)
                    dt_utc = ldt.astimezone(timezone.utc) - timedelta(minutes=30)
                    doy = dt_utc.astimezone(TZ).timetuple().tm_yday
                    az_app, _ = solar_position(dt_utc)
                    if az_app >= 91.0:  # night: label-hour midpoint below horizon
                        continue
                    tot += hour_kwh(dt_utc, doy, clh, cmh, chh, tch, wnd)
                if ok:
                    mdaily.append(tot)
            if mdaily:
                results[m][d] = mdaily
            else:
                excluded[m] += 1

    # pooled ensemble across models
    pooled = {d: sum((results[m].get(d, []) for m in MODELS), []) for d in days}

    def q(xs, p):
        xs = sorted(xs); n = len(xs)
        if n == 0: return float("nan")
        i = p*(n-1); lo, hi = int(i), min(int(i)+1, n-1)
        return xs[lo] + (xs[hi]-xs[lo])*(i - lo)

    ds = [d for d in days if pooled.get(d) and d in actual]
    print(f"evaluated days: {len(ds)} ({ds[0]}..{ds[-1]})")
    champ_pred = [champ[d] for d in ds if champ.get(d)]
    champ_act = [actual[d] for d in ds if champ.get(d)]
    print(f"champion pvlib_irradiance_custom MAE (same days): {mae(champ_pred, champ_act):.2f} kWh (n={len(champ_act)})")

    print(f"\n{'model':16} {'rawMAE':>7} {'bias':>7} {'LOO-recall':>9} {'P10-90 cov':>10}")
    def loo_mae(preds, acts):
        errs = []
        for i in range(len(preds)):
            tr = [(p, a) for j, (p, a) in enumerate(zip(preds, acts)) if j != i]
            s_pa = sum(p*a for p, a in tr); s_pp = sum(p*p for p, a in tr)
            a = s_pa/s_pp if s_pp > 0 else 1.0
            errs.append(abs(a*preds[i] - acts[i]))
        return sum(errs)/len(errs)
    for m in MODELS + ["POOLED"]:
        src = results[m] if m != "POOLED" else pooled
        if m == "POOLED": src = pooled
        preds, acts, cov = [], [], 0
        for d in ds:
            ms = results[m].get(d, []) if m != "POOLED" else pooled.get(d, [])
            if not ms: continue
            preds.append(sum(ms)/len(ms)); acts.append(actual[d])
            if q(ms, 0.10) <= actual[d] <= q(ms, 0.90): cov += 1
        n = len(preds)
        if n == 0:
            print(f"{m:16} no data (excluded {excluded.get(m,0)} days)"); continue
        bias = sum(p-a for p, a in zip(preds, acts))/n
        print(f"{m:16} {mae(preds, acts):7.2f} {bias:+7.2f} {loo_mae(preds, acts):9.2f} {cov/n:10.0%}")

    # per-day table for Pooled
    print("\npooled per-day: date actual mean p10 p90 err")
    for d in ds:
        ms = pooled[d]
        print(f"{d} {actual[d]:6.2f} {sum(ms)/len(ms):6.2f} {q(ms,0.1):6.2f} {q(ms,0.9):6.2f} {sum(ms)/len(ms)-actual[d]:+6.2f}  (members n={len(ms)})")

if __name__ == "__main__":
    main()
