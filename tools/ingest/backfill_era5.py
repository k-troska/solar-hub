#!/usr/bin/env python3
"""Backfill weather history into a solar-hub SQLite DB from the Open-Meteo
*ERA5 archive* API (reanalysis ground truth), mirroring the live pipeline
exactly - same conventions as backfill_open_meteo.py:

- same hourly variables, wind_speed_unit=ms, tilt/azimuth convention
  (om_azimuth = surface_azimuth mod 360 - 180, fetched from the running
  installation's /api/config when --api-url is given),
- same content_hash algorithm as src/db/models.rs
  compute_weather_content_hash (Rust-style round-half-away-from-zero to 4
  decimals, serde-compatible compact JSON, SHA-256 hex),
- same sunrise/sunset RFC3339 storage format,
- inserts ONLY dates missing from weather_forecasts by default; with --overwrite
  it first deletes the date's existing weather_forecasts + hourly_weather +
  pv_forecast_energy rows (fetch happens BEFORE the delete, so a failed fetch
  never leaves a hole), then re-inserts. Deduped by (date, hash) => idempotent.

When to use THIS vs backfill_open_meteo.py:
- backfill_open_meteo.py uses the *historical forecast* API (archived NWP model
  runs): the faithful "what the forecast said" input for training/calibration,
  at model resolution, short lag, window of a few years back.
- This script uses the ERA5 *archive* API (archive-api.open-meteo.com, 0.25 deg
  reanalysis, 1940 onward, ~5-day processing lag): ground-truth weather for
  dates older than the historical-forecast window, or when you explicitly want
  reanalysis instead of model hindcast.
- ERA5 specifics: precipitation_probability is returned as null (stored as
  NULL; the content hash normalizes it like the Rust pipeline does). Dates
  inside the reanalysis lag window may come back empty/null and are skipped.

Runs on the DB host with stdlib only (python3 >= 3.9). The app may keep
running; writes are short transactions with a busy timeout.

Usage:
    python3 backfill_era5.py --db /var/lib/solar-hub/sigen_energy.db \
        --api-url https://192.0.2.1 \
        --start 2024-01-01 --end 2024-01-31
    # or fully offline of the API config:
    python3 backfill_era5.py --db ... --lat 0.0 --lon 0.0 \
        --tz UTC --tilt 40 --azimuth 225 --start ... --end ...

Flags: --dry-run (fetch+hash, no writes), --overwrite (replace existing rows),
--limit N, --sleep SECS between calls.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import sqlite3
import sys
import time
import urllib.parse
import urllib.request
from datetime import date as Date, datetime, timedelta
from zoneinfo import ZoneInfo

ARCHIVE_URL = "https://archive-api.open-meteo.com/v1/archive"
HOURLY_VARS = [
    "temperature_2m",
    "precipitation_probability",
    "cloud_cover",
    "cloud_cover_low",
    "cloud_cover_mid",
    "cloud_cover_high",
    "wind_speed_10m",
    "wind_direction_10m",
    "wind_speed_80m",
    "wind_direction_80m",
    "wind_speed_120m",
    "wind_direction_120m",
    "shortwave_radiation",
    "direct_normal_irradiance",
    "diffuse_radiation",
    "global_tilted_irradiance",
]
CLOUD_INT_FIELDS = {"cloud_cover", "cloud_cover_low", "cloud_cover_mid", "cloud_cover_high"}
HASH_ROW_FIELDS = [
    "temperature_2m",
    "precipitation_probability",
    "cloud_cover",
    "cloud_cover_low",
    "cloud_cover_mid",
    "cloud_cover_high",
    "wind_speed_10m",
    "wind_direction_10m",
    "wind_speed_80m",
    "wind_direction_80m",
    "wind_speed_120m",
    "wind_direction_120m",
    "shortwave_radiation",
    "direct_normal_irradiance",
    "diffuse_radiation",
    "global_tilted_irradiance",
]
# Variables that must be non-null for a day to count as "available" in ERA5
# (guards against rows inside the reanalysis lag window).
REQUIRED_SIGNAL_FIELDS = ("shortwave_radiation", "global_tilted_irradiance")


def rust_round4(v: float) -> float:
    """Mirror Rust (v * 10000.0).round() / 10000.0 (half away from zero)."""
    scaled = v * 10000.0
    rounded = math.floor(abs(scaled) + 0.5) * (1.0 if scaled >= 0 else -1.0)
    return rounded / 10000.0


def canon_f64(v):
    return None if v is None else rust_round4(float(v))


def canon_i32(v):
    # Rust canon_i32: (v as f64 * 10000.0).round() / 10000.0 -> JSON number
    return None if v is None else rust_round4(float(int(v)))


def compute_weather_content_hash(rows: list[dict]) -> str:
    """Python port of src/db/models.rs compute_weather_content_hash."""
    ordered = sorted(rows, key=lambda r: r["time"])
    canonical = []
    for r in ordered:
        entry = [r["time"]]
        for field in HASH_ROW_FIELDS:
            v = r.get(field)
            if field in CLOUD_INT_FIELDS:
                entry.append(canon_i32(v))
            else:
                entry.append(canon_f64(v))
        canonical.append(entry)
    # serde_json compact serialization; None -> null; floats shortest-roundtrip
    payload = json.dumps(canonical, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(payload.encode()).hexdigest()


def http_get_json(url: str, timeout: int = 30, retries: int = 4) -> dict:
    last_err: Exception | None = None
    for attempt in range(retries):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "solar-hub-backfill-era5/1.0"})
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                return json.loads(resp.read().decode())
        except Exception as e:  # noqa: BLE001 - retry any transient fetch error
            last_err = e
            if attempt < retries - 1:
                time.sleep(3 * (attempt + 1))
    raise RuntimeError(f"GET failed after {retries} attempts: {last_err}")


def fetch_day(lat: float, lon: float, tz: str, tilt: float, om_azimuth: float, day: Date) -> dict:
    params = {
        "latitude": lat,
        "longitude": lon,
        "hourly": ",".join(HOURLY_VARS),
        "daily": "sunrise,sunset",
        "wind_speed_unit": "ms",
        "tilt": tilt,
        "azimuth": om_azimuth,
        "start_date": day.isoformat(),
        "end_date": day.isoformat(),
        "timezone": tz,
    }
    url = ARCHIVE_URL + "?" + urllib.parse.urlencode(params)
    return http_get_json(url)


def to_rfc3339_local(naive_iso: str, tz: ZoneInfo) -> str | None:
    """'2026-11-10T07:07' -> '2026-11-10T07:07:00+01:00' (matches chrono to_rfc3339)."""
    if not naive_iso:
        return None
    dt = datetime.fromisoformat(naive_iso)
    if dt.second or dt.microsecond:
        dt = dt.replace(microsecond=0)
    else:
        dt = dt.replace(second=0)
    return dt.replace(tzinfo=tz).isoformat()


def ensure_wind_columns(con: sqlite3.Connection) -> None:
    """Idempotently add the v0.5.0 wind-vector columns to a pre-migration DB.

    The Rust service performs the same migration at startup; this only keeps
    the script runnable against a DB whose service has not been updated yet.
    """
    have = {r[1] for r in con.execute("PRAGMA table_info(hourly_weather)")}
    for col in (
        "wind_direction_10m",
        "wind_speed_80m",
        "wind_direction_80m",
        "wind_speed_120m",
        "wind_direction_120m",
    ):
        if col not in have:
            con.execute(f"ALTER TABLE hourly_weather ADD COLUMN {col} REAL")
    con.commit()


def existing_dates(con: sqlite3.Connection) -> set[str]:
    return {r[0] for r in con.execute("SELECT DISTINCT date FROM weather_forecasts")}


def count_day_rows(con: sqlite3.Connection, day: Date) -> int:
    return con.execute(
        "SELECT COUNT(*) FROM weather_forecasts WHERE date = ?", (day.isoformat(),)
    ).fetchone()[0]


def delete_day(con: sqlite3.Connection, day: Date) -> int:
    """Remove a date's weather snapshots + dependent hourly/prediction rows."""
    ds = day.isoformat()
    cur = con.cursor()
    cur.execute(
        "DELETE FROM hourly_weather WHERE forecast_id IN "
        "(SELECT id FROM weather_forecasts WHERE date = ?)",
        (ds,),
    )
    cur.execute(
        "DELETE FROM pv_forecast_energy WHERE forecast_id IN "
        "(SELECT id FROM weather_forecasts WHERE date = ?)",
        (ds,),
    )
    n = cur.execute("DELETE FROM weather_forecasts WHERE date = ?", (ds,)).rowcount
    con.commit()
    return n


def insert_day(
    con: sqlite3.Connection,
    day: Date,
    lat: float,
    lon: float,
    sunrise: str | None,
    sunset: str | None,
    rows: list[dict],
    content_hash: str,
) -> int | None:
    cur = con.cursor()
    dup = cur.execute(
        "SELECT 1 FROM weather_forecasts WHERE date = ? AND content_hash = ?",
        (day.isoformat(), content_hash),
    ).fetchone()
    if dup:
        return None
    cur.execute(
        "INSERT INTO weather_forecasts (date, latitude, longitude, sunrise, sunset, content_hash) "
        "VALUES (?, ?, ?, ?, ?, ?)",
        (day.isoformat(), lat, lon, sunrise, sunset, content_hash),
    )
    fid = cur.lastrowid
    cur.executemany(
        "INSERT INTO hourly_weather (forecast_id, hour_time, temperature_2m, "
        "precipitation_probability, cloud_cover, cloud_cover_low, cloud_cover_mid, "
        "cloud_cover_high, wind_speed_10m, wind_direction_10m, wind_speed_80m, "
        "wind_direction_80m, wind_speed_120m, wind_direction_120m, "
        "shortwave_radiation, direct_normal_irradiance, "
        "diffuse_radiation, global_tilted_irradiance) "
        "VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
        [
            (
                fid,
                r["time"],
                r.get("temperature_2m"),
                r.get("precipitation_probability"),
                *(int(r[f]) if r.get(f) is not None else None for f in
                  ("cloud_cover", "cloud_cover_low", "cloud_cover_mid", "cloud_cover_high")),
                r.get("wind_speed_10m"),
                r.get("wind_direction_10m"),
                r.get("wind_speed_80m"),
                r.get("wind_direction_80m"),
                r.get("wind_speed_120m"),
                r.get("wind_direction_120m"),
                r.get("shortwave_radiation"),
                r.get("direct_normal_irradiance"),
                r.get("diffuse_radiation"),
                r.get("global_tilted_irradiance"),
            )
            for r in rows
        ],
    )
    con.commit()
    return fid


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--db", required=True, help="path to sigen_energy.db on the DB host")
    ap.add_argument("--api-url", default=None, help="running installation base URL (reads /api/config)")
    ap.add_argument("--lat", type=float, default=None)
    ap.add_argument("--lon", type=float, default=None)
    ap.add_argument("--tz", default=None)
    ap.add_argument("--tilt", type=float, default=None)
    ap.add_argument("--azimuth", type=float, default=None, help="compass azimuth as in config (e.g. 225)")
    ap.add_argument("--start", required=True)
    ap.add_argument("--end", required=True)
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument(
        "--overwrite",
        action="store_true",
        help="delete existing weather snapshots for the range before inserting",
    )
    ap.add_argument("--limit", type=int, default=None)
    ap.add_argument("--sleep", type=float, default=1.0, help="seconds between API calls")
    args = ap.parse_args()

    lat, lon, tz_name, tilt, azimuth = args.lat, args.lon, args.tz, args.tilt, args.azimuth
    if args.api_url:
        cfg = http_get_json(args.api_url.rstrip("/") + "/api/config", timeout=15)
        loc, pv = cfg["location"], cfg["pv_system"]
        lat = loc["latitude"] if lat is None else lat
        lon = loc["longitude"] if lon is None else lon
        tz_name = loc.get("timezone") or tz_name
        tilt = pv["surface_tilt"] if tilt is None else tilt
        azimuth = pv["surface_azimuth"] if azimuth is None else azimuth
    if None in (lat, lon, tz_name, tilt, azimuth):
        print("need --api-url or --lat/--lon/--tz/--tilt/--azimuth", file=sys.stderr)
        return 1

    # identical to src/forecast/services.rs: rem_euclid(360) - 180
    om_azimuth = (azimuth % 360.0) - 180.0
    tz = ZoneInfo(tz_name)

    start = Date.fromisoformat(args.start)
    end = Date.fromisoformat(args.end)
    if end < start:
        print("end before start", file=sys.stderr)
        return 1

    con = sqlite3.connect(args.db, timeout=30)
    if not args.dry_run:
        ensure_wind_columns(con)
    try:
        have = existing_dates(con)
    except sqlite3.OperationalError:
        have = set()  # dry-run against a not-yet-initialized DB file
    days = []
    d = start
    while d <= end:
        if args.overwrite or d.isoformat() not in have:
            days.append(d)
        d += timedelta(days=1)
    if args.limit:
        days = days[: args.limit]
    print(f"missing dates to backfill: {len(days)}"
          + (f" (limited to {args.limit})" if args.limit else ""))

    inserted = skipped = failed = 0
    for day in days:
        try:
            payload = fetch_day(lat, lon, tz_name, tilt, om_azimuth, day)
            hourly = payload.get("hourly") or {}
            times = hourly.get("time") or []
            prefix = day.isoformat()
            rows = []
            for i, t in enumerate(times):
                if not str(t).startswith(prefix):
                    continue
                row: dict = {"time": str(t)}
                for var in HOURLY_VARS:
                    arr = hourly.get(var) or []
                    v = arr[i] if i < len(arr) else None
                    row[var] = v
                rows.append(row)
            if not rows:
                print(f"skip {day}: no hourly data returned")
                skipped += 1
                continue
            # ERA5 lag guard: skip days whose radiation signals are entirely null
            signal_vals = [
                r[f] for r in rows for f in REQUIRED_SIGNAL_FIELDS if r.get(f) is not None
            ]
            if not signal_vals:
                print(f"skip {day}: ERA5 data not available yet (lag window?)")
                skipped += 1
                continue
            content_hash = compute_weather_content_hash(rows)
            daily = payload.get("daily") or {}
            sunrise = to_rfc3339_local((daily.get("sunrise") or [""])[0], tz)
            sunset = to_rfc3339_local((daily.get("sunset") or [""])[0], tz)
            if args.dry_run:
                try:
                    n_old = count_day_rows(con, day)
                except sqlite3.OperationalError:
                    n_old = 0  # dry-run against a not-yet-initialized DB file
                print(
                    f"DRY  {day}: {len(rows)} rows hash={content_hash[:16]}… "
                    f"sunrise={sunrise} stale_snapshots_to_purge={n_old}"
                )
                inserted += 1
                continue
            if args.overwrite:
                n_old = delete_day(con, day)
                if n_old:
                    print(f"     purged {n_old} stale snapshot(s) for {day}")
            fid = insert_day(con, day, lat, lon, sunrise, sunset, rows, content_hash)
            if fid is None:
                print(f"skip {day}: duplicate content already stored")
                skipped += 1
            else:
                print(f"ok   {day}: forecast_id={fid} rows={len(rows)} hash={content_hash[:16]}…")
                inserted += 1
        except RuntimeError as e:
            print(f"FAIL {day}: {e}", file=sys.stderr)
            failed += 1
        time.sleep(args.sleep)

    con.close()
    print(f"\ndone: {inserted} inserted, {skipped} skipped, {failed} failed"
          + (" (dry run)" if args.dry_run else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())