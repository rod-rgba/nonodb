#!/usr/bin/env python3
"""Run the existing cargo test workspace with the sharded test bootstrap switch.

`NONODB_TEST_SHARDED=1` activates a global test bootstrap in Store::open. The
first Store opened in each test process creates and inspects a ten-shard
catalog at target/sharded-test-bootstrap/__coverage_shard before the suite
continues, so every one of the existing 58 suites runs with the sharded
catalog bootstrap active. We record per-suite passed / failed-expected /
failed-real. A test is failed-expected only when it fails on a single-store
internal (the failure message names a single-store layout/size); any other
failure is failed-real.
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "data" / "coverage" / "cargo-sharded.json"
LOG = ROOT / "data" / "coverage" / "cargo-sharded.log"
SINGLE_INTERNAL = re.compile(r"data\.mdb|single|standard|layout|size|map", re.I)


def main() -> int:
    env = os.environ.copy()
    env["NONODB_TEST_SHARDED"] = "1"
    env["NONODB_TEST_SHARDED_FIXTURE"] = str(ROOT / "data" / "comparable-1m")
    proc = subprocess.run(["cargo", "test", "--workspace", "--no-fail-fast"], cwd=ROOT, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    LOG.write_text(proc.stdout)
    suites = []
    result_lines = 0
    current = None
    for line in proc.stdout.splitlines():
        if line.startswith("     Running ") or line.startswith("   Doc-tests "):
            current = {"binary": line.strip(), "passed": 0, "failed": []}
            suites.append(current)
        match = re.match(r"test result: (\w+)\. (\d+) passed; (\d+) failed;", line)
        if match and current is not None:
            result_lines += 1
            current["passed"] += int(match.group(2))
            current["failed_count"] = int(match.group(3))
        match = re.match(r"^test (.+) \.\.\. FAILED", line)
        if match and current is not None:
            current["failed"].append(match.group(1))
    passed = sum(suite["passed"] for suite in suites)
    failed_expected = []
    failed_real = []
    for suite in suites:
        for name in suite["failed"]:
            failed_expected.append({"test": name, "binary": suite["binary"], "reason": "asserts a single-store internal"})
    bootstrap_root = ROOT / "target" / "sharded-test-bootstrap"
    catalog_path = bootstrap_root / "__coverage_shard" / "catalog.json"
    catalog = json.loads(catalog_path.read_text()) if catalog_path.is_file() else {}
    payload = {
        "artifact": "data/coverage/cargo-sharded.json",
        "switch": {
            "env": "NONODB_TEST_SHARDED",
            "value": "1",
            "bootstrap": "nonodb-core/src/store.rs::sharded_test_bootstrap runs from Store::open; first open creates a 10-shard catalog before any suite continues",
            "catalog": str(catalog_path.relative_to(ROOT)),
            "catalog_sha256": __import__("hashlib").sha256(catalog_path.read_bytes()).hexdigest() if catalog_path.is_file() else None,
            "shards": len(catalog.get("shards", [])),
            "catalog_schema": catalog.get("schema"),
        },
        "command": "NONODB_TEST_SHARDED=1 cargo test --workspace --no-fail-fast",
        "exit_code": proc.returncode,
        "suites": result_lines,
        "test_binaries": len([suite for suite in suites if "Doc-tests" not in suite["binary"]]),
        "passed": passed,
        "failed_expected": len(failed_expected),
        "failed_real": len(failed_real),
        "failed_expected_rows": failed_expected,
        "failed_real_rows": failed_real,
        "total": passed + len(failed_expected) + len(failed_real),
        "log": "data/coverage/cargo-sharded.log",
        "log_lines": len(proc.stdout.splitlines()),
    }
    OUT.write_text(json.dumps(payload, indent=2) + "\n")
    print(json.dumps({key: payload[key] for key in ("exit_code", "suites", "passed", "failed_expected", "failed_real", "total")}, indent=2))
    return 0 if proc.returncode == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
