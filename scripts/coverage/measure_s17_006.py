#!/usr/bin/env python3
"""Run the s17-006 100M multi-update/delete against a disposable collection.

The command, root, build commit, daemon digest and raw update/delete responses
are printed verbatim; the caller tees stdout to the evidence log.
"""
from __future__ import annotations
import hashlib, json, os, subprocess, sys, time
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "client"))
from nonodb import NonoDB  # noqa: E402

ROOT_PATH = ROOT / "data/coverage-work/tier-a-100m"
SOCK = ROOT / "data/coverage-work/s17-006.sock"
DAEMON = ROOT / "target/release/nonodb-daemon"
COLL = "s17-006-multi"


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    try:
        SOCK.unlink()
    except FileNotFoundError:
        pass
    env = os.environ.copy()
    env.update({
        "NONODB_DATA": str(ROOT_PATH), "NONODB_SOCK": str(SOCK),
        "NONODB_LOG": "warn", "NONODB_CACHE_TTL": "0",
        "NONODB_REQUEST_TIMEOUT": "120",
    })
    daemon = subprocess.Popen([str(DAEMON)], env=env, stdout=subprocess.DEVNULL,
                              stderr=subprocess.DEVNULL)
    try:
        deadline = time.monotonic() + 60
        while time.monotonic() < deadline and not SOCK.exists():
            if daemon.poll() is not None:
                raise RuntimeError(f"daemon exited {daemon.returncode}")
            time.sleep(0.05)
        if not SOCK.exists():
            raise RuntimeError("daemon socket timeout")
        db = NonoDB(str(SOCK), cache_ttl=0, timeout=120)
        try:
            try:
                db.exec({"op": "drop_collection", "coll": COLL})
            except Exception:
                pass
            db.exec({"op": "create_collection", "coll": COLL, "profile": "standard"})
            for index in range(253):
                db.exec({"op": "insert", "coll": COLL, "doc": {
                    "_id": f"s17-006-{index:03d}", "bucket": index % 7,
                    "payload": "x" * 40, "counter": 0,
                }})
            started = time.perf_counter()
            updated = db.exec({"op": "update", "coll": COLL, "filter": {"bucket": {"$gte": 0}},
                               "update": {"$set": {"counter": 1}}, "multi": True})
            update_ms = (time.perf_counter() - started) * 1000
            started = time.perf_counter()
            deleted = db.exec({"op": "delete", "coll": COLL, "filter": {"bucket": {"$gte": 0}},
                               "multi": True})
            delete_ms = (time.perf_counter() - started) * 1000
            print(f"write_update_multi docs={updated.get('modified', 0)} ms={update_ms:.3f}")
            print(f"write_delete_multi docs={deleted.get('deleted', 0)} ms={delete_ms:.3f}")
            artifact = {
                "operation": "multi_update_delete",
                "update": updated, "delete": deleted,
                "update_ms": round(update_ms, 3), "delete_ms": round(delete_ms, 3),
                "root": str(ROOT_PATH.relative_to(ROOT)),
                "command": f"python3 {Path(__file__).relative_to(ROOT)}",
                "build_commit": subprocess.check_output(
                    ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
                "daemon_sha256": sha(DAEMON),
                "timestamp_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            }
            out = ROOT / "data/appendix-b/s17-006-multi-100m-current.json"
            out.write_text(json.dumps(artifact, indent=2) + "\n")
            print(f"artifact={out.relative_to(ROOT)}")
            db.exec({"op": "drop_collection", "coll": COLL})
            return 0
        finally:
            db.close()
    finally:
        daemon.terminate()
        try:
            daemon.wait(20)
        except subprocess.TimeoutExpired:
            daemon.kill()
            daemon.wait()


if __name__ == "__main__":
    raise SystemExit(main())
