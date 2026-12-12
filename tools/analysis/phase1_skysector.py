# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
import os
"""Phase-1 sky-sector POC.

Question: does observed cloud advection from an upwind ring of satellite kt
samples beat (a) site kt persistence and (b) NWP hindcast kt for predicting
site kt 1-4 h ahead, and does it improve the 13:00 daily nowcast beyond the
B0 single-point correction?

Predictors for target kt_site(T+L):
  persist : mean of last 30 min site kt at cutoff T
  nwp     : hindcast GHI / satellite clear-sky at hour T+L (production nowcast basis)
  adv     : kt sampled on upwind ring at distance ws*L along wind-from bearing,
            interpolated between bearings/rings, frozen-field advection
  blend   : 0.5*(persist + adv)
End-to-end nowcast variants at each cutoff (B0 replay mechanics):
  baseline  : sof + pred_day * remaining GTI share
  b0        : constant kt-ratio correction r (sat/hind 2h window), weight-decayed
  adv       : per-lead advection ratio clamp(adv/persist), fallback to b0 beyond 4 h
  blend50   : 0.5/0.5 of the two corrections
"""
import json, math, csv
from datetime import datetime, timedelta
from zoneinfo import ZoneInfo
import importlib.util

TZ = ZoneInfo("Europe/Warsaw")
spec = importlib.util.spec_from_file_location("b0", f"{WS}/b0_analysis.py")
b0 = importlib.util.module_from_spec(spec); spec.loader.exec_module(b0)
spec2 = importlib.util.spec_from_file_location("p0", f"{WS}/phase0_ensemble.py")
p0 = importlib.util.module_from_spec(spec2); spec2.loader.exec_module(p0)

RING = json.load(open(f"{WS}/ring_satellite.json"))
WIND = json.load(open(f"{WS}/ring_wind.json"))

# kt(point, datetime) from native 15-min samples, gated clear>50, clipped
kt = {}
nativetimes = {}
for s in RING["series"]:
    pt = s["point"]
    tl = []
    for t, sw, cl in zip(s["time"], s["sw"], s["clear"]):
        dt = datetime.fromisoformat(t)
        if sw is None or not cl or cl <= 50: continue
        v = max(0.0, min(1.2, sw / cl))
        tl.append((dt, v))
    kt.setdefault(pt, []).extend(tl)
for pt in kt: kt[pt].sort()

def kt_recent(point, T, window_min=60):
    tl = kt.get(point, [])
    vals = [v for (t, v) in tl if T - timedelta(minutes=window_min) <= t < T]
    return sum(vals) / len(vals) if vals else None

def kt_hour(point, date, hour):
    tl = kt.get(point, [])
    vals = [v for (t, v) in tl if t.date().isoformat() == date and t.hour == hour]
    return sum(vals) / len(vals) if vals else None

wind = {}
for t, ws_, wd_ in zip(WIND["time"], WIND["ws"], WIND["wd"]):
    if ws_ is not None and wd_ is not None:
        dt = datetime.fromisoformat(t)
        wind[(dt.date().isoformat(), dt.hour)] = (ws_, wd_)

def interp_ring(point_sets_at_dist):
    pass

def ring_kt(date, T, bearing, dist):
    """kt at upwind point: bearing = wind-from degrees, dist km (8..50)."""
    k0 = int(bearing // 45) % 8
    frac = (bearing % 45) / 45.0
    out, wsum = 0.0, 0.0
    for k, wgt in ((k0, 1 - frac), ((k0 + 1) % 8, frac)):
        if wgt <= 0: continue
        b = k * 45
        site = kt_recent("site", T); v = None
        if dist <= 15:
            v15 = kt_recent(f"r15_b{b}", T)
            if site is not None and v15 is not None:
                v = site + (v15 - site) * dist / 15.0
        elif dist <= 30:
            v15, v30 = kt_recent(f"r15_b{b}", T), kt_recent(f"r30_b{b}", T)
            if v15 is not None and v30 is not None:
                v = v15 + (v30 - v15) * (dist - 15) / 15.0
        else:
            v30, v50 = kt_recent(f"r30_b{b}", T), kt_recent(f"r50_b{b}", T)
            if v30 is not None and v50 is not None:
                v = v30 + (v50 - v30) * (dist - 30) / 20.0
        if v is not None:
            out += wgt * v; wsum += wgt
    return out / wsum if wsum > 0 else None

# usable days exactly as B0
hourly_tel, nsamples = b0.load_telemetry_hourly()
sat = b0.load_satellite()
hind = b0.load_hindcast()
rep = json.load(open(f"{WS}/report_full.json"))
days = {d["date"]: d for d in rep["days"]}
usable = []
for date in sorted(days):
    d = days[date]
    act = d.get("actual_energy_kwh")
    pred = (d.get("predictions") or {}).get("pvlib_irradiance_custom")
    ns = sum(n for (dd, hh), n in nsamples.items() if dd == date)
    if act and pred and ns >= 1300 and date in hind:
        usable.append(date)
print(f"usable days: {len(usable)}: {usable[0]}..{usable[-1]}")

def Tdt(date, h):
    # satellite/ring timestamps are naive local (Warsaw); keep T naive too
    return datetime(int(date[:4]), int(date[5:7]), int(date[8:10]), h)

# ---------- Part 1: kt prediction at lead 1..4 h ----------
rows = []
per_lead = {L: {"persist": [], "nwp": [], "adv": [], "blend": [], "dp": [], "dt_": []} for L in (1, 2, 3, 4)}
ray_pairs = []
for date in usable:
    for T in range(10, 16):
        w = wind.get((date, T))
        if not w: continue
        ws80, wd = w
        persist = kt_recent("site", Tdt(date, T), 45)
        if persist is None: continue
        el = 90.0 - p0.solar_position(Tdt(date, T).replace(tzinfo=TZ).astimezone(__import__("datetime").timezone.utc))[0]
        for L in (1, 2, 3, 4):
            target = kt_hour("site", date, T + L)
            if target is None: continue
            hrec = hind[date].get(T + L) or {}
            clr = (sat.get((date, T + L)) or {}).get("clear") or 0
            nwp = (hrec.get("ghi") or 0) / clr if clr > 50 else None
            dist = max(8.0, min(50.0, ws80 * L))
            adv = ring_kt(date, Tdt(date, T), wd, dist) if ws80 > 2 else None
            d = per_lead[L]
            d["persist"].append(abs(persist - target))
            if nwp is not None: d["nwp"].append(abs(nwp - target))
            if adv is not None:
                d["adv"].append(abs(adv - target))
                d["blend"].append(abs(0.5 * (persist + adv) - target))
                d["dp"].append(adv - persist); d["dt_"].append(target - persist)
            if L == 2 and el > 5:
                dray = max(5.0, min(50.0, 2.0 / math.tan(math.radians(el))))
                kray = ring_kt(date, Tdt(date, T), 180.0, dray)  # winter sun ~ south
                if kray is not None:
                    ray_pairs.append((kray - persist, target - persist))

def mae(x): return sum(x) / len(x) if x else float("nan")
def pear(xs, ys):
    n = len(xs)
    if n < 8: return float("nan")
    mx, my = sum(xs)/n, sum(ys)/n
    cov = sum((a-mx)*(b-my) for a, b in zip(xs, ys))
    vx = sum((a-mx)**2 for a in xs); vy = sum((b-my)**2 for b in ys)
    return cov/math.sqrt(vx*vy) if vx > 0 and vy > 0 else float("nan")

print("\n=== kt prediction MAE by lead (subset with advection available) ===")
print(f"{'lead':>4} {'n':>4} {'persist':>8} {'nwp':>8} {'adv':>8} {'blend':>8} {'corr(adv-p, tgt-p)':>18}")
out_rows = []
for L in (1, 2, 3, 4):
    d = per_lead[L]; n = len(d["adv"])
    c = pear(d["dp"], d["dt_"])
    print(f"{L:>4} {n:>4} {mae(d['persist']):8.3f} {mae(d['nwp']):8.3f} {mae(d['adv']):8.3f} {mae(d['blend']):8.3f} {c:18.3f}")
    out_rows.append(("kt_lead", L, n, mae(d["persist"]), mae(d["nwp"]), mae(d["adv"]), mae(d["blend"]), c))
print(f"sun-ray diagnostic corr(kray-persist, tgt(T+2)-persist) = {pear([a for a,_ in ray_pairs],[b for _,b in ray_pairs]):.3f}  n={len(ray_pairs)}")

# ---------- Part 2: end-to-end nowcast at cutoffs ----------
print("\n=== Nowcast daily-kWh MAE (variants) ===")
print(f"{'cutoff':>6} {'baseline':>9} {'b0':>8} {'adv':>8} {'blend50':>8} {'biasXadv':>8} {'days':>4}")
for T in range(10, 16):
    eb, e1, e2, e3, e4, n = [], [], [], [], [], 0
    for date in usable:
        act = days[date]["actual_energy_kwh"]
        pred_day = days[date]["predictions"]["pvlib_irradiance_custom"]
        gti_h = {hh: (hind[date].get(hh) or {}).get("gti") or 0.0 for hh in range(24)}
        gsum_all = sum(gti_h.values()); 
        if gsum_all <= 0: continue
        sof = sum(t[0] for (dd, hh), t in hourly_tel.items() if dd == date and hh < T and t[1] >= 45)
        base = sof + pred_day * sum(v for h, v in gti_h.items() if h >= T) / gsum_all
        sw_sat_w = sum((sat.get((date, h)) or {}).get("sw") or 0.0 for h in range(T - 2, T))
        sw_fc_w = sum((hind[date].get(h) or {}).get("ghi") or 0.0 for h in range(T - 2, T))
        clr_w = sum((sat.get((date, h)) or {}).get("clear") or 0.0 for h in range(T - 2, T))
        r_b0 = max(0.3, min(1.3, sw_sat_w / sw_fc_w)) if sw_fc_w > 30 and clr_w > 100 else 1.0
        persist = kt_recent("site", Tdt(date, T), 45)
        w = wind.get((date, T))
        dec = 4.0
        p1 = p2 = p3 = p4 = sof
        for h in range(T, 24):
            share = gti_h[h] / gsum_all
            wm = max(0.0, 1.0 - ((h + 1 - T) / dec))
            lead = h - T
            r2 = r_adv = 1.0
            if lead <= 4 and w and persist and persist > 0.05 and w[0] > 2:
                dist = max(8.0, min(50.0, w[0] * max(1, lead)))
                adv = ring_kt(date, Tdt(date, T), w[1], dist)
                if adv is not None:
                    r_adv = max(0.5, min(1.5, adv / persist))
                    r2 = r_adv if adv / persist != 1.0 else r_b0
            r1 = r_b0
            r3 = 0.5 * (r1 + r2)
            # V4: multiplicative: model-bias ratio x advection trend (trend=1 when unavailable)
            r4 = max(0.3, min(1.5, r_b0 * r_adv))
            p1 += pred_day * share * (1 + (r1 - 1) * wm)
            p2 += pred_day * share * (1 + (r2 - 1) * wm)
            p3 += pred_day * share * (1 + (r3 - 1) * wm)
            p4 += pred_day * share * (1 + (r4 - 1) * wm)
        eb.append(abs(act - base)); e1.append(abs(act - p1)); e2.append(abs(act - p2)); e3.append(abs(act - p3)); e4.append(abs(act - p4)); n += 1
    if eb:
        print(f"{T:02d}:00 {mae(eb):9.3f} {mae(e1):8.3f} {mae(e2):8.3f} {mae(e3):8.3f} {mae(e4):8.3f} {n:4d}")
        out_rows.append(("nowcast", T, n, mae(eb), mae(e1), mae(e2), mae(e3), mae(e4)))

with open(f"{WS}/phase1_results.csv", "w", newline="") as f:
    wcsv = csv.writer(f)
    wcsv.writerow(["kind", "key", "n", "col1", "col2", "col3", "col4", "col5"])
    # kt_lead rows: col1=persist col2=nwp col3=adv col4=blend col5=corr(adv-p,tgt-p)
    # nowcast rows: col1=baseline col2=b0 col3=adv col4=blend50 col5=biasXadv
    wcsv.writerows(out_rows)
print("\nsaved phase1_results.csv")
