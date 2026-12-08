#!/usr/bin/env python3
"""Combine the separately-run 1M and 100M tier-A artifacts into one table."""
from __future__ import annotations
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
A = json.loads((ROOT / "data/coverage/measurements-1m.json").read_text())
B = json.loads((ROOT / "data/coverage/measurements-100m.json").read_text())
table = []
for name, one in A["sizes"]["1m"]["operations"].items():
    hundred = B["sizes"]["100m"]["operations"][name]
    budget = min(one["budget"], hundred["budget"])
    if one.get("p50_ms") is None or hundred.get("p50_ms") is None:
        table.append({"op": name, "tier": "A", "1m_p50_ms": one.get("p50_ms"), "1m_p95_ms": one.get("p95_ms"), "100m_p50_ms": hundred.get("p50_ms"), "100m_p95_ms": hundred.get("p95_ms"), "ratio": None, "budget": budget, "verdict": "FAIL", "reason": hundred.get("error") or one.get("error")})
        continue
    ratio = round(hundred["p50_ms"] / max(one["p50_ms"], 0.001), 3)
    table.append({"op": name, "tier": "A", "1m_p50_ms": one["p50_ms"], "1m_p95_ms": one["p95_ms"], "100m_p50_ms": hundred["p50_ms"], "100m_p95_ms": hundred["p95_ms"], "ratio": ratio, "budget": budget, "verdict": "PASS" if ratio <= budget else "FAIL"})
payload = {"artifact": "data/coverage/measurements.json", "tier": "A", "shape": A["shape"], "sizes": {"1m": A["sizes"]["1m"], "100m": B["sizes"]["100m"]}, "table": table, "over_budget": sum(1 for row in table if row["verdict"] == "FAIL")}
(ROOT / "data/coverage/measurements.json").write_text(json.dumps(payload, indent=2) + "\n")
print(json.dumps(table, indent=2))
