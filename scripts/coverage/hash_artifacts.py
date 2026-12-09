#!/usr/bin/env python3
"""Write data/coverage/SHA256SUMS over every committed coverage artifact."""
from __future__ import annotations

import hashlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FILES = [
    "data/golden/appendix-b-single.json",
    "data/golden/appendix-b-single.pre-correction.json",
    "data/golden/appendix-b-single.verdicts.json",
    "data/golden/harness-baseline.json",
    "data/golden/harness-live-oracle.json",
    "data/comparable-1m/manifest.json",
    "data/fixtures/comparable-1m-root.clean",
    "data/coverage/enumeration.json",
    "data/coverage/inventory.json",
    "data/coverage/before.json",
    "data/coverage/after.json",
    "data/coverage/after-harness.json",
    "data/coverage/measurements.json",
    "data/coverage/measure-wire.json",
    "data/coverage/tier-b.json",
    "data/coverage/tier-b-1m.json",
    "data/coverage/gap-measurements.json",
    "data/coverage/gap-100m.json",
    "data/coverage/gap-100m-writes.json",
    "data/coverage/gap-1m-final.json",
    "data/coverage/gap-100m-final.json",
    "data/coverage/new-op-measurements-current.json",
    "data/coverage/after-a.json",
    "data/coverage/after-b.json",
    "data/coverage/after-harness-a.json",
    "data/coverage/after-harness-b.json",
    "data/appendix-b/s17-006-multi-100m-current.json",
    "data/appendix-b/s17-006-multi-100m-current.log",
    "data/coverage/row-timings.json",
    "data/coverage/classification-reconciliation.json",
    "data/coverage/per-query.json",
    "data/coverage/per-query.md",
    "data/coverage/suites-a.json",
    "data/coverage/suites-b.json",
    "data/coverage/workspace-test-a.log",
    "data/coverage/workspace-test-b.log",
    "data/coverage/tier-c.json",
    "data/coverage/golden-live.verify.json",
    "data/coverage/recon.md",
    "data/coverage/report.md",
    "data/coverage/golden-live.json",
    "data/coverage/replication/REPORT.md",
    "data/coverage/replication/acceptance.json",
    "data/coverage/replication/timing.json",
    "data/coverage/replication/lag-before.json",
    "data/coverage/replication/promotion.json",
    "data/coverage/replication/prune.json",
    "data/coverage/replication/resync.json",
    "data/coverage/replication/comparable-1m-sync.json",
    "data/coverage/replication/lookup-sharded-1m-sync.json",
    "data/coverage/replication/shard-perf-write-status-100m.json",
    "data/coverage/regression-gate.json",
    "data/coverage/replication/drill-100m.json",
    "data/coverage/replication/drill-1m.json",
    "data/coverage/replication/cursor-100m.json",
    "data/coverage/replication/cursor-aggregate.json",
    "data/appendix-b/s17-011-resources-100m.json",
    "data/appendix-b/parity-gate-summary.md",
    "data/coverage/cargo-shard-tests.log",
    "data/coverage/replication/failover-100m.json",
    "data/coverage/replication/failover-1m.json",
    "data/coverage/merge_suites.py",
    "data/coverage/harness-repeat.json",
    "data/coverage/replication/cursor-100m.log",
    "data/coverage/shard-tests-current.log",
    "data/appendix-b/s17-006-multi-1m-current.log",
    "data/appendix-b/s17-006-multi-1m-current.json",
    "data/appendix-b/s17-current-run.log",
    "data/appendix-b/s17-current.json",
    "data/coverage/new-op-measurements.json",
    "data/coverage/new-op-measurements.log",
]
lines = []
for name in FILES:
    path = ROOT / name
    if path.is_file():
        lines.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {name}\n")
(ROOT / "data/coverage/SHA256SUMS").write_text("".join(lines))
print(f"{len(lines)} files -> data/coverage/SHA256SUMS")
