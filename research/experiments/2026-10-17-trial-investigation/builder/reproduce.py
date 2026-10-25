#!/usr/bin/env python3
"""Deterministic two-process builder interleavings; real final Wasm validation.

Runs the unmodified production build-app.py. Tiny fake Cargo/native descriptor
processes replace compilation; prepare/inspect/check-candid are executed by the
already-built SDK cdk-rsx-wasm binary. No SDK or app source changes are made.
The independent probe-native.py calibrates the native artifact model with Rust.

Run: python3 research/experiments/2026-10-17-trial-investigation/builder/reproduce.py
"""

import fcntl
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
LANE = Path(__file__).resolve().parent
SDK = LANE.parents[3] / "ver1"
HOST = "x86_64-unknown-linux-gnu"
WASM = "wasm64-unknown-unknown"
REAL_TOOL = SDK / f"target/{HOST}/release/cdk-rsx-wasm"
RAW_CASES = {"raw-extra-method", "raw-same-api"}


def uleb(value):
    out = bytearray()
    while True:
        byte = value & 127
        value >>= 7
        out.append(byte | (128 if value else 0))
        if not value:
            return bytes(out)


def sleb(value):
    out = bytearray()
    while True:
        byte = value & 127
        value >>= 7
        done = (value == 0 and not byte & 64) or (value == -1 and byte & 64)
        out.append(byte | (0 if done else 128))
        if done:
            return bytes(out)


def vector(parts):
    return uleb(len(parts)) + b"".join(parts)


def string(value):
    data = value.encode()
    return uleb(len(data)) + data


def section(number, content):
    return bytes([number]) + uleb(len(content)) + content


def fixture(revision, extra):
    """Encode one tiny fixed Wasm fixture, not a parser or production tool.

    Uses the same profile constants as cdk-rsx-wasm/tests/profile.rs. The query's
    code and active data differ by revision; the tool preserves both. This is a
    build fixture, not an executable Candid application or runtime cost probe.
    """
    count = 4 if extra else 3
    globals_ = vector([
        b"\x7e\x01\x42" + sleb(1048576) + b"\x0b",
        b"\x7e\x00\x42" + sleb(1048704) + b"\x0b",
        b"\x7e\x00\x42" + sleb(1048592) + b"\x0b",
    ])
    exports = [string(name) + bytes([3]) + uleb(index) for index, name in enumerate(
        ("__stack_pointer", "__heap_base", "__data_end"))]
    exports += [string(name) + bytes([0]) + uleb(index) for index, name in enumerate(
        ("canister_init", "canister_post_upgrade", "canister_query value"))]
    if extra:
        exports.append(string("canister_update set_summary") + b"\x00\x03")
    bodies = [b"\x00\x0b", b"\x00\x0b", b"\x00\x42" + sleb(revision) + b"\x1a\x0b"]
    if extra:
        bodies.append(b"\x00\x0b")
    marker = b"revision-one" if revision == 1 else b"revision-two"
    return (b"\x00asm\x01\x00\x00\x00"
            + section(1, vector([b"\x60\x00\x00"]))
            + section(3, vector([b"\x00"] * count))
            + section(5, vector([b"\x05" + uleb(257) + uleb(98304)]))
            + section(6, globals_) + section(7, vector(exports))
            + section(10, vector([uleb(len(body)) + body for body in bodies]))
            + section(11, vector([b"\x00\x42" + sleb(1048576) + b"\x0b"
                                  + uleb(len(marker)) + marker])))


def case_path():
    return Path(os.environ["TRIAL_PATH"])


def event(name, **details):
    root = case_path()
    record = {"event": name, "worker": os.environ["TRIAL_REVISION"], "pid": os.getpid(), **details}
    with (root / "events.jsonl").open("a") as log:
        fcntl.flock(log, fcntl.LOCK_EX)
        log.write(json.dumps(record) + "\n")
        log.flush()
    (root / "events" / name).touch()


def wait(name):
    deadline = time.monotonic() + 20
    while not (case_path() / "events" / name).exists():
        if time.monotonic() > deadline:
            raise TimeoutError(f"missing deterministic barrier {name}")
        time.sleep(0.01)


def configuration():
    root = case_path()
    revision = os.environ["TRIAL_REVISION"]
    mode = os.environ["TRIAL_CASE"]
    extra = mode in {"serial-extra-method", "raw-extra-method", "failed-overlap"} and revision == "v2"
    did = "service : { value : () -> (nat64) query;"
    if extra:
        did += " set_summary : (text) -> ();"
    return root, revision, mode, did + " }\n"


def fake_cargo(arguments):
    root, revision, mode, did = configuration()
    package_id = f"path+file://{root / 'app'}#trial-app@0.1.0"
    library = {"name": "trial_library", "crate_types": ["cdylib", "rlib"]}
    if arguments[0] == "metadata":
        package = {"id": package_id, "name": "trial-app", "manifest_path": str(root / "app/Cargo.toml"),
                   "targets": [library]}
        print(json.dumps({"packages": [package], "workspace_members": [package_id],
                          "workspace_default_members": [package_id]}))
        return 0
    package = arguments[arguments.index("--package") + 1]
    target = arguments[arguments.index("--target") + 1]
    if package == "cdk-rsx-wasm":
        if mode in RAW_CASES and revision == "v1":
            event("v1-waiting-for-tool")
            wait("v2-wasm-built")
        print(json.dumps({"reason": "compiler-artifact", "target": {"name": "cdk-rsx-wasm"},
                          "executable": str(root / "sdk/bin/cdk-rsx-wasm")}))
        return 0
    if target == HOST and revision == "v2":
        if mode in RAW_CASES:
            wait("v1-wasm-built")
        elif mode == "shared-output":
            wait("v1-before-final-check")
        elif mode == "failed-overlap":
            event("v2-entered-native")  # build-app already invalidated its marker.
            wait("v1-native-built")
    if target == WASM and mode == "failed-overlap" and revision == "v2":
        event("v2-wasm-failed")
        print(json.dumps({"reason": "build-finished", "success": False}))
        return 101
    target_dir = Path(os.environ["CARGO_TARGET_DIR"])
    target_dir.mkdir(parents=True, exist_ok=True)
    with (target_dir / ".fake-cargo-lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if target == HOST:
            # The real native probe shows feature-specific rmeta paths and a
            # shared top-level rlib. Never model different features as sharing
            # an rmeta path: pinned Rust actually rejects that mixed pair.
            rmeta = target_dir / HOST / "release/build/trial-app" / revision / "out/libtrial_library.rmeta"
            rlib = target_dir / HOST / "release/libtrial_library.rlib"
            payload = json.dumps({"did": did, "revision": revision})
            for path in (rmeta, rlib):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(payload)
            files = [str(rlib), str(rmeta)]
            event(f"{revision}-native-built", filenames=files)
        else:
            raw = target_dir / WASM / "release/trial_library.wasm"
            raw.parent.mkdir(parents=True, exist_ok=True)
            raw.write_bytes((root / "fixtures" / f"{revision}.wasm").read_bytes())
            files = [str(raw)]
            event(f"{revision}-wasm-built", filenames=files)
        print(json.dumps({"reason": "compiler-artifact", "package_id": package_id, "target": library,
                          "filenames": files, "features": ["revision-two"] if revision == "v2" else [],
                          "profile": {"opt_level": "3", "debuginfo": 0, "debug_assertions": False}}))
        print(json.dumps({"reason": "build-finished", "success": True}))
    if mode == "failed-overlap" and revision == "v1" and target == HOST:
        wait("v2-entered-native")
    return 0


def fake_rustc(arguments):
    root, revision, mode, _ = configuration()
    if arguments == ["-Vv"]:
        print(f"rustc native-descriptor-stub\nhost: {HOST}")
        return 0
    if mode == "failed-overlap" and revision == "v2":
        wait("v1-success")
    paths = [Path(arg.removeprefix("rsx_app=")) for arg in arguments if arg.startswith("rsx_app=")]
    saved = [json.loads(path.read_text()) for path in paths]
    if saved[0]["revision"] != saved[1]["revision"]:
        print("fake rustc: mismatched native revision (real probe rejects with E0464)", file=sys.stderr)
        return 1
    executable = Path(arguments[arguments.index("-o") + 1])
    executable.write_text("#!/usr/bin/env python3\nprint(" + repr(saved[0]["did"]) + ", end='')\n")
    executable.chmod(0o755)
    event(f"{revision}-descriptor-linked", descriptor_revision=saved[0]["revision"])
    return 0


def fake_tool(arguments):
    _, revision, mode, _ = configuration()
    if mode == "shared-output" and revision == "v1" and arguments[0] == "check-candid":
        event("v1-before-final-check")
        wait("v2-success")
    event(f"{revision}-tool-{arguments[0]}")
    return subprocess.run([str(REAL_TOOL), *arguments]).returncode


def worker():
    spec = importlib.util.spec_from_file_location("original_build_app", SDK / "tools/build-app.py")
    builder = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(builder)
    builder.SDK = case_path() / "sdk"
    revision = os.environ["TRIAL_REVISION"]
    stem = "shared" if os.environ["TRIAL_CASE"] in {"shared-output", "failed-overlap"} else revision
    sys.argv = ["build-app.py", "--manifest-path", str(case_path() / "app/Cargo.toml"),
                "--out-dir", str(case_path() / "out"), "--name", stem, "--offline", "--locked"]
    if revision == "v2":
        sys.argv.extend(["--features", "revision-two"])
    builder.main()
    event(f"{revision}-success")


def checksum_errors(output, stem):
    marker = output / f"{stem}.SHA256SUMS"
    if not marker.exists():
        return None
    errors = []
    for line in marker.read_text().splitlines():
        expected, filename = line.split("  ", 1)
        if hashlib.sha256((output / filename).read_bytes()).hexdigest() != expected:
            errors.append(filename)
    return errors


def run_case(evidence, mode):
    root = evidence / mode
    for relative in ("events", "fixtures", "sdk/bin", "sdk/.cargo", "app", "out"):
        (root / relative).mkdir(parents=True)
    for relative in ("rust-toolchain.toml", ".cargo/config.toml"):
        shutil.copyfile(SDK / relative, root / "sdk" / relative)
    (root / "sdk/Cargo.toml").write_text("[workspace]\n")
    (root / "app/Cargo.toml").write_text("[package]\nname='trial-app'\nversion='0.1.0'\n")
    for executable in ("rustup", "rustc", "cargo", "cdk-rsx-wasm"):
        (root / "sdk/bin" / executable).symlink_to(Path(__file__).resolve())
    for rev in (1, 2):
        extra = mode in {"serial-extra-method", "raw-extra-method", "failed-overlap"} and rev == 2
        (root / "fixtures" / f"v{rev}.wasm").write_bytes(fixture(rev, extra))
    processes = []
    logs = []
    codes = []
    try:
        for revision in ("v1", "v2"):
            env = dict(os.environ, TRIAL_REVISION=revision, TRIAL_CASE=mode, TRIAL_PATH=str(root),
                       CARGO_HOME=str(root / "cargo-home"), TMPDIR=str(root / "tmp"),
                       CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0", PYTHONDONTWRITEBYTECODE="1")
            target_name = f"target-{revision}" if mode in {"shared-output", "failed-overlap"} else "target"
            env["CARGO_TARGET_DIR"] = str(root / target_name)
            env["PATH"] = str(root / "sdk/bin") + os.pathsep + env["PATH"]
            log = (root / f"{revision}.log").open("w")
            logs.append(log)
            process = subprocess.Popen([sys.executable, str(Path(__file__).resolve()), "--worker"],
                                       env=env, stdout=log, stderr=subprocess.STDOUT)
            processes.append(process)
            if mode == "serial-extra-method":
                codes.append(process.wait(timeout=25))
        if mode != "serial-extra-method":
            codes = [process.wait(timeout=25) for process in processes]
    finally:
        for process in processes:
            if process.poll() is None:
                process.kill()
                process.wait()
        for log in logs:
            log.close()
    stem = "shared" if mode in {"shared-output", "failed-overlap"} else "v1"
    output = root / "out"
    prepared = output / f"{stem}.wasm"
    receipt = output / f"{stem}.build.json"
    result = {
        "case": mode, "exit_codes_v1_v2": codes, "output_stem": stem,
        "prepared_revision": ("v2" if b"revision-two" in prepared.read_bytes() else "v1") if prepared.exists() else None,
        "receipt_features": json.loads(receipt.read_text())["features"] if receipt.exists() else None,
        "success_marker_exists": (output / f"{stem}.SHA256SUMS").exists(),
        "checksum_errors": checksum_errors(output, stem),
        "events": [json.loads(line) for line in (root / "events.jsonl").read_text().splitlines()],
    }
    if mode == "serial-extra-method":
        assert codes == [0, 0] and result["prepared_revision"] == "v1" and result["checksum_errors"] == []
    elif mode == "raw-extra-method":
        assert codes == [1, 0] and not result["success_marker_exists"]
        assert "Candid methods/modes differ" in (root / "v1.log").read_text()
    elif mode in {"raw-same-api", "shared-output"}:
        assert codes == [0, 0] and result["prepared_revision"] == "v2"
        assert result["receipt_features"] == [] and result["checksum_errors"] == []
    elif mode == "failed-overlap":
        assert codes == [0, 1] and result["success_marker_exists"]
        assert result["checksum_errors"] == ["shared.did"]
    (root / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return {key: value for key, value in result.items() if key != "events"}


def main():
    executable = Path(sys.argv[0]).name
    if executable == "rustup":
        print(case_path() / "sdk/bin/rustc")
        return
    if executable == "cargo":
        raise SystemExit(fake_cargo(sys.argv[1:]))
    if executable == "rustc":
        raise SystemExit(fake_rustc(sys.argv[1:]))
    if executable == "cdk-rsx-wasm":
        raise SystemExit(fake_tool(sys.argv[1:]))
    if sys.argv[1:] == ["--worker"]:
        worker()
        return
    if not REAL_TOOL.is_file():
        raise SystemExit(f"existing native tool required: {REAL_TOOL}")
    Path(__file__).chmod(0o755)
    evidence_root = LANE / "evidence"
    evidence_root.mkdir(exist_ok=True)
    evidence = Path(tempfile.mkdtemp(prefix="interleavings-", dir=evidence_root))
    summary = [run_case(evidence, mode) for mode in (
        "serial-extra-method", "raw-extra-method", "raw-same-api", "shared-output", "failed-overlap")]
    report = {"evidence": str(evidence), "production_builder_sha256": hashlib.sha256(
        (SDK / "tools/build-app.py").read_bytes()).hexdigest(),
        "real_wasm_tool_sha256": hashlib.sha256(REAL_TOOL.read_bytes()).hexdigest(), "cases": summary}
    (evidence / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    (evidence_root / "latest-interleavings.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
