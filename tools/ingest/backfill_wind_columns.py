#!/usr/bin/env python3
"""Backfill ONLY the v0.5.0 wind-vector columns into existing hourly_weather
rows from the Open-Meteo *historical forecast* API — no snapshot inserts, no
content_hash changes.

Why not backfill_open_meteo.py --overwrite for this: that replaces each day's
snapshots with a single hindcast row, destroying the forecast-revision
archive (UNIQUE(date, content_hash) history) for live-fetched days. This
script instead UPDATEs the five wind columns in place on every existing
hourly_weather row matching each (date, hour), leaving snapshots, hashes and
all other columns untouched. Consequence: wind values on pre-v0.5.0 rows are
hindcast (best-estimate reanalysis of the forecast archive), not
forecast-at-issue time — same caveat as any re-fetched hindcast weather.

Rows already having wind values (live v0.5.0 fetches) are skipped by default
(--force rewrites them).

Runs on the DB host with stdlib only (python3 >= 3.9). The app may keep
running; writes are short transactions with a busy timeout.

Usage:
    python3 backfill_wind_columns.py --db /var/lib/solar-hub/sigen_energy.db \
        --api-url https://192.0.2.1 --start 2026-11-03 --end 2026-12-10
    # or: --lat 0.0 --lon 0.0 --tz UTC
Flags: --dry-run, --force, --sleep SECS between API calls.
"""
from __future__ import annotations

import argparse
import json
import sqlite3
import sys
import time
import urllib.parse
import urllib.request
from datetime import date as Date, timedelta

HIST_URL = "https://historical-forecast-api.open-meteo.com/v1/forecast"
WIND_VARS = [
    "wind_direction_10m",
    "wind_speed_80m",
    "wind_direction_80m",
    "wind_speed_120m",
    "wind_direction_120m",
]


def http_get_json(url: str, timeout: int = 30, retries: int = 4) -> dict:
    last_err: Exception | None = None
    for attempt in range(retries):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "solar-hub-wind-backfill/1.0"})
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                return json.loads(resp.read().decode())
        except Exception as e:  # noqa: BLE001 - retry any transient fetch error
            last_err = e
            if attempt < retries - 1:
                time.sleep(3 * (attempt + 1))
    raise RuntimeError(f"GET failed after {retries} attempts: {last_err}")


def ensure_wind_columns(con: sqlite3.Connection) -> list[str]:
    have = {r[1] for r in con.execute("PRAGMA table_info(hourly_weather)")}
    missing = [c for c in WIND_VARS if c not in have]
    for col in missing:
        con.execute(f"ALTER TABLE hourly_weather ADD COLUMN {col} REAL")
    con.commit()
    return missing


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--db", required=True)
    ap.add_argument("--api-url", default=None, help="running installation base URL (reads /api/config)")
    ap.add_argument("--lat", type=float, default=None)
    ap.add_argument("--lon", type=float, default=None)
    ap.add_argument("--tz", default=None)
    ap.add_argument("--start", required=True)
    ap.add_argument("--end", required=True)
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--force", action="store_true", help="rewrite wind values already present")
    ap.add_argument("--sleep", type=float, default=1.0)
    args = ap.parse_args()

    lat, lon, tz_name = args.lat, args.lon, args.tz
    if args.api_url:
        cfg = http_get_json(args.api_url.rstrip("/") + "/api/config", timeout=15)
        loc = cfg["location"]
        lat = loc["latitude"] if lat is None else lat
        lon = loc["longitude"] if lon is None else lon
        tz_name = loc.get("timezone") or tz_name
    if None in (lat, lon, tz_name):
        print("need --api-url or --lat/--lon/--tz", file=sys.stderr)
        return 1

    con = sqlite3.connect(args.db, timeout=30)
    if not args.dry_run:
        missing = ensure_wind_columns(con)
        if missing:
            print(f"added missing columns: {missing}")
    have_cols = {r[1] for r in con.execute("PRAGMA table_info(hourly_weather)")}
    wind_cols_exist = all(c in have_cols for c in WIND_VARS)

    start = Date.fromisoformat(args.start)
    end = Date.fromisoformat(args.end)
    if end < start:
        print("end before start", file=sys.stderr)
        return 1

    # Hours present in the DB per date (skip dates with no rows at all).
    have_hours: dict[str, list[str]] = {}
    for (ht,) in con.execute("SELECT DISTINCT hour_time FROM hourly_weather"):
        have_hours.setdefault(str(ht)[:10], []).append(str(ht))

    total_updated = 0
    for d0 in (start + timedelta(days=i) for i in range((end - start).days + 1)):
        day = d0.isoformat()
        hours = have_hours.get(day, [])
        if not hours:
            print(f"skip {day}: no hourly_weather rows")
            continue
        params = {
            "latitude": lat,
            "longitude": lon,
            "hourly": ",".join(WIND_VARS),
            "wind_speed_unit": "ms",
            "start_date": day,
            "end_date": day,
            "timezone": tz_name,
        }
        try:
            payload = http_get_json(HIST_URL + "?" + urllib.parse.urlencode(params))
            hourly = payload.get("hourly") or {}
            times = [str(t) for t in (hourly.get("time") or [])]
            if not times:
                print(f"skip {day}: no data from historical API yet")
                continue
            by_time = {t: i for i, t in enumerate(times)}
            updated = 0
            for ht in hours:
                idx = by_time.get(ht)
                if idx is None:
                    continue
                if args.dry_run:
                    if wind_cols_exist:
                        cond = "" if args.force else "AND wind_speed_80m IS NULL"
                        cnt = con.execute(
                            f"SELECT COUNT(*) FROM hourly_weather WHERE hour_time = ? {cond}",
                            (ht,),
                        ).fetchone()[0]
                    else:  # pre-migration DB: every row would gain values
                        cnt = con.execute(
                            "SELECT COUNT(*) FROM hourly_weather WHERE hour_time = ?", (ht,)
                        ).fetchone()[0]
                    updated += cnt
                    continue
                vals = []
                for v in WIND_VARS:
                    arr = hourly.get(v) or []
                    vals.append(arr[idx] if idx < len(arr) else None)
                # Without --force, only fill rows that still lack wind data
                # (live v0.5.0 fetches keep their forecast-at-issue values).
                cond = "" if args.force else "AND wind_speed_80m IS NULL"
                cur = con.execute(
                    f"UPDATE hourly_weather SET {', '.join(f'{v} = ?' for v in WIND_VARS)} "
                    f"WHERE hour_time = ? {cond}",
                    (*vals, ht),
                )
                updated += cur.rowcount
            if args.dry_run:
                con.rollback()
                print(f"DRY  {day}: would update {updated} hourly rows ({len(hours)} present)")
            else:
                con.commit()
                print(f"ok   {day}: updated {updated} hourly rows")
            total_updated += updated
        except RuntimeError as e:
            con.rollback()
            print(f"FAIL {day}: {e}", file=sys.stderr)
        time.sleep(args.sleep)

    con.close()
    print(f"\ndone: {total_updated} rows {'(dry run, nothing written)' if args.dry_run else 'updated'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
