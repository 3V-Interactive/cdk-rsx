#!/usr/bin/env python3
"""Run unchanged or explicitly selected ordinary Wasm on custom PocketIC heavy16."""
import argparse
from datetime import datetime, timezone
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from time import monotonic

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
DEFAULT_ARTIFACTS = {
    "rrt": ROOT / "rrt/tmp/perf-round11/rsx-admission/fourcans",
    "hrrt": ROOT / "rrt/tmp/hrrt/fourcans-combined-candid-wire-admission",
}


def digest(path):
    return sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runtime", required=True, choices=DEFAULT_ARTIFACTS)
    parser.add_argument("--trace", required=True, choices=("on", "off"))
    parser.add_argument("--label", required=True)
    parser.add_argument("--artifact", type=Path)
    parser.add_argument("--trace-scope", choices=("window", "complete"), default="window")
    parser.add_argument("--trace-start-round", type=int, default=15)
    parser.add_argument("--trace-rounds", type=int, default=3)
    parser.add_argument("--budget", type=lambda value: 2**64 - 1 if value == 'unlimited' else int(value), default=500_000_000,
                        help="Reactor turn instruction budget (default: 500000000), or unlimited; IC limits still apply")
    parser.add_argument("--pocket-ic", type=Path, default=Path("/home/devbox/.local/bin/pocket-ic"))
    args = parser.parse_args()
    if not 0 < args.budget < 2**64:
        parser.error("--budget must fit a positive u64")
    artifact = (args.artifact or DEFAULT_ARTIFACTS[args.runtime]).resolve()
    output = HERE / "runs" / args.label
    output.mkdir(parents=True, exist_ok=False)
    wasm = artifact / "reactor_cell.wasm"
    paths = [*ROOT.joinpath("rrt/bench/fourcans-rsx").rglob("*.mjs"),
             *ROOT.joinpath("rrt/bench/chat-rsx/bench").glob("*.mjs"), Path(__file__),
             artifact / "manifest.json", wasm, args.pocket_ic.resolve()]
    paths = [p for p in paths if "node_modules" not in p.parts]
    guard = {str(p): digest(p) for p in sorted(set(paths))}
    command = ["bun", "bench/benchmark.mjs", "--canisters=16", "--workload=heavy",
               "--rates=1000", "--arrival-rounds=30", "--round-ms=600", "--batches=1024",
               f"--budget={args.budget}", "--concurrency=4096", "--callbacks=40", "--max-rounds=1000",
               f"--results-dir={output}", f"--expected-wasm-sha256={digest(wasm)}",
               f"--pocket-ic={args.pocket_ic.resolve()}",
               f"--trace-scope={args.trace_scope}", f"--trace-start-round={args.trace_start_round}", f"--trace-rounds={args.trace_rounds}",
               f"--memory-tracing={'true' if args.trace == 'on' else 'false'}"]
    environment = {**os.environ, "TAKT_BUILD_DIR": str(artifact),
                   "RRT_PIC_STATE_DIR": str(HERE / "pic-state")}
    launch = {"command": command, "cwd": str(ROOT / "rrt/bench/fourcans-rsx"),
              "runtime": args.runtime, "tracing": args.trace, "artifact": str(artifact),
              "wasm_sha256": digest(wasm), "manifest_sha256": digest(artifact / "manifest.json"),
              "server_url": environment.get("RRT_PIC_SERVER_URL"),
              "trace_scope": args.trace_scope if args.trace == "on" else None,
              "trace_window": {"start_round": args.trace_start_round, "rounds": args.trace_rounds} if args.trace == "on" and args.trace_scope == "window" else None,
              "server": str(args.pocket_ic.resolve()), "server_sha256": digest(args.pocket_ic),
              "host_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
              "started_utc": datetime.now(timezone.utc).isoformat(), "source_before": guard,
              "instruction_budget": args.budget,
              "scope": "Full ordinary heavy16 artifact with the explicitly recorded Reactor turn budget. Native host tracing scope is explicit: default bounded execution-start cohort, or opt-in complete workload and maintenance. Cohorts are not whole-workload instruction accounting. Final export includes late DTS finishes. Primary and normal maintenance tail precede management memory inspection."}
    (output / "launch.json").write_text(json.dumps(launch, indent=2) + "\n")
    print(json.dumps({k: v for k, v in launch.items() if k != "source_before"}), flush=True)
    started = monotonic()
    with (output / "run.log").open("xb") as log:
        process = subprocess.run(command, cwd=launch["cwd"], env=environment,
                                 stdout=log, stderr=subprocess.STDOUT)
    changed = [p for p, before in guard.items() if digest(p) != before]
    receipt = {"returncode": process.returncode, "wall_seconds": monotonic() - started,
               "changed_inputs": changed, "source_unchanged": not changed,
               "finished_utc": datetime.now(timezone.utc).isoformat()}
    (output / "process-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt), flush=True)
    return process.returncode or int(bool(changed))


if __name__ == "__main__":
    raise SystemExit(main())
