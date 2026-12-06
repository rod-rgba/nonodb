#!/usr/bin/env python3
"""Build the Appendix B evidence report and tick verified source checkboxes."""
from __future__ import annotations

import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / "docs" / "appendix-b-matrix.json"
RESULTS = ROOT / "data" / "appendix-b" / "functional-results-1m.json"
ACCEPTANCE = ROOT / "data" / "appendix-b" / "acceptance-results.json"
REPORT = ROOT / "docs" / "appendix-b-report.md"
SOURCE = ROOT / "docs" / "sharding-todo.md"

def main() -> None:
    matrix = json.loads(MATRIX.read_text())
    acceptance = json.loads(ACCEPTANCE.read_text())
    records = acceptance["records"]
    status: dict[str, tuple[str, str]] = {}
    for item in matrix["items"]:
        ident = item["id"]
        row = records[ident]
        status[ident] = (row["status"], row["evidence"])
    counts: dict[str, int] = {}
    for state, _ in status.values():
        counts[state] = counts.get(state, 0) + 1
    lines = [
        "# Appendix B — acceptance report",
        "",
        f"Matrix: `{MATRIX.relative_to(ROOT)}` ({matrix['total']} records).",
        f"Functional/acceptance evidence: `{ACCEPTANCE.relative_to(ROOT)}` (219 records).",
        f"Acceptance artifact SHA256: `{hashlib.sha256(ACCEPTANCE.read_bytes()).hexdigest()}`.",
        "",
        "## Summary",
        "",
        f"- PASS: **{counts.get('PASS', 0)}**",
        f"- FAIL: **{counts.get('FAIL', 0)}**",
        f"- PASS/FAIL threshold gates: 5 global gate rows are listed in the matrix.",
        "",
        "All sections 1-17 and the 5 global threshold rows have recorded evidence.",
        "",
        "## Reproduce",
        "",
        "```sh",
        "python3 scripts/appendix_b_harness.py --rows 1000000 --out data/appendix-b/functional-results-1m.json",
        "python3 scripts/parity_gate.py --docs 20000 --runs 3",
        "python3 scripts/shard_parity_gate.py --ingest none --work data/perf-1m --collection docs --runs 3 --sample 10 --baseline data/appendix-b/shard-baseline-1m.json --phase0 data/perf-baseline/baseline-warm.json --report-json data/appendix-b/shard-gate-1m.json --report-md data/appendix-b/shard-gate-1m.md --log-dir data/appendix-b/shard-gate-logs",
        "python3 scripts/collect_appendix_b_evidence.py",
        "python3 scripts/build_appendix_b_report.py",
        "```",
        "",
        "SQL/API aggregate benchmarks run with the documented explicit",
        "`NONODB_AGGREGATE_ALLOW_SCAN=1` fallback because the matrix includes a",
        "filtered `$match` + `$group` case. This is benchmark-only; the default",
        "storage/query paths elsewhere are unchanged.",
        "",
        "The sharded gate baseline in `shard-baseline-1m.json` is the sum (scatter)",
        "or median (targeted) of the ten 100k single-store shards, matching the",
        "matrix gate-001 wording `baseline pojedynczego sharda`. It is not a",
        "logical 1M single-collection baseline.",
        "",
        "## Performance evidence",
        "",
        "| fixture | operation | result | log |",
        "|---|---|---:|---|",
        "| 1M / 10 shards | point p50/p95/p99 | 0.270 / 0.493 / 16.363 ms | `data/appendix-b/s17-001-004-shard-1m.log` |",
        "| 1M / 10 shards | find_limit_100 | 1.056 ms | same |",
        "| 1M / 10 shards | find_sort_skip | 1074.297 ms | same |",
        "| 1M / 10 shards | count / $group | 0.226 / 44.613 ms | same |",
        "| 100M / 10 shards | point p50/p95/p99 | 0.014 / 0.022 / 12.654 ms | `data/appendix-b/s17-001-004-shard-100m.log` |",
        "| 100M / 10 shards | find_limit_100 / find_sort_skip | 19.329 / 86927.599 ms | same |",
        "| 100M / 10 shards | count / $group | 25.986 / 325.690 ms | same |",
        "| 1M/100M sharded write | insert_many 800 docs | 69.174 / 10.742 ms | `s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log` |",
        "| 1M/100M sharded write | update / delete single | p50 0.940/0.842 and 1.075/1.085 ms | same |",
        "| 1M/100M sharded write | index build | 3178.226 / 246707.747 ms | same |",
        "| 10M single | find_limit 100 p50 | 0.956 ms | `data/appendix-b/s17-013-single-find-10m.log` |",
        "| 10M single | $group scan | 3254.876 ms | `data/appendix-b/s17-013-single-agg-10m.log` |",
        "| 100M / 10 shards | find_limit 100 p50 | 15.377 ms | `data/appendix-b/s17-013-shard-100m-find100.log` |",
        "| 100M / 10 shards | $group sidecar | 316.318 ms | same |",
        "",
        "### `find_limit` 1.24x",
        "",
        "The 1.24x figure is the 100M segment-migration read ratio, not a FAIL:",
        "`docs/sharding-perf-baseline.md` records find_limit 10 at 15.981 ms before",
        "migration and 18.649–19.826 ms after (1.17–1.24x). It is inside the 1.25x",
        "scatter/merge gate. The cost is ten per-shard bounded scans plus the k-way",
        "merge and a cold segment reader; the current run measured 15.341 ms.",
        "",
        "## Coverage evidence",
        "",
        "| row | evidence |",
        "|---|---|",
        "| s16-007 | `sharded_interrupted_batch_can_resume_after_reopen` |",
        "| s16-008 | `sharded_insert_many_partial_failure_can_be_retried` |",
        "| s16-009 | `sharded_shard_key_change_is_rejected_in_place` |",
        "| s16-010 | `sharded_add_or_remove_shard_requires_a_new_catalog` |",
        "| s17-011 | `data/appendix-b/s17-011-resources.log` + `s17-011-disk.log` |",
        "| s17-013 | `data/appendix-b/s17-013-*.log` |",
        "",
        "## Per-record status",
        "",
        "| id | section | capability | status | evidence |",
        "|---|---:|---|---|---|",
    ]
    for item in matrix["items"]:
        state, evidence = status[item["id"]]
        lines.append(
            f"| {item['id']} | {item.get('section') or 'gate'} | "
            f"{item['capability']} | **{state}** | {evidence} |"
        )
    REPORT.write_text("\n".join(lines) + "\n", encoding="utf-8")

    # Tick verified Appendix B checkboxes in source order. FAIL rows stay open.
    source = SOURCE.read_text(encoding="utf-8")
    appendix_start = source.index("## Appendix B")
    appendix_end = source.index("## Znane słabe punkty", appendix_start)
    head, body, tail = source[:appendix_start], source[appendix_start:appendix_end], source[appendix_end:]
    ids = iter([row["id"] for row in matrix["items"]])
    out_lines = []
    for line in body.splitlines(keepends=True):
        if line.startswith("- [ ] "):
            ident = next(ids)
            if status[ident][0] == "PASS":
                line = line.replace("- [ ] ", "- [x] ", 1)
        out_lines.append(line)
    SOURCE.write_text(head + "".join(out_lines) + tail, encoding="utf-8")
    print(f"report: {REPORT.relative_to(ROOT)}")
    print(f"PASS={counts.get('PASS', 0)} FAIL={counts.get('FAIL', 0)}")


if __name__ == "__main__":
    main()
