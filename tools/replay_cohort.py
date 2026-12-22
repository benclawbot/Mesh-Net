"""Make repeatable synthetic lab traces, retain paired outcomes. No devices or network are contacted."""
import argparse
import hashlib
import json
import random
import statistics
import subprocess
import tempfile
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--binary", type=Path, default=Path("target/debug/mesh-net"))
p.add_argument("--seed-start", type=int, default=100)
p.add_argument("--count", type=int, default=30)
p.add_argument("--output", type=Path, required=True)
a = p.parse_args()
if not 1 <= a.count <= 500:
    p.error("count must be 1–500")
binary = a.binary.resolve(strict=True)
binary_digest = hashlib.sha256(binary.read_bytes()).hexdigest()
scores = {}
with a.output.open("x", encoding="utf-8") as dst, tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp, "trace.json")
    for seed in range(a.seed_start, a.seed_start + a.count):
        for kind in ["stable", "withdrawal"]:
            arrivals = random.Random(f"mesh-net/arrivals/v1/{seed}")
            faults = random.Random(f"mesh-net/outage/v1/{seed}")
            times = [0]
            for _ in range(3):
                times.append(times[-1] + arrivals.randint(35, 180))
            jobs = [{"arrival_s": when, "rows": arrivals.choice([100_000, 25_000, 214]),
                     "objective_s": 2000} for when in times]
            cut = faults.randint(80, 230)
            trace = {"schema": 1, "scenario": {"cpus": 1, "gpus": 2, "cold": int(kind == "withdrawal"),
                     "trusted": False, "remaining_mib": 32768, "mbps": 80},
                     "jobs": jobs, "outages": [] if kind == "stable" else [
                         {"worker": faults.choice([1, 2]), "off_s": cut, "on_s": cut + faults.randint(80, 260)}]}
            path.write_text(json.dumps(trace), encoding="utf-8")
            reports = json.loads(subprocess.run([binary, "replay", path], check=True,
                                                 capture_output=True, timeout=30).stdout)
            hashes = {r["trace_sha256"] for r in reports}
            if len(hashes) != 1 or {r["policy"] for r in reports} != {"local", "single", "static", "adaptive"}:
                raise ValueError("unpaired trace")
            dst.write(json.dumps({"schema": 1, "kind": kind, "seed": seed, "binary_sha256": binary_digest,
                       "trace": trace, "reports": reports}, separators=(",", ":")) + "\n")
            for rec in reports:
                scores.setdefault((kind, rec["policy"]), []).append(rec["goodput_rows_s"])
print(f"Stored {2*a.count} synthetic traces with four matched policies each. Not a physical trial.")
for (kind, policy), v in sorted(scores.items()):
    print(f"{kind:12} {policy:10} median on-time modeled rows/s = {statistics.median(v):.3f}")
