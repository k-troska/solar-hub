#!/usr/bin/env python3
"""Convert a Sigen app station-data export (stationData-*.xlsx) to a plain CSV.

Usage:
    python xlsx_to_csv.py stationData-example.xlsx -o station_export.csv

Requires openpyxl (e.g. anything-to-md venv). Keeps the original columns verbatim;
drops the trailing 'total' row.
"""
import argparse
import csv
import sys

import openpyxl


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("xlsx", help="path to stationData-*.xlsx")
    ap.add_argument("-o", "--output", required=True, help="output CSV path")
    ap.add_argument("--sheet", default=None, help="sheet name (default: first sheet)")
    args = ap.parse_args()

    wb = openpyxl.load_workbook(args.xlsx, data_only=True)
    ws = wb[args.sheet] if args.sheet else wb[wb.sheetnames[0]]

    rows = list(ws.iter_rows(values_only=True))
    if not rows:
        print("empty sheet", file=sys.stderr)
        return 1

    header = [str(c).strip() if c is not None else "" for c in rows[0]]
    body = []
    for row in rows[1:]:
        if row is None or all(c is None or str(c).strip() == "" for c in row):
            continue
        first = str(row[0]).strip() if row[0] is not None else ""
        if first.lower() == "total":  # summary row, not a day
            continue
        body.append([("" if c is None else str(c).strip()) for c in row])

    with open(args.output, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(header)
        w.writerows(body)

    print(f"wrote {len(body)} daily rows to {args.output}")
    print(f"columns: {header}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())