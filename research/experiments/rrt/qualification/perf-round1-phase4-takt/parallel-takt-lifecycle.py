from pathlib import Path
import datetime
import gzip
import hashlib
import json
import os
import signal
import subprocess
import time

repo = Path(__file__).resolve().parents[3]
source = repo / "rrt/tmp/perf-round1/worktrees/phase4-qual"
output = source / "rrt/tmp/phase4-takt"
handoff = json.loads((output / "parallel-handoff.json").read_text())
original = json.loads((output / "outer-build-launch.json").read_text())
before = json.loads(gzip.decompress((output / "outer-source.json.gz").read_bytes()))

def unchanged():
    changed = [p for p, text in before.items() if not (source / p).is_file() or (source / p).read_text() != text]
    assert not changed, changed

def complete(name):
    stem = output / name / "rrt-takt-probe"
    marker = stem.with_suffix(".SHA256SUMS")
    lines = marker.read_text().splitlines()
    assert len(lines) == 6
    for line in lines:
        digest, filename = line.split("  ")
        assert hashlib.sha256((marker.parent / filename).read_bytes()).hexdigest() == digest
    return stem.with_suffix(".wasm")

def state(pid):
    path = Path(f"/proc/{pid}/stat")
    if not path.exists():
        return None, None
    fields = path.read_text().split()
    return fields[2], int(fields[51])

unchanged()
compiler = (repo / "ver1/.rustup/toolchains/nightly-2026-10-15-x86_64-unknown-linux-gnu/bin").resolve()
env = os.environ.copy()
env.update({
    "CARGO_HOME": str((repo / "ver1/.cargo-home").resolve()),
    "RUSTUP_HOME": str((repo / "ver1/.rustup").resolve()),
    "CARGO_BUILD_JOBS": "16", "CARGO_INCREMENTAL": "0",
    "CARGO_UNSTABLE_CHECKSUM_FRESHNESS": "true", "CARGO_BUILD_FINGERPRINT": "content",
    "CARGO_TERM_VERBOSE": "true", "CARGO_BUILD_TARGET": "x86_64-unknown-linux-gnu",
    "RUSTC": str(compiler / "rustc"), "RUSTDOC": str(compiler / "rustdoc"),
    "PATH": str(compiler) + os.pathsep + env["PATH"],
})
receipt = {"purpose": "Safe parallel handoff: live v2 never restarted; only its waiting serial parent was stopped. Bad uses idle Four target; changed uses Chat after v2 completes. No cache cloned.", "startedAt": datetime.datetime.now(datetime.timezone.utc).isoformat(), "source_snapshot_sha256": original["source_snapshot_sha256"], "jobs": [], "environment": {k: env[k] for k in ["CARGO_BUILD_JOBS", "CARGO_UNSTABLE_CHECKSUM_FRESHNESS", "CARGO_BUILD_FINGERPRINT"]}}
path = output / "parallel-build-launch.json"

def save():
    path.write_text(json.dumps(receipt, indent=2) + "\n")

def launch(name, feature, target):
    unchanged()
    command = ["python3", "ver1/tools/build-app.py", "--manifest-path", "rrt/examples/takt-probe/Cargo.toml", "--package", "rrt-takt-probe", "--out-dir", str(output / name), "--locked", "--features", feature]
    log = (output / f"build-{name}.log").open("w")
    job = {"fixture": name, "command": command, "target": str(target), "startedAt": datetime.datetime.now(datetime.timezone.utc).isoformat()}
    process = subprocess.Popen(command, cwd=source, env={**env, "CARGO_TARGET_DIR": str(target)}, stdout=log, stderr=subprocess.STDOUT)
    job["pid"] = process.pid
    receipt["jobs"].append(job)
    save()
    return process, log, job, time.monotonic()

def finish(value):
    process, log, job, started = value
    code = process.wait()
    log.close()
    job.update(returncode=code, hostBuildSeconds=time.monotonic() - started, finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat())
    save()
    assert code == 0, job
    unchanged()
    complete(job["fixture"])
    text = (output / f"build-{job['fixture']}.log").read_text()
    job["mtimeToContentDirtyUnits"] = text.count("prior compilation fingerprinted build inputs using `mtime`")
    job["cacheWaitMessages"] = text.count("Blocking waiting")
    save()

complete("v1")
bad = launch("bad", "incompatible", repo / "rrt/tmp/native-fourcans-target")
while True:
    status, code = state(handoff["v2ChildPid"])
    if status in {None, "Z"}:
        assert code in {None, 0}, code
        complete("v2")
        break
    time.sleep(0.25)
unchanged()
receipt["v2CompletedAt"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
# The child is done. End only the stopped legacy orchestrator, before it can
# auto-launch bad/changed. Its outer guard retains the intentional -SIGTERM.
os.kill(handoff["parentPid"], signal.SIGTERM)
os.kill(handoff["parentPid"], signal.SIGCONT)
receipt["legacyParentTermination"] = "Intentional orchestration handoff after v2 completed; not a compiler or source failure. Original outer guard/log preserved."
save()
changed = launch("changed", "changed-definition", repo / "rrt/tmp/native-chat-target")
finish(bad)
finish(changed)
unchanged()
files = json.loads((output / "source-before.json").read_text())
assert all(hashlib.sha256((source / p).read_bytes()).hexdigest() == digest for p, digest in files.items())
packed = json.dumps(files, sort_keys=True, separators=(",", ":")).encode()
artifacts = []
for name, feature in [("v1", None), ("v2", "revision-two"), ("bad", "incompatible"), ("changed", "changed-definition")]:
    wasm = complete(name)
    artifacts.append({"fixture": name, "features": feature, "path": str(wasm.relative_to(source)), "bytes": wasm.stat().st_size, "sha256": hashlib.sha256(wasm.read_bytes()).hexdigest()})
final = {"source_sha256": hashlib.sha256(packed).hexdigest(), "source_file_count": len(files), "source_files": files, "source_unchanged_during_build": True, "artifacts": artifacts, "outer_source_snapshot_sha256": original["source_snapshot_sha256"], "parallel_orchestration": "parallel-build-launch.json"}
(output / "build-receipt.json").write_text(json.dumps(final, indent=2) + "\n")
receipt.update(finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(), source_unchanged_during_build=True, all_four_canonical_markers_verified=True)
save()
print(json.dumps({"receipt": str(output / "build-receipt.json"), "artifacts": artifacts}, indent=2), flush=True)
