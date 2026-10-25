#!/usr/bin/env python3
"""Build and run an unchanged native probe against two frozen source roots."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import time
import tomllib


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def guard(root):
    names = subprocess.check_output(
        ["rg", "--files", "ver1/crates", "rrt/crates",
         "rrt/research/experiments/saved-completion"], cwd=root, text=True
    ).splitlines()
    names = [p for p in names if p.endswith((".rs", "Cargo.toml", "Cargo.lock"))]
    names += ["rrt/Cargo.toml", "rrt/Cargo.lock", "ver1/Cargo.toml", "ver1/Cargo.lock",
              "ver1/tools/env.sh", "ver1/rust-toolchain.toml", "rrt/bench/fourcans/src/wire.rs"]
    return {p: sha(root / p) for p in sorted(set(names))}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--control", type=Path, required=True)
    p.add_argument("--candidate", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--trials", type=int, default=7)
    args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    assert os.environ["CARGO_BUILD_FINGERPRINT"] == "content"
    assert os.environ["CARGO_UNSTABLE_CHECKSUM_FRESHNESS"] == "true"
    manifest = Path("rrt/research/experiments/saved-completion/Cargo.toml")
    # Keep every registry version inside the actual RRT lock's selected set.
    selected = {(x["name"], x["version"]) for x in tomllib.loads(
        (args.candidate / "rrt/Cargo.lock").read_text())["package"]}
    probe_packages = tomllib.loads((args.candidate / manifest.with_name("Cargo.lock")).read_text())["package"]
    assert all((x["name"], x["version"]) in selected for x in probe_packages if "source" in x)
    receipts = {}
    guards = {}
    for label, root in [("candidate", args.candidate), ("control", args.control)]:
        before = guard(root)
        guards[label] = before
        (args.out / f"{label}-source.json").write_text(json.dumps(before, indent=2) + "\n")
        cmd = ["cargo", "build", "--manifest-path", str(manifest), "--release", "--locked", "--offline", "-v"]
        start = time.monotonic()
        log = args.out / f"{label}-build.log"
        with log.open("w") as stream:
            result = subprocess.run(cmd, cwd=root, stdout=stream, stderr=subprocess.STDOUT)
        after = guard(root)
        receipt = {
            "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip(),
            "command": cmd, "source_root": str(root), "exit_code": result.returncode,
            "wall_seconds": time.monotonic() - start, "guarded_files": len(before),
            "changed_files": [p for p, value in before.items() if after[p] != value],
            "target": os.environ["CARGO_TARGET_DIR"], "jobs": os.environ["CARGO_BUILD_JOBS"],
            "fingerprint": os.environ["CARGO_BUILD_FINGERPRINT"],
            "checksum_freshness": os.environ["CARGO_UNSTABLE_CHECKSUM_FRESHNESS"],
            "rustc": subprocess.check_output(["rustc", "-vV"], cwd=root, text=True),
        }
        if result.returncode or receipt["changed_files"]:
            (args.out / f"{label}-failed-build-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
            for line in log.read_text().splitlines():
                if line.startswith(("error", "warning:")) or line.lstrip().startswith(("--> ", "|")):
                    print(line[:300], flush=True)
            raise RuntimeError(f"{label} build/source guard failed")
        binary = Path(os.environ["CARGO_TARGET_DIR"]) / os.environ["ICRUSTMEM_HOST_TARGET"] / "release/saved-completion-probe"
        dest = args.out / f"{label}-probe"
        shutil.copy2(binary, dest)
        receipt["binary_sha256"] = sha(dest)
        receipts[label] = receipt
        print(json.dumps({"stage": "build", "label": label, **receipt}), flush=True)
    differences = [p for p in guards["control"] if guards["control"][p] != guards["candidate"][p]]
    assert sorted(differences) == ["rrt/crates/cdk-rsx-reactor/src/tests.rs", "rrt/crates/cdk-rsx-reactor/src/transport.rs"], differences
    assert receipts["control"]["binary_sha256"] != receipts["candidate"]["binary_sha256"]
    rows = {"control": [], "candidate": []}
    sizes = {}
    # Alternate process order. Each process performs fresh instances of every
    # shape; native time includes observation overhead and is not IC cost.
    for trial in range(args.trials):
        for label in (["control", "candidate"] if trial % 2 == 0 else ["candidate", "control"]):
            start = time.monotonic()
            result = subprocess.run([str(args.out / f"{label}-probe"), "1"], text=True, capture_output=True)
            (args.out / f"{label}-{trial}.jsonl").write_text(result.stdout)
            (args.out / f"{label}-{trial}.stderr").write_text(result.stderr)
            assert result.returncode == 0, result.stderr
            parsed = [json.loads(line) for line in result.stdout.splitlines()]
            sizes[label] = parsed[0]
            cases = parsed[1:]
            assert len(cases) == 22
            for row in cases:
                row["trial"] = trial
            rows[label] += cases
            print(json.dumps({"stage": "run", "trial": trial, "label": label, "wall_seconds": time.monotonic() - start, "cases": len(cases)}), flush=True)
    assert sizes["control"] == sizes["candidate"]
    comparison = []
    for reference in rows["control"][:22]:
        key = (reference["name"], reference["completion"])
        groups = {label: [r for r in group if (r["name"], r["completion"]) == key] for label, group in rows.items()}
        paired = {"name": key[0], "completion": key[1], "body_bytes": reference["body_bytes"], "items": reference["items"], "phases": {}}
        for phase in ["open", "receive", "process", "take", "cleanup", "whole_sequence"]:
            values = {}
            for label, group in groups.items():
                assert len(group) == args.trials
                selected_rows = [([p for p in r["phases"] if p["phase"] == phase] if phase != "whole_sequence" else r["phases"]) for r in group]
                metrics = [k for k in selected_rows[0][0] if k != "phase" and not k.endswith("_after")]
                values[label] = {metric: statistics.median(sum(p[metric] for p in row) for row in selected_rows) for metric in metrics}
            c, n = values["control"], values["candidate"]
            paired["phases"][phase] = {**values, "host_ratio_candidate_over_control": n["host_nanos"] / c["host_nanos"],
                "allocation_delta": n["allocations"] - c["allocations"], "allocated_byte_delta": n["allocated_bytes"] - c["allocated_bytes"],
                "backing_write_byte_delta": n["write_bytes"] - c["write_bytes"]}
        comparison.append(paired)
    receipt = {"builds": receipts, "runtime_source_differences": differences, "trials": args.trials,
        "cases_per_trial": 22, "source_versions_match_rrt_lock": True,
        "notes": "Instrumented native mechanism screen; input/frame construction excluded; all Store scopes and bounded cleanup included. Borrowed window sizes are loan extents, not copied bytes. No IC instruction or application-throughput claim."}
    (args.out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    (args.out / "four-reply-sizes.json").write_text(json.dumps(sizes["control"], indent=2) + "\n")
    (args.out / "comparison.json").write_text(json.dumps(comparison, indent=2) + "\n")
    print(json.dumps({"stage": "complete", "paired_cases": len(comparison), "trials": args.trials}), flush=True)


if __name__ == "__main__":
    main()
