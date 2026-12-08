#!/usr/bin/env python3
"""Build data/comparable-1m exactly once through the daemon API.

Shape: 10 shards, suffix key, map_size 32 GiB, segment storage, 512 docs /
512 KiB buckets - the same effective catalog shape as data/shard-perf-write.
The source is the frozen 1M lookup_bench collection, exported read-only to
JSONL. The daemon API (not a second sharding implementation) creates the
catalog and performs the writes.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "client"))
from nonodb import NonoDB  # noqa: E402

SOURCE = ROOT / "data" / "lookup-single-1m"
TARGET = ROOT / "data" / "comparable-1m"
DOCS = TARGET / "default" / "docs"
JSONL = ROOT / "data" / "coverage-build" / "lookup-bench-1m.jsonl"
SHARD_BENCH = ROOT / "target" / "release" / "examples" / "shard_bench"
REFERENCE = ROOT / "data" / "shard-perf-write" / "docs" / "catalog.json"
DAEMON = Path(os.environ.get("NONODB_DAEMON", ROOT / "target/release/nonodb-daemon"))
WORK = ROOT / "data" / "coverage-build"
TOTAL = 1_000_000
SHARDS = 10
MAP_SIZE = 32 * 1024**3
FREE_MIN = 40 * 1024**3


def sha(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def count_by_shard() -> list[int]:
    # shard_bench opens the root-level collection path; for the nested layout
    # the collection root is TARGET/default.
    out = subprocess.check_output([str(SHARD_BENCH), str(TARGET / "default"), "docs", "10"], env={**os.environ, "SHARD_BENCH_COUNTS": "1"}, text=True)
    match = re.search(r"counts=([0-9,]+)", out)
    if not match:
        raise RuntimeError(f"cannot parse shard counts: {out}")
    return [int(value) for value in match.group(1).split(",")]


def write_manifest() -> int:
    catalog = json.loads((DOCS / "catalog.json").read_text())
    reference = json.loads(REFERENCE.read_text())
    counts = count_by_shard()
    if len(counts) != SHARDS or sum(counts) != TOTAL:
        raise RuntimeError(f"bad shard counts {counts}")
    if any(abs(value - TOTAL / SHARDS) > (TOTAL / SHARDS) * 0.01 for value in counts):
        raise RuntimeError(f"shard count outside 1%: {counts}")
    comparison = {
        "shards": [SHARDS, len(reference["shards"])],
        "map_size": [MAP_SIZE, reference["map_size"]],
        "key": [catalog["key"], reference["key"]],
        "collection": [catalog["collection"], reference["collection"]],
        "bucket_max_docs": [catalog["settings"]["bucket_max_docs"], reference["settings"]["bucket_max_docs"]],
        "bucket_max_bytes": [catalog["settings"]["bucket_max_bytes"], reference["settings"]["bucket_max_bytes"]],
        "compression": [catalog["settings"]["compression"], reference["settings"]["compression"]],
        "storage": [catalog["settings"].get("storage", "segment"), reference["settings"].get("storage", "segment")],
    }
    if any(a != b for a, b in comparison.values()):
        raise RuntimeError(f"shape mismatch: {comparison}")
    manifest = {
        "version": 1,
        "collection": "docs",
        "layout": "daemon database `default`, sharded collection `docs`",
        "documents": TOTAL,
        "shards": SHARDS,
        "shard_key": catalog["key"],
        "map_size": MAP_SIZE,
        "write_profile": catalog.get("write_profile") or "segment",
        "settings": catalog["settings"],
        "shard_counts": counts,
        "reference_fixture": str(REFERENCE.relative_to(ROOT)),
        "shape_comparison": comparison,
        "shape_differences": 0,
        "source_fixture": str(SOURCE.relative_to(ROOT)),
        "source_collection": "lookup_bench",
        "source_count": TOTAL,
        "source_jsonl": str(JSONL.relative_to(ROOT)),
        "source_jsonl_sha256": sha(JSONL) if JSONL.is_file() else None,
        "catalog_sha256": sha(DOCS / "catalog.json"),
        "data_mdb_sha256": {f"shard-{i:04d}": sha(DOCS / f"shard-{i:04d}" / "data.mdb") for i in range(SHARDS)},
        "built_at_unix": int(time.time()),
        "build_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "note": "Built once through the daemon API from the frozen 1M lookup source. Per-shard counts come from shard_bench. Never rebuilt for a measurement.",
    }
    (TARGET / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps(manifest, indent=2))
    return 0


def spawn() -> tuple[subprocess.Popen, Path]:
    sock = WORK / "build.sock"
    try:
        sock.unlink()
    except FileNotFoundError:
        pass
    env = os.environ.copy()
    env.update({
        "NONODB_DATA": str(TARGET),
        "NONODB_SOCK": str(sock),
        "NONODB_LOG": "warn",
        "NONODB_CACHE_TTL": "0",
        "NONODB_MEMORY_LIMIT_BYTES": str(6 * 1024**3),
        "NONODB_ALLOW_SUFFIX_SHARD_KEY": "1",
    })
    proc = subprocess.Popen([str(DAEMON)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        if sock.exists():
            return proc, sock
        if proc.poll() is not None:
            raise RuntimeError(f"daemon exited {proc.returncode}")
        time.sleep(0.05)
    raise RuntimeError("daemon socket timeout")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--manifest-only", action="store_true")
    args = ap.parse_args()
    if args.manifest_only:
        return write_manifest()
    if TARGET.exists() and not args.force:
        print(f"refusing to rebuild existing {TARGET}; use --manifest-only")
        return 1
    if shutil.disk_usage(TARGET.parent).free < FREE_MIN:
        raise SystemExit("disk guard: less than 40 GiB free")
    if not JSONL.is_file():
        subprocess.run([sys.executable, str(ROOT / "scripts" / "coverage" / "export_lookup_jsonl.py")], cwd=ROOT, check=True)
    shutil.rmtree(TARGET, ignore_errors=True)
    TARGET.mkdir(parents=True)
    proc, sock = spawn()
    try:
        db = NonoDB(str(sock), cache_ttl=0.0, timeout=300.0)
        try:
            db.exec({"op": "create_collection", "coll": "docs", "profile": "columnar", "sharded": {"shards": SHARDS, "shard_key": "suffix", "map_size": MAP_SIZE}})
            written = 0
            batch: list[dict] = []
            with JSONL.open() as fh:
                for line in fh:
                    batch.append(json.loads(line))
                    if len(batch) >= 5000:
                        db.exec({"op": "insert_many", "coll": "docs", "docs": batch})
                        written += len(batch)
                        batch.clear()
                        if written % 100000 == 0:
                            print(f"inserted {written}/{TOTAL}", flush=True)
                if batch:
                    db.exec({"op": "insert_many", "coll": "docs", "docs": batch})
                    written += len(batch)
            if written != TOTAL:
                raise RuntimeError(f"inserted {written} != {TOTAL}")
            total = db.exec({"op": "count", "coll": "docs", "filter": {}})["count"]
            if total != TOTAL:
                raise RuntimeError(f"count {total} != {TOTAL}")
        finally:
            db.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=15)
        except subprocess.TimeoutExpired:
            proc.kill()
    return write_manifest()


if __name__ == "__main__":
    raise SystemExit(main())
