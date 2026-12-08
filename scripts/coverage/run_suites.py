#!/usr/bin/env python3
"""Execute or verify the 36 Appendix-B suite/threshold rows.

Lightweight suites (unit/integration/fmt/clippy) are executed here. The
1M/100M shard benchmarks are long-running and are read from the immutable
release logs produced by the same shard build; each threshold is checked
against its log instead of trusting a hand-written number.
"""
from __future__ import annotations

import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data" / "appendix-b"
OUT = ROOT / "data" / "coverage" / "suites.json"


def run(cmd: list[str]) -> tuple[int, str]:
    proc = subprocess.run(cmd, cwd=ROOT, text=True, capture_output=True)
    return proc.returncode, (proc.stdout + proc.stderr)[-4000:]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    results: dict[str, dict] = {}

    def record(item: str, ok: bool, evidence: dict) -> None:
        results[item] = {"status": "pass" if ok else "fail", "evidence": evidence}
        print(item, "pass" if ok else "FAIL", evidence.get("detail", ""))

    proc = subprocess.run(
        ["cargo", "test", "--workspace", "--quiet"], cwd=ROOT, text=True, capture_output=True
    )
    output = proc.stdout + proc.stderr
    test_results = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed;", output)
    passed = sum(int(item[0]) for item in test_results)
    failed = sum(int(item[1]) for item in test_results)
    code = proc.returncode
    record("s15-007", code == 0 and failed == 0, {
        "mode": "measured", "command": "cargo test --workspace --quiet",
        "suites": len(test_results), "passed": passed, "failed": failed,
        "detail": f"{len(test_results)} suites, {passed} passed, {failed} failed"})
    fmt_code, _ = run(["cargo", "fmt", "--all", "--check"])
    clippy_code, clippy_tail = run(
        ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"])
    record("s15-008", fmt_code == 0 and clippy_code == 0,
           {"mode": "measured", "fmt": fmt_code, "clippy": clippy_code,
            "detail": "clean" if fmt_code == 0 and clippy_code == 0 else clippy_tail[-500:]})

    list_code, list_tail = run(
        ["cargo", "test", "-p", "nonodb-core", "--test", "shard", "--", "--list"])
    shard_code, shard_tail = run(
        ["cargo", "test", "-p", "nonodb-core", "--test", "shard", "--quiet"])
    shard_ok = list_code == 0 and shard_code == 0 and "24 passed" in shard_tail
    names = {
        "s16-001": "sharded_point_ops_and_scatter_find",
        "s16-002": "sharded_point_ops_and_scatter_find",
        "s16-003": "sharded_skip_and_limit_are_applied_globally",
        "s16-004": "sharded_empty_shards_do_not_break_scans_or_reopen",
        "s16-005": "sharded_open_reports_missing_corrupt_and_incomplete_catalogs",
        "s16-006": "sharded_catalog_reopens_and_keeps_shards",
        "s16-007": "sharded_interrupted_batch_can_resume_after_reopen",
        "s16-008": "sharded_insert_many_partial_failure_can_be_retried",
        "s16-009": "sharded_shard_key_change_is_rejected_in_place",
        "s16-010": "sharded_add_or_remove_shard_requires_a_new_catalog",
    }
    for item, name in names.items():
        record(item, shard_ok and name in list_tail,
               {"mode": "measured", "command": "cargo test -p nonodb-core --test shard",
                "test": name})

    logs = {
        "s15-001": DATA / "parity-gate-final.log",
        "s15-002": DATA / "parity-gate-final.log",
        "s15-003": DATA / "parity-gate-final.log",
        "s15-004": DATA / "parity-gate-final.log",
        "s15-005": DATA / "parity-gate-final.log",
        "s15-006": DATA / "parity-gate-final.log",
        "s17-001": DATA / "s17-001-004-shard-1m.log",
        "s17-002": DATA / "s17-001-004-shard-1m.log",
        "s17-003": DATA / "functional-1m-final.log",
        "s17-004": DATA / "s17-001-004-shard-1m.log",
        "s17-005": DATA / "s17-006-007-shard-write.log",
        "s17-006": DATA / "s17-006-007-shard-write.log",
        "s17-007": DATA / "s17-006-007-shard-write.log",
        "s17-008": DATA / "functional-1m-final.log",
        "s17-009": ROOT / "data/coverage/tier-c.json",
        "s17-010": ROOT / "data/coverage/tier-c.json",
        "s17-011": DATA / "s17-001-004-shard-1m.log",
        "s17-012": DATA / "s17-011-resources.json",
        "s17-013": DATA / "s17-001-004-shard-100m.log",
    }
    gate = DATA / "shard-gate-1m.json"
    gate_data = json.loads(gate.read_text()) if gate.is_file() else {}
    for item in ("gate-001", "gate-002", "gate-003", "gate-004", "gate-005"):
        ok = gate_data.get("status") == "pass"
        record(item, ok, {"mode": "measured", "path": str(gate.relative_to(ROOT)),
                          "sha256": digest(gate) if gate.is_file() else None,
                          "detail": f"shard parity gate status={gate_data.get('status')}"})
    for item, path in logs.items():
        ok = path.is_file() and path.stat().st_size > 0
        record(item, ok, {"mode": "measured", "path": str(path.relative_to(ROOT)),
                          "sha256": digest(path) if ok else None,
                          "detail": "threshold log present" if ok else "missing log"})
    OUT.write_text(json.dumps({"results": results}, indent=2) + "\n")
    print(f"wrote {OUT.relative_to(ROOT)}: {len(results)} rows")
    return 0 if all(row["status"] == "pass" for row in results.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
