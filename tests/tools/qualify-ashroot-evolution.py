#!/usr/bin/env python3
"""Build frozen Ashroot feature images and run their local IC qualification.

Source tools/env.sh first. Select a fresh tests/tmp output and an exclusively
owned Cargo target; no other build or source edits may run against those inputs.
Every attempted command and its complete output is retained, including failures.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parents[2]
IMAGES = {
    "native": [], "mixed": ["mixed"], "manual-native": ["manual"],
    "native-v2": ["v2"], "mixed-v2": ["mixed","v2"],
    "native-v3": ["v3"], "mixed-v3": ["mixed","v3"],
    "mixed-v3-hylix-car": ["v3-hylix-car"],
    "native-v3-missing-parent": ["v3-missing-parent"],
    "mixed-v3-missing-parent": ["mixed","v3-missing-parent"],
    "native-v3-trap": ["v3","trap-upgrade"],
    "mixed-v3-trap": ["mixed","v3","trap-upgrade"],
}


def git(path, *args):
    return subprocess.check_output(["git", "-C", str(path), *args], text=True).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--target-dir", required=True, type=Path)
    parser.add_argument("--pocket-ic", required=True, type=Path)
    parser.add_argument("--rows",type=int,default=32)
    parser.add_argument("--large-rows",type=int,default=50000)
    args = parser.parse_args()
    output, target, binary = (path.resolve() for path in (args.output, args.target_dir, args.pocket_ic))
    if not output.is_relative_to(ROOT / "tests/tmp") or output == ROOT / "tests/tmp":
        parser.error("--output must be a fresh child of tests/tmp")
    if target == output or target.is_relative_to(output):
        parser.error("keep the exclusively owned target outside the result directory")
    rows = [args.rows]
    if not 2 <= args.rows <= 1000 or not args.rows <= args.large_rows <= 200000:
        parser.error("rows must be2..1000 and large-rows rows..200000")
    if not os.environ.get("RUSTC") or not os.environ.get("CARGO_HOME"):
        parser.error("source tools/env.sh with your cached CARGO_HOME first")
    output.mkdir(parents=True, exist_ok=False)
    logs = output / "logs"
    logs.mkdir()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    commands = []
    receipt = {
        "startedUtc": datetime.now(timezone.utc).isoformat(),
        "newstackHead": git(ROOT, "rev-parse", "HEAD"),
        "newstackStatus": git(ROOT, "status", "--porcelain=v1", "--untracked-files=normal"),
        "sdkHead": git(ROOT / "cdk-rsx", "rev-parse", "HEAD"),
        "sdkStatus": git(ROOT / "cdk-rsx", "status", "--porcelain=v1"),
        "scriptSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "target": str(target), "binary": str(binary), "rows": rows,"largeRows":args.large_rows,
        "commands": commands,
    }

    def save():
        (output / "qualification.json").write_text(json.dumps(receipt, indent=2) + "\n")

    def run(name, command, execution_env):
        print(name, flush=True)
        entry = {"name": name, "command": list(map(str, command)), "log": str(logs / f"{name}.log")}
        commands.append(entry)
        save()
        with open(entry["log"], "x") as log:
            result = subprocess.run(entry["command"], cwd=ROOT, env=execution_env, stdout=log, stderr=subprocess.STDOUT)
        entry["exitCode"] = result.returncode
        save()
        if result.returncode:
            print(Path(entry["log"]).read_text()[-12000:], file=sys.stderr)
            raise subprocess.CalledProcessError(result.returncode, entry["command"])

    save()
    for name, features in IMAGES.items():
        command = [sys.executable, ROOT / "cdk-rsx/ver1/tools/build-app.py",
                   "--manifest-path", ROOT / "tests/canisters/ashroot-probe/Cargo.toml",
                   "--package", "ashroot-probe-canister", "--out-dir", output / "artifacts" / name,
                   "--name", "probe", "--offline", "--locked",
                   "--generated-dir", ROOT / "ashroot/tmp", "--generated-dir", ROOT / "tests/tmp",
                   "--generated-dir", ROOT / "ashroot/research/2026-11-02-design/evidence",
                   "--generated-dir", ROOT / "ashroot/research/2026-11-02-evolution/evidence",
                   "--source-file",ROOT / "cdk-rsx/docs/convention.md",
                   "--source-file",ROOT / "cdk-rsx/docs/upgrades.md",
                   "--source-file",ROOT / "cdk-rsx/AGENTS.md"]
        if features:
            command += ["--features", ",".join(features)]
        run("build-" + name, command, env)
    node_env = {key: value for key, value in env.items() if key not in ("LD_LIBRARY_PATH", "LD_PRELOAD")}
    for sample, count in enumerate(rows, 1):
        command = ["node", ROOT / "tests/pocketic/ashroot-evolution.mjs", f"--source-root={ROOT}",
                   f"--pocket-ic={binary}", f"--rows={count}", f"--large-rows={args.large_rows}", f"--output={output / f'run-{sample}-{count}'}"]
        command += [f"--{name}={output / 'artifacts' / name / 'probe'}" for name in IMAGES]
        run(f"run-{sample}-{count}", command, node_env)
    receipt["completedUtc"] = datetime.now(timezone.utc).isoformat()
    save()
    print(output / "qualification.json")


if __name__ == "__main__":
    main()
