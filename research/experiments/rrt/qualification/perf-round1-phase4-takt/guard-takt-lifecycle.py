from pathlib import Path
import datetime
import gzip
import hashlib
import json
import os
import subprocess
import time

repo = Path(__file__).resolve().parents[3]
source = repo / "rrt/tmp/perf-round1/worktrees/phase4-qual"
output = source / "rrt/tmp/phase4-takt"
output.mkdir(parents=True, exist_ok=True)
folders = ["ver1/crates", "ver1/tools", "rrt/crates", "rrt/examples/takt-probe", "rrt/tests/takt-ic"]
fixed = ["ver1/Cargo.toml", "ver1/Cargo.lock", "ver1/rust-toolchain.toml", "ver1/.cargo/config.toml", "rrt/Cargo.toml", "rrt/Cargo.lock"]

def inputs():
    rows = {}
    for folder in folders:
        for path in (source / folder).rglob("*"):
            parts = path.relative_to(source / folder).parts
            if path.is_file() and not any(p in {"target", "__pycache__"} for p in parts) and path.suffix in {".rs", ".toml", ".json", ".did", ".sh", ".py", ".md"}:
                rows[str(path.relative_to(source))] = path.read_text()
    for name in fixed:
        rows[name] = (source / name).read_text()
    return rows

assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip() == "3a2c1606ce0dbcf23fadbaeb92777dd63c060ead"
before = inputs()
snapshot = gzip.compress(json.dumps(before, sort_keys=True).encode(), mtime=0)
(output / "outer-source.json.gz").write_bytes(snapshot)
metadata = {
    "snapshot": "outer-source.json.gz",
    "snapshot_sha256": hashlib.sha256(snapshot).hexdigest(),
    "scope": "Complete SDK/RRT/generator/Rechain/probe/native-runner source and JSON plus pinned tools/configuration; supplements the narrower historical fixture builder guard.",
    "files": [{"path": p, "sha256": hashlib.sha256(v.encode()).hexdigest()} for p, v in sorted(before.items())],
}
(output / "outer-source.json").write_text(json.dumps(metadata, indent=2) + "\n")
env = os.environ.copy()
compiler = (repo / "ver1/.rustup/toolchains/nightly-2026-10-15-x86_64-unknown-linux-gnu/bin").resolve()
env.update({
    "CARGO_HOME": str((repo / "ver1/.cargo-home").resolve()),
    "RUSTUP_HOME": str((repo / "ver1/.rustup").resolve()),
    "CARGO_TARGET_DIR": str(repo / "rrt/tmp/native-chat-target"),
    "CARGO_BUILD_JOBS": "16", "CARGO_INCREMENTAL": "0",
    "CARGO_UNSTABLE_CHECKSUM_FRESHNESS": "true", "CARGO_BUILD_FINGERPRINT": "content",
    "CARGO_TERM_VERBOSE": "true", "CARGO_BUILD_TARGET": "x86_64-unknown-linux-gnu",
    "RUSTC": str(compiler / "rustc"), "RUSTDOC": str(compiler / "rustdoc"),
    "PATH": str(compiler) + os.pathsep + env["PATH"],
})
command = ["python3", "rrt/tests/takt-ic/build.py", "--out-dir", str(output)]
receipt = {"command": command, "sourceHead": "3a2c1606ce0dbcf23fadbaeb92777dd63c060ead", "environment": {k: env[k] for k in ["CARGO_HOME", "RUSTUP_HOME", "CARGO_TARGET_DIR", "CARGO_BUILD_JOBS", "CARGO_INCREMENTAL", "CARGO_UNSTABLE_CHECKSUM_FRESHNESS", "CARGO_BUILD_FINGERPRINT", "RUSTC"]}, "startedAt": datetime.datetime.now(datetime.timezone.utc).isoformat(), "source_files": len(before), "source_snapshot_sha256": metadata["snapshot_sha256"]}
(output / "outer-build-launch.json").write_text(json.dumps(receipt, indent=2) + "\n")
started = time.monotonic()
with (output / "outer-build.log").open("w") as log:
    result = subprocess.run(command, cwd=source, env=env, stdout=log, stderr=subprocess.STDOUT)
after = inputs()
delta = [p for p in before.keys() | after.keys() if before.get(p) != after.get(p)]
receipt.update(returncode=result.returncode, hostBuildSeconds=time.monotonic() - started, source_unchanged_during_build=not delta, finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat())
(output / "outer-build-launch.json").write_text(json.dumps(receipt, indent=2) + "\n")
if delta:
    (output / "outer-source-delta.json").write_text(json.dumps(delta, indent=2) + "\n")
    raise RuntimeError(f"Takt lifecycle source changed: {delta}")
result.check_returncode()
print(json.dumps(receipt, indent=2), flush=True)
