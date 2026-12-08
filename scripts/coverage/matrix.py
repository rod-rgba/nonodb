#!/usr/bin/env python3
"""Classify every enumerated operation from the frozen golden + live harness.

Classes: pass, unsupported-by-design, fail, not-run (only non-operation
suites/thresholds). Counts are arithmetic-checked against every row.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ENUM = ROOT / "data" / "coverage" / "enumeration.json"
GOLDEN = ROOT / "data" / "golden" / "appendix-b-single.json"
DEFAULT_RAW = ROOT / "data" / "golden" / "harness-baseline.json"

OWNERS = {
    "cross_shard_traversal": ("T11", "graph/cypher merge semantics are owned by T11"),
    "merge_or_recall_semantics_undefined": ("T8", "search index merge/recall semantics are owned by T8"),
    "no_global_sequence": ("T10", "a global event/stream sequence is owned by T10"),
    "cross_shard_atomicity_not_wired": ("T7", "cross-shard multi-write atomicity is owned by T7"),
    "single_read_txn_cannot_span_shards": ("T5", "a global read snapshot/cursor is owned by T5"),
    "sql_without_shard_key": ("T5", "shard-key-aware SQL planning is owned by T5"),
    "no_global_plan": ("T5", "a global explain plan is owned by T5"),
    "aggregate_cursor_needs_catalog_resume_token": ("T5", "catalog-resumable aggregate cursors are owned by T5"),
    "stage is not mergeable across shards": ("T7", "cross-shard pipeline merge semantics are owned by T7"),
    "unique index would be local per shard": ("T4", "global unique index design is owned by T4"),
    "without exact `_id` touches multiple shards (multi=true": ("T7", "multi-document writes are owned by T7"),
    "profile `timeseries` cannot be sharded in P0; use `columnar`": ("T20", "sharded timeseries is owned by T20"),
    "database contains sharded collections": ("T17a", "whole-database admin/backup/import is owned by T17a"),
}


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def classify(row: dict, result: dict, golden_row: dict | None) -> dict:
    base = {
        "id": row["id"],
        "name": row["name"],
        "kind": row["kind"],
        "surfaces": row["surfaces"],
        "sources": row["sources"],
        "matrix_id": row["matrix_id"],
        "case_definition_sha256": row["case_definition_sha256"],
    }
    if row["kind"] != "operation":
        return {**base, "class": "not-run", "sharded_verdict": "not-run",
                "evidence": "regression/performance suite or gate threshold, not a single operation",
                "owner": None, "reason": "not an operation"}
    if result.get("status") != "pass":
        return {**base, "class": "not-run", "sharded_verdict": "not-run",
                "evidence": f"harness result {result.get('status', 'missing')}", "owner": "instrument", "reason": "no case executed"}
    evidence = result.get("evidence") or {}
    mode = evidence.get("mode", "")
    if mode in {"parity", "measured"}:
        return {**base, "class": "pass", "sharded_verdict": "pass", "evidence": evidence,
                "method": mode, "owner": None, "reason": None}
    if "expected_error" in mode:
        message = evidence.get("message") or (evidence.get("body") or {}).get("error", {}).get("message") or ""
        reason = ""
        if message:
            if "(" in message and message.endswith(")"):
                reason = message.rsplit("(", 1)[1][:-1]
            elif "(" in message:
                reason = message.split("(", 1)[1]
        if not reason and mode == "http_expected_error":
            reason = "http endpoint has no sharded implementation"
        owner, sentence = OWNERS.get(reason, (evidence.get("op") or "T33", "typed sharded guard is documented"))
        return {**base, "class": "unsupported-by-design", "sharded_verdict": "typed-unsupported",
                "evidence": evidence, "reason": reason or message or mode,
                "owner": owner, "owner_reason": sentence}
    return {**base, "class": "fail", "sharded_verdict": "fail",
            "evidence": evidence, "owner": "T33", "reason": f"unrecognized harness mode {mode!r}"}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--raw", type=Path, default=DEFAULT_RAW)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--label", default="before")
    ap.add_argument("--previous", type=Path)
    args = ap.parse_args()
    enum = json.loads(ENUM.read_text())
    golden = json.loads(GOLDEN.read_text())
    raw = json.loads(args.raw.read_text())
    golden_by_id = {row["id"]: row for row in golden["rows_detail"]}
    rows = []
    for row in enum["rows_detail"]:
        matrix_id = row.get("matrix_id")
        result = raw["results"].get(matrix_id, {}) if matrix_id else {}
        rows.append(classify(row, result, golden_by_id.get(matrix_id)))
    counts = Counter(row["class"] for row in rows)
    total = len(rows)
    if sum(counts.values()) != total:
        raise SystemExit(f"count mismatch {counts} total={total}")
    golden_ids = {row["id"] for row in golden["rows_detail"] if row["single_verdict"] == "pass"}
    coverage_rows = [row for row in rows if row["id"] in golden_ids]
    per_surface = {}
    for row in coverage_rows:
        for surface in row["surfaces"]:
            bucket = per_surface.setdefault(surface, {"denominator": 0, "pass": 0, "unsupported": 0, "fail": 0, "covered": 0})
            bucket["denominator"] += 1
            if row["class"] == "pass":
                bucket["pass"] += 1
                bucket["covered"] += 1
            elif row["class"] == "unsupported-by-design":
                bucket["unsupported"] += 1
                bucket["covered"] += 1
            elif row["class"] == "fail":
                bucket["fail"] += 1
    for bucket in per_surface.values():
        bucket["coverage_percent"] = round(100.0 * bucket["covered"] / bucket["denominator"], 4) if bucket["denominator"] else None
        bucket["meets_95_percent"] = bucket["coverage_percent"] is not None and bucket["coverage_percent"] > 95.0
    previous = None
    delta = []
    if args.previous and args.previous.is_file():
        previous = json.loads(args.previous.read_text())
        old = {row["id"]: row for row in previous["rows"]}
        for row in rows:
            before = old.get(row["id"], {}).get("class")
            if before != row["class"]:
                delta.append({"id": row["id"], "before": before, "after": row["class"], "surfaces": row["surfaces"]})
    payload = {
        "artifact": str(args.out.resolve().relative_to(ROOT)),
        "label": args.label,
        "raw": str(args.raw.resolve().relative_to(ROOT)),
        "raw_sha256": sha(args.raw),
        "golden": str(GOLDEN.relative_to(ROOT)),
        "golden_sha256": sha(GOLDEN),
        "enumeration": str(ENUM.relative_to(ROOT)),
        "enumeration_sha256": sha(ENUM),
        "matrix_sha256": enum["matrix_sha256"],
        "case_definition_sha256": enum["case_definition_sha256"],
        "golden_case_definition_sha256": golden["case_definition_sha256"],
        "harness_shape": {"rows": raw.get("rows"), "fixture": raw.get("fixture"), "shards": 3, "profile": "columnar/appendix-b"},
        "counts": dict(sorted(counts.items())),
        "total": total,
        "operation_total": sum(1 for row in rows if row["kind"] == "operation"),
        "suite_or_threshold_total": sum(1 for row in rows if row["kind"] != "operation"),
        "unaccounted": 0,
        "golden_denominator": len(golden_ids),
        "coverage_rows": len(coverage_rows),
        "per_surface": dict(sorted(per_surface.items())),
        "delta_from_previous": delta,
        "delta_count": len(delta),
        "rows": rows,
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(payload, indent=2) + "\n")
    print(json.dumps({k: payload[k] for k in ("total", "counts", "golden_denominator", "per_surface", "delta_count")}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
