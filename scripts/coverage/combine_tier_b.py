#!/usr/bin/env python3
from __future__ import annotations
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
one = json.loads((ROOT / "data/coverage/tier-b-1m.json").read_text())
hundred = json.loads((ROOT / "data/coverage/tier-b-100m.json").read_text())
names = one["named_scaling_sensitive"]
table = []
for name in names:
    a = one["sizes"]["1m"]["medians"][name]["median"]
    b = hundred["sizes"]["100m"]["medians"][name]["median"]
    if a is None or b is None:
        table.append({"op": name, "1m_ms": a, "100m_ms": b, "ratio": None, "budget": 3.0, "verdict": "FAIL", "owner": "T19d", "reason": "100M create_index exceeds the 300 s timeout; not measured" if b is None else "missing 1M measurement"})
        continue
    ratio = round(b / max(a, 0.001), 3)
    row = {"op": name, "1m_ms": a, "100m_ms": b, "ratio": ratio, "budget": 3.0, "verdict": "PASS" if ratio <= 3.0 else "FAIL", "owner": None if ratio <= 3.0 else "T19d"}
    if row["verdict"] == "FAIL":
        row["reason"] = f"ratio {ratio:.3f}x exceeds the 3.00x contract budget; write scaling is owned by T19d"
    table.append(row)
payload = {"artifact": "data/coverage/tier-b.json", "tier": "B", "named_scaling_sensitive": names, "archives": one["archives"], "sizes": {"1m": one["sizes"]["1m"], "100m": hundred["sizes"]["100m"]}, "table": table, "over_budget": sum(1 for row in table if row["verdict"] == "FAIL")}
(ROOT / "data/coverage/tier-b.json").write_text(json.dumps(payload, indent=2) + "\n")
print(json.dumps(table, indent=2))
