#!/usr/bin/env python3
"""Ingest daily actual PV production from a Sigen station-export CSV into a
running solar-hub installation via POST /api/real_data (upsert by date).

Usage:
    python ingest_actuals.py station_export.csv \
        --api https://192.0.2.1 \
        --notes "Sigen app station export"

Options:
    --kwh-col     column holding daily kWh (default: 'Solar Production Energy (kWh)')
    --date-col    column holding YYYY-MM-DD dates (default: 'Date')
    --max-date    skip days after this date (e.g. partial current day)
    --dry-run     print planned requests without sending
"""
import argparse
import csv
import json
import re
import sys
import time
import urllib.error
import urllib.request

DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def post_json(url: str, payload: dict, timeout: int = 20, retries: int = 3) -> dict:
    data = json.dumps(payload).encode()
    last_err: Exception | None = None
    for attempt in range(retries):
        try:
            req = urllib.request.Request(
                url, data=data, headers={"Content-Type": "application/json"}, method="POST"
            )
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                return json.loads(resp.read().decode())
        except (urllib.error.URLError, urllib.error.HTTPError, TimeoutError, OSError) as e:
            last_err = e
            if attempt < retries - 1:
                time.sleep(2 * (attempt + 1))
    raise RuntimeError(f"POST {url} failed after {retries} attempts: {last_err}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("csv_file")
    ap.add_argument("--api", default="https://192.0.2.1")
    ap.add_argument("--date-col", default="Date")
    ap.add_argument("--kwh-col", default="Solar Production Energy (kWh)")
    ap.add_argument("--notes", default="Sigen app station export")
    ap.add_argument("--max-date", default=None, help="skip dates after YYYY-MM-DD")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    with open(args.csv_file, newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        print("csv empty", file=sys.stderr)
        return 1
    for col in (args.date_col, args.kwh_col):
        if col not in rows[0]:
            print(f"column '{col}' not found; have: {list(rows[0])}", file=sys.stderr)
            return 1

    ok = skipped = failed = 0
    for row in rows:
        date = (row.get(args.date_col) or "").strip()
        raw_kwh = (row.get(args.kwh_col) or "").strip()
        if not DATE_RE.match(date):
            skipped += 1
            continue
        if args.max_date and date > args.max_date:
            print(f"skip {date} (after --max-date {args.max_date})")
            skipped += 1
            continue
        try:
            kwh = float(raw_kwh)
        except ValueError:
            print(f"skip {date}: non-numeric kWh {raw_kwh!r}")
            skipped += 1
            continue

        payload = {"date": date, "actual_energy_kwh": round(kwh, 2), "notes": args.notes}
        if args.dry_run:
            print(f"DRY  {payload}")
            ok += 1
            continue
        try:
            res = post_json(f"{args.api.rstrip('/')}/api/real_data", payload)
            print(f"ok   {date} -> {res.get('actual_energy_kwh')} kWh ({res.get('status')})")
            ok += 1
        except RuntimeError as e:
            print(f"FAIL {date}: {e}", file=sys.stderr)
            failed += 1
        time.sleep(0.2)

    print(f"\ndone: {ok} ingested, {skipped} skipped, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())