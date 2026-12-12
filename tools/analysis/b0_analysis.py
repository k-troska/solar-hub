# solar-hub forecast POC analysis script; see docs/pocs/ for methodology and results.
# Inputs dir: POC_DATA env (default .). Site coordinates: SITE_LAT/SITE_LON env - never hardcode.
import os
WS = os.environ.get("POC_DATA", ".")
import os
#!/usr/bin/env python3
"""B0 spike: does satellite-observed clear-sky index explain PV errors and
beat the current nowcast (observed + forecast GTI shape) in offline replay?

Data: telemetry_history.json, report_full.json, days/*.json, satellite_10min.json
(all under this directory). Output: printed tables + kt_daily_summary.csv +
nowcast_backtest_kt.csv.
"""
import json, csv, math
from datetime import datetime, timedelta
from zoneinfo import ZoneInfo

TZ = ZoneInfo("Europe/Warsaw")
A_FIT = 5.78  # kWh per kWh/m2 GTI (skill reference fit, winter clear-day stable)
CLEAR_MIN = 50.0  # W/m2 clear-sky GHI -> daytime gate for kt

def load_telemetry_hourly():
    tel = json.load(open(f"{WS}/telemetry_history.json"))["snapshots"]
    rows = sorted(((datetime.fromisoformat(s["recorded_at"]).astimezone(TZ),
                    float(s["pv_power_kw"] or 0.0)) for s in tel if s.get("recorded_at")),
                  key=lambda r: r[0])
    hourly = {}   # (date,hour) -> [kwh, n]
    for (t1, p1), (t2, p2) in zip(rows, rows[1:]):
        dt_h = (t2 - t1).total_seconds() / 3600.0
        if dt_h <= 0 or dt_h > 5 / 60:
            continue
        k = (t1.date().isoformat(), t1.hour)
        e = hourly.setdefault(k, [0.0, 0])
        e[0] += (p1 + p2) / 2.0 * dt_h
        e[1] += 1
    nsamples = {}
    for t, _ in rows:
        k = (t.date().isoformat(), t.hour)
        nsamples[k] = nsamples.get(k, 0) + 1
    return hourly, nsamples

def load_satellite():
    d = json.load(open(f"{WS}/satellite_10min.json"))["hourly"]
    # 10-min series grouped by (date, hour)
    agg = {}
    for i, t in enumerate(d["time"]):
        dt = datetime.fromisoformat(t)
        k = (dt.date().isoformat(), dt.hour)
        sw = d["shortwave_radiation"][i]
        cl = d["shortwave_radiation_clear_sky"][i]
        gti = d["global_tilted_irradiance"][i]
        a = agg.setdefault(k, {"sw": [], "cl": [], "gti": []})
        if sw is not None: a["sw"].append(sw)
        if cl: a["cl"].append(cl)
        if gti is not None: a["gti"].append(gti)
    out = {}
    for k, a in agg.items():
        mean = lambda x: sum(x) / len(x) if x else None
        sw, cl, gti = mean(a["sw"]), mean(a["cl"]), mean(a["gti"])
        kt = (sw / cl) if (sw is not None and cl and cl > CLEAR_MIN) else None
        out[k] = {"sw": sw, "clear": cl, "gti_sat": gti, "kt_sat": kt}
    return out

def load_hindcast():
    out = {}
    for fn in sorted(__import__("os").listdir(f"{WS}/days")):
        d = json.load(open(f"{WS}/days/{fn}"))
        date = d["date"]
        hrs = {}
        w = d.get("weather") or {}
        for h in w.get("hourly") or []:
            hh = int(h["time"][11:13])
            hrs[hh] = {"gti": h.get("global_tilted_irradiance"),
                       "ghi": h.get("shortwave_radiation")}
        out[date] = hrs
    return out

def pearson(xs, ys):
    n = len(xs)
    mx, my = sum(xs)/n, sum(ys)/n
    cov = sum((x-mx)*(y-my) for x, y in zip(xs, ys))
    vx = sum((x-mx)**2 for x in xs); vy = sum((y-my)**2 for y in ys)
    return cov / math.sqrt(vx*vy) if vx > 0 and vy > 0 else float("nan")

def main():
    hourly_tel, nsamples = load_telemetry_hourly()
    sat = load_satellite()
    hind = load_hindcast()
    rep = json.load(open(f"{WS}/report_full.json"))
    days = {d["date"]: d for d in rep["days"]}

    # usable days: full telemetry capture, actual label, pvlib prediction
    usable = []
    for date in sorted(days):
        d = days[date]
        act = d.get("actual_energy_kwh")
        pred = (d.get("predictions") or {}).get("pvlib_irradiance_custom")
        ns = sum(n for (dd, hh), n in nsamples.items() if dd == date)
        complete = ns >= 1300
        if act and pred and complete and date in hind:
            usable.append(date)
    print(f"usable days: {len(usable)}: {usable[0]}..{usable[-1]}")

    # ---- 1. correlation: satellite GTI vs hindcast GTI as hourly PV predictor
    xs_sat, xs_fc, ys = [], [], []
    for date in usable:
        for hh in range(24):
            t = hourly_tel.get((date, hh))
            s = sat.get((date, hh))
            f = hind[date].get(hh)
            if not (t and t[1] >= 45 and s and f):
                continue
            g_sat = (s["gti_sat"] or 0) / 1000.0
            g_fc = (f["gti"] or 0) / 1000.0
            if max(s["clear"] or 0, g_fc * 1000) < 5:
                continue
            xs_sat.append(g_sat); xs_fc.append(g_fc); ys.append(t[0])
    print(f"\ndaylight hours used: {len(xs_sat)}")
    print(f"corr(PV, satellite GTI) = {pearson(xs_sat, ys):.4f}")
    print(f"corr(PV, hindcast GTI)  = {pearson(xs_fc, ys):.4f}")

    # ---- 2. nowcast replay
    rows = []
    for T in range(10, 16):
        base_errs, kt_errs, per_day = [], [], []
        for date in usable:
            act = days[date]["actual_energy_kwh"]
            pred_day = days[date]["predictions"]["pvlib_irradiance_custom"]
            gti_h = {hh: (hind[date].get(hh) or {}).get("gti") or 0.0 for hh in range(24)}
            gsum_all = sum(gti_h.values())
            gsum_rem = sum(v for h, v in gti_h.items() if h >= T)
            if gsum_all <= 0:
                continue
            sof = sum(t[0] for (dd, hh), t in hourly_tel.items() if dd == date and hh < T and t[1] >= 45)
            # baseline nc_shape
            base = sof + pred_day * gsum_rem / gsum_all
            # kt ratio over the 2h window ending at cutoff (sat vs hindcast GHI)
            sw_sat_w = sum((sat.get((date, h)) or {}).get("sw") or 0.0 for h in range(T-2, T))
            sw_fc_w = sum((hind[date].get(h) or {}).get("ghi") or 0.0 for h in range(T-2, T))
            clear_w = sum((sat.get((date, h)) or {}).get("clear") or 0.0 for h in range(T-2, T))
            if sw_fc_w > 30 and clear_w > 100:  # enough signal at cutoff
                r = max(0.3, min(1.3, sw_sat_w / sw_fc_w))
                corr_applied = True
            else:
                r = 1.0; corr_applied = False
            L = 4.0
            rem = 0.0
            for h in range(T, 24):
                share = gti_h[h] / gsum_all
                w = max(0.0, 1.0 - ((h + 1 - T) / L))
                rem += share * (1.0 + (r - 1.0) * w)
            kt_pred = sof + pred_day * rem
            base_errs.append(abs(act - base)); kt_errs.append(abs(act - kt_pred))
            per_day.append((date, act, base, kt_pred, r, corr_applied))
        if base_errs:
            rows.append((T, sum(base_errs)/len(base_errs), sum(kt_errs)/len(kt_errs), len(base_errs)))
    print("\nNowcast daily-kWh MAE by cutoff hour (usable days):")
    print(f"{'cutoff':>6} {'baseline':>9} {'kt-corr':>8} {'delta':>7} {'days':>4}")
    for T, b, k, n in rows:
        print(f"{T:02d}:00 {b:9.2f} {k:8.2f} {k-b:+7.2f} {n:4d}")

    with open(f"{WS}/nowcast_backtest_kt.csv", "w", newline="") as f:
        w = csv.writer(f); w.writerow(["cutoff", "mae_baseline", "mae_kt_corrected", "days"])
        for T, b, k, n in rows: w.writerow([f"{T:02d}:00", round(b,3), round(k,3), n])

    print("\nPer-day detail at 13:00 cutoff:")
    T = 13
    for date in usable:
        act = days[date]["actual_energy_kwh"]
        pred_day = days[date]["predictions"]["pvlib_irradiance_custom"]
        gti_h = {hh: (hind[date].get(hh) or {}).get("gti") or 0.0 for hh in range(24)}
        gsum_all = sum(gti_h.values()); gsum_rem = sum(v for h, v in gti_h.items() if h >= T)
        sof = sum(t[0] for (dd, hh), t in hourly_tel.items() if dd == date and hh < T and t[1] >= 45)
        base = sof + pred_day * gsum_rem / gsum_all if gsum_all > 0 else sof
        sw_sat_w = sum((sat.get((date, h)) or {}).get("sw") or 0.0 for h in range(T-2, T))
        sw_fc_w = sum((hind[date].get(h) or {}).get("ghi") or 0.0 for h in range(T-2, T))
        clear_w = sum((sat.get((date, h)) or {}).get("clear") or 0.0 for h in range(T-2, T))
        r = max(0.3, min(1.3, sw_sat_w / sw_fc_w)) if (sw_fc_w > 30 and clear_w > 100) else 1.0
        rem = sum((gti_h[h]/gsum_all) * (1.0 + (r-1.0)*max(0.0, 1.0-((h+1-T)/4.0))) for h in range(T,24)) if gsum_all>0 else 0
        kt_pred = sof + pred_day * rem
        ktno = None
        noon = [ (sat.get((date,h)) or {}).get("kt_sat") for h in (11,12,13) ]
        noon = [x for x in noon if x is not None]
        ktno = sum(noon)/len(noon) if noon else None
        print(f"{date} act={act:5.2f} pvlib={pred_day:5.2f} base13={base:5.2f} kt13={kt_pred:5.2f} "
              f"r={r:4.2f} kt_sat(noon)={ktno if ktno is None else round(ktno,2)}")

    # ---- 3. anomaly screen: satellite clear but PV ~0
    print("\nAnomaly screen (sat kt high midday but actual < 15% of sat-implied):")
    for date in sorted(days):
        act = days[date].get("actual_energy_kwh")
        if act is None: continue
        noon = [(sat.get((date, h)) or {}).get("kt_sat") for h in (11, 12, 13)]
        noon = [x for x in noon if x is not None]
        if not noon: continue
        kt = sum(noon)/len(noon)
        implied = A_FIT * sum(((sat.get((date, h)) or {}).get("gti_sat") or 0)/1000.0 for h in range(24))
        if kt > 0.55 and implied > 1.0 and act < 0.15 * implied:
            print(f"  {date}: kt_noon={kt:.2f} sat_implied={implied:.1f} kWh actual={act:.2f}  <-- soiling/MPPT-type anomaly")

if __name__ == "__main__":
    main()
