#!/usr/bin/env python3
"""Python SDK example (stdlib only) for taiwan-road-safety.

Queries the local platform API. NPA sources need no key; raw party rows
contain personal fields (sex, exact age) which this platform discards,
so prefer the platform API over direct raw downloads.
"""
import csv
import io
import json
import urllib.parse
import urllib.request

BASE = "http://127.0.0.1:8914"


def get_json(url: str):
    with urllib.request.urlopen(url, timeout=180) as r:
        return json.load(r)


def main() -> None:
    # A1 crashes in Taoyuan, motorcycle topic
    county = urllib.parse.quote("桃園市")
    view = get_json(f"{BASE}/api/view?key=a1&county={county}&topic=moto")
    print("summary:", view["summary"])
    print("top hotspots:", view["hotspots"][:3])
    print("top causes:", view["stats"]["by_cause"][:5])
    print("topics:", {k: v["accidents"] for k, v in view["topics"].items()})

    # De-identified CSV download
    with urllib.request.urlopen(f"{BASE}/api/export.csv?key=a1", timeout=180) as r:
        rows = list(csv.DictReader(io.StringIO(r.read().decode("utf-8"))))
    print("csv rows:", len(rows), rows[0] if rows else None)


if __name__ == "__main__":
    main()
