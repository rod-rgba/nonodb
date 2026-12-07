#!/usr/bin/env python3
"""Build the T1c before/after artifact from the committed benchmark logs."""
from __future__ import annotations

import json
import re
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LINE = re.compile(r"t1c op=(?P<op>\S+) ms=(?P<ms>[0-9.]+) ok=(?P<ok>\S+)")
OPS = [
    "get_collection_metrics",
    "get_collection_columnar",
    "index_status",
    "backfill_collection_ttl",
]
BUDGETS = {op: 3.0 for op in OPS}
ABSOLUTE_LIMITS = {
    "get_collection_metrics": 200.0,
    "get_collection_columnar": 500.0,
    "index_status": 20.0,
    "backfill_collection_ttl": 50.0,
}


def read_logs(paths: list[Path]) -> dict[str, list[float]]:
    values: dict[str, list[float]] = {}
    for path in paths:
        for line in path.read_text().splitlines():
            match = LINE.search(line)
            if match:
                values.setdefault(match.group("op"), []).append(float(match.group("ms")))
    return values


def summary(values: list[float]) -> dict[str, float]:
    return {
        "median_ms": statistics.median(values),
        "min_ms": min(values),
        "max_ms": max(values),
        "runs": len(values),
    }


def main() -> int:
    one = read_logs([ROOT / f"data/t1c/t1c-1m-r{index}.log" for index in (1, 2, 3)])
    # Metrics/columnar/index_status are read-only on the frozen 100M fixture.
    hundred_read = read_logs(
        [ROOT / f"data/t1c/t1c-100m-readonly-r{index}.log" for index in (1, 2, 3)]
    )
    # Backfill opens a write transaction even for dry_run, so it uses a restore
    # of the T12a4 archive; the restore log records the archive provenance.
    hundred_write = read_logs(
        [ROOT / f"data/t1c/t1c-100m-r{index}.log" for index in (1, 2, 3)]
    )
    context_before = {
        "get_collection_metrics": {"1m_ms": 20.773, "100m_ms": 32111.150, "ratio": 1545.8},
        "get_collection_columnar": {"1m_ms": 137.953, "100m_ms": 31947.830, "ratio": 231.6},
        "index_status": {"1m_ms": 0.049, "100m_ms": 5.489, "ratio": 112.0},
        "backfill_collection_ttl": {"1m_ms": 9.080, "100m_ms": 206.608, "ratio": 22.8},
    }
    before = {
        row["op"]: row
        for row in json.loads((ROOT / "data/t1/measurement.json").read_text())["rows"]
        if row["op"] in OPS
    }
    rows = []
    for op in OPS:
        one_values = one[op]
        hundred_values = (hundred_write if op == "backfill_collection_ttl" else hundred_read)[op]
        one_stats = summary(one_values)
        hundred_stats = summary(hundred_values)
        one_ms = one_stats["median_ms"]
        hundred_ms = hundred_stats["median_ms"]
        ratio = hundred_ms / max(one_ms, 0.001)
        old = before[op]
        absolute_ok = hundred_ms < ABSOLUTE_LIMITS[op]
        ratio_ok = ratio <= BUDGETS[op]
        rows.append(
            {
                "op": op,
                "before_1m_ms": old["1m_ms"],
                "before_100m_ms": old["100m_ms"],
                "before_ratio": old["ratio"],
                "before_verdict": old["verdict"],
                "1m_ms": one_ms,
                "100m_ms": hundred_ms,
                "ratio": ratio,
                "budget": BUDGETS[op],
                "absolute_limit_ms": ABSOLUTE_LIMITS[op],
                "1m_min_ms": one_stats["min_ms"],
                "1m_max_ms": one_stats["max_ms"],
                "100m_min_ms": hundred_stats["min_ms"],
                "100m_max_ms": hundred_stats["max_ms"],
                "runs": 3,
                "verdict": "PASS" if absolute_ok and ratio_ok else "FAIL",
            }
        )
    payload = {
        "fixtures": {
            "1m": "data/lookup-sharded-1m (3 shards, read-only for metrics; writable dry_run backfill)",
            "100m_read": "data/shard-perf-write (10 shards, read-only, 100,000,045 docs)",
            "100m_write": "data/t1c/run-100m (restore of data/fixtures/shard-perf-write.clean.zst, sha256 b5d14b4232b2874f9aa03a9951a9d461f47d44cae7131e4afe64ed0459c025e6)",
            "warm": True,
        },
        "before_source": "data/t1/measurement.json (actual T1 artifact; the task context quoted an earlier T1 rerun)",
        "context_before": context_before,
        "rows": rows,
        "notes": [
            "index_status is below the 1 us timer on both sizes; the ratio uses the 1 us floor.",
            "get_collection_metrics for 1M has a cold first run (114.057 ms); the median is 3.388 ms over three runs.",
            "backfill_collection_ttl scans at most limit documents per shard and is fanned out across shards.",
        ],
    }
    out = ROOT / "data/t1c/measurement.json"
    out.write_text(json.dumps(payload, indent=2) + "\n")
    for row in rows:
        print(
            f"{row['op']:<28} before {row['before_ratio']:>10.3f}x "
            f"after {row['1m_ms']:>8.3f}/{row['100m_ms']:>8.3f} ms "
            f"{row['ratio']:>8.3f}x {row['verdict']}"
        )
    return 0 if all(row["verdict"] == "PASS" for row in rows) else 1


if __name__ == "__main__":
    raise SystemExit(main())
