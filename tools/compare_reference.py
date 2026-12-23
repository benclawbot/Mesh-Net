"""Compare the Rust planner with the user's v2.1 saved scenario outputs. Never execute archive code."""
import argparse
import json
import math
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory
from zipfile import ZipFile

arg = argparse.ArgumentParser()
arg.add_argument("archive", nargs="?", type=Path,
                 help="optional original v2.1 ZIP; defaults to the in-repository saved results")
arg.add_argument("--binary", type=Path, default=Path("target/debug/mesh-net"))
args = arg.parse_args()
binary = args.binary.resolve(strict=True)
if args.archive is None:
    source = Path(__file__).resolve().parents[1] / "docs/plan/v2.1/model/scenarios.json"
    if source.stat().st_size > 1_000_000:
        raise ValueError("Oversized reference")
    raw = source.read_bytes()
else:
    with ZipFile(args.archive) as z:
        member = z.getinfo("Resource-Mesh-v2.1/model/scenarios.json")
        if member.file_size > 1_000_000:
            raise ValueError("Oversized reference")
        raw = z.read(member)
cases = json.loads(raw)["cases"]

mapping = dict(rows="rows", trusted="trusted", margin="margin_pct", remainingMiB="remaining_mib",
               cpus="cpus", gpus="gpus", cold="cold", mbps="mbps", modelMB="model_mb",
               bytesRow="bytes_per_row", extraBytesRow="extra_bytes_per_row", cpuRate="cpu_rate",
               gpuRate="gpu_rate", checkRate="reference_rate", sample="sample_pct", cpuW="cpu_w",
               gpuW="gpu_w", clientW="client_w", checkW="reference_w", setup="setup_s", queue="queue_s",
               waste="waste_pct", price="electricity_chf_kwh", cpuCHF="cpu_chf_h", gpuCHF="gpu_chf_h",
               gbCHF="egress_chf_gb")
fields = dict(work="compute_s", wire="transfer_s", audit="audit_s", total="total_s",
              energy="active_wh", auditRows="audit_rows", cold="cold_copies", overhead="setup_queue_s",
              fee="hypothetical_fee_chf", electricity="electricity_chf")
def signature(r):
    if r is None:
        return None
    return (r.get("kind") == "trusted" or r.get("path") == "trusted-direct",
            r.get("c", r.get("cpus")), r.get("g", r.get("gpus")))

count = 0
with TemporaryDirectory() as temp:
    scenario = Path(temp, "scenario.json")
    for case, data in cases.items():
        inputs = {dest: data["inputs"][src] for src, dest in mapping.items()}
        inputs["trusted"] = bool(inputs["trusted"])
        scenario.write_text(json.dumps(inputs))
        actual = json.loads(run([binary, "plan", "--file", scenario], check=True, capture_output=True).stdout)
        if signature(actual["selected"]) != signature(data["best"]):
            raise ValueError(f"{case}: decision")
        ours = {signature(p): p for p in actual["candidates"]}
        if len(ours) != len(data["options"]):
            raise ValueError(f"{case}: candidate count")
        for candidate in data["options"]:
            p = ours[signature(candidate)]
            if p["eligible"] != candidate["eligible"] or not math.isclose(p["transfer_bytes"], candidate["dataMB"] * 1e6, abs_tol=.0001):
                raise ValueError(f"{case}: admission or bytes")
            for src, dest in fields.items():
                if not math.isclose(p[dest], candidate[src], rel_tol=1e-9, abs_tol=1e-7):
                    raise ValueError(f"{case}: {signature(p)} {dest}")
                count += 1
print(f"{len(cases)} reviewed scenarios; all selections, candidate sets, byte/quota checks and {count} numeric fields agree.")
