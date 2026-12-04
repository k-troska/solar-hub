#!/usr/bin/env python3
"""Mock solar-hub frontend server for visual UI development and testing.

Serves `frontend/` statically and mocks the /api endpoints that app.js calls,
so dashboard changes can be verified in a browser without a live inverter,
database, or deployed container.

Usage:
    python3 tools/frontend_mock_server.py [--mode happy|final|null|dark] [--port 8765]

Modes (shape of the /api/nowcast response):
    happy  mid-day estimate: observed + forecast remainder (badge: live)
    final  after sunset: observed == total (badge: final, "day complete")
    null   degraded: nowcast_kwh null + reason string (badge: n/a)
    dark   winter/night edge case: zero forecast, zero observed

Payloads contain no site data, coordinates, or private IPs (RFC 5737
documentation IPs only), so this file is safe to commit to the public repo.
"""
import argparse
import json
import os
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FRONTEND_DIR = os.path.join(REPO_ROOT, "frontend")

BASE = {
    "algorithm": "pvlib_irradiance_custom",
    "daily_forecast_kwh": {
        "forecast_solar": 2.6,
        "pvlib_irradiance": 2.04,
        "pvlib_irradiance_custom": 2.16,
        "simple_cloud": 0.0,
    },
    "date": "2026-12-04",
    "gti_day_kwhm2": 0.359,
    "hourly": None,
    "method": "observed_plus_forecast_gti_shape",
    "observed_samples": 742,
    "timezone": "Europe/Warsaw",
}

MODES = {
    "happy": {
        **BASE,
        "as_of": "2026-12-04T13:05:00+01:00",
        "gti_elapsed_kwhm2": 0.121,
        "gti_remaining_kwhm2": 0.238,
        "nowcast_kwh": 1.97,
        "observed_kwh": 0.54,
        "reason": None,
    },
    "final": {
        **BASE,
        "as_of": "2026-12-04T16:45:00+01:00",
        "gti_elapsed_kwhm2": 0.359,
        "gti_remaining_kwhm2": 0.0,
        "nowcast_kwh": 2.16,
        "observed_kwh": 2.16,
        "observed_samples": 1232,
        "reason": None,
    },
    "null": {
        **BASE,
        "as_of": "2026-12-04T22:04:26+01:00",
        "daily_forecast_kwh": {},
        "gti_elapsed_kwhm2": 0.359,
        "gti_remaining_kwhm2": 0.0,
        "nowcast_kwh": None,
        "observed_kwh": 0.535,
        "observed_samples": 1232,
        "reason": "no daily forecast available for the requested calculator",
    },
    "dark": {
        **BASE,
        "as_of": "2026-12-04T08:00:00+01:00",
        "daily_forecast_kwh": {k: 0.0 for k in BASE["daily_forecast_kwh"]},
        "gti_day_kwhm2": 0.0,
        "gti_elapsed_kwhm2": 0.0,
        "gti_remaining_kwhm2": 0.0,
        "nowcast_kwh": 0.0,
        "observed_kwh": 0.0,
        "observed_samples": 12,
        "reason": None,
    },
}


def make_handler(mode: str):
    class Handler(SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=FRONTEND_DIR, **kwargs)

        def _json(self, obj, code=200):
            body = json.dumps(obj).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            path = self.path.split("?", 1)[0]
            if path == "/api/nowcast":
                return self._json(MODES[mode])
            if path == "/api/health":
                return self._json({
                    "database_backend": "sqlite",
                    "database_connected": True,
                    "ok": True,
                    "service": "solar-hub",
                    "sigen": {
                        "allow_dangerous_writes": False,
                        "allow_writes": False,
                        "enabled": True,
                        "host": "192.0.2.10",
                        "port": 502,
                        "status": "online",
                    },
                    "version": "dev-mock",
                })
            if path == "/api/sigen/telemetry":
                return self._json({})
            if path == "/api/sigen/alarms":
                return self._json({"has_alarms": False})
            if path == "/api/report":
                return self._json({"summary": {}, "days": []})
            return super().do_GET()

        def log_message(self, format, *args):
            pass

    return Handler


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mode", choices=sorted(MODES), default="happy")
    ap.add_argument("--port", type=int, default=8765)
    args = ap.parse_args()
    srv = ThreadingHTTPServer(("127.0.0.1", args.port), make_handler(args.mode))
    print(f"mock solar-hub frontend ({args.mode}) on http://127.0.0.1:{args.port}")
    srv.serve_forever()


if __name__ == "__main__":
    main()