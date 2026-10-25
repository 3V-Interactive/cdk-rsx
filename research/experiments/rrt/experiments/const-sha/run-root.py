#!/usr/bin/env python3
"""Small native-root CTFE comparison; never builds Wasm or changes registry code."""
from pathlib import Path
import hashlib
import json
import os
import resource
import statistics
import struct
import subprocess
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = ROOT / "rrt/tmp/const-sha"
MANIFEST = HERE / "actual-root/Cargo.toml"
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
HOST = os.environ["ICRUSTMEM_HOST_TARGET"]
ENV = dict(os.environ, CARGO_BUILD_JOBS="16", CARGO_INCREMENTAL="0",
           CARGO_BUILD_TARGET=HOST, CARGO_ENCODED_RUSTFLAGS="", RUSTFLAGS="",
           CARGO_PROFILE_RELEASE_LTO="thin", CARGO_PROFILE_RELEASE_CODEGEN_UNITS="1",
           CARGO_PROFILE_RELEASE_OPT_LEVEL="3", CARGO_PROFILE_RELEASE_DEBUG="0",
           CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="false",
           CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS="false", CARGO_PROFILE_RELEASE_PANIC="unwind",
           CARGO_UNSTABLE_CHECKSUM_FRESHNESS="true", CARGO_BUILD_FINGERPRINT="content")
assert ROOT.joinpath("ver1/crates/cdk-rsx-store").is_dir()
assert TARGET == Path("/srv/shared/code/icrustmem/rrt/tmp/perf-round2/targets/const-sha")
OUT.mkdir(parents=True, exist_ok=True)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def snapshot():
    files = []
    for folder in [ROOT / "ver1/crates", HERE]:
        files += [p for p in folder.rglob("*") if p.is_file()
                  and p.suffix in {".rs", ".toml", ".lock", ".py"}
                  and not {"selected", "target", "__pycache__"}.intersection(p.relative_to(folder).parts)]
    files += [ROOT / "ver1/rust-toolchain.toml", ROOT / "ver1/.cargo/config.toml"]
    return {str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in sorted(set(files))}


BEFORE = snapshot()
rows = []
baseline = None


def invoke(command, stem, timeout=120):
    start = time.monotonic()
    cpu_before = resource.getrusage(resource.RUSAGE_CHILDREN)
    with (OUT / (stem + ".stdout")).open("w") as stdout, (OUT / (stem + ".stderr")).open("w") as stderr:
        result = subprocess.run(command, cwd=ROOT, env=ENV, stdout=stdout, stderr=stderr, timeout=timeout)
    cpu_after = resource.getrusage(resource.RUSAGE_CHILDREN)
    row = {"command": command, "wall_seconds": time.monotonic() - start,
           "child_user_seconds": cpu_after.ru_utime - cpu_before.ru_utime,
           "child_system_seconds": cpu_after.ru_stime - cpu_before.ru_stime,
           "exit": result.returncode, "log_stem": stem}
    assert result.returncode == 0, row
    return row


def run(mode, label, measured):
    global baseline
    source = HERE / mode / "src/sha.rs"
    selected = HERE / "selected/src/sha.rs"
    selected.write_bytes(source.read_bytes())
    clean = invoke(["cargo", "clean", "--manifest-path", str(MANIFEST), "--release", "--target", HOST,
                    "-p", "cdk-rsx-store", "-p", "const-sha-root-fixture"], label + "-clean")
    command = ["cargo", "build", "--manifest-path", str(MANIFEST), "--release", "--target", HOST,
               "--locked", "--offline", "--message-format=json-render-diagnostics"]
    row = invoke(command, label + "-compile")
    artifacts = [json.loads(line) for line in (OUT / (label + "-compile.stdout")).read_text().splitlines()
                 if line.startswith("{") and json.loads(line).get("reason") == "compiler-artifact"]
    required = [item for item in artifacts if item["target"]["name"] in {"cdk_rsx_store", "const_sha_root_fixture"}]
    assert len(required) == 2 and all(not item["fresh"] for item in required)
    output = subprocess.check_output([str(TARGET / HOST / "release/const-sha-root-fixture")], text=True)
    (OUT / (label + "-identities.txt")).write_text(output)
    parsed = dict(line.split(" ", 1) for line in output.splitlines())
    domain = b"probe\0domain"
    prefix = b"icrustmem.contract.v1" + struct.pack("<Q", len(domain)) + domain + struct.pack("<QQ", 7, 8192)
    expected = prefix + struct.pack("<QQ", 1, 3) + struct.pack("<Q", 3) + b"\0\x01\xff" + bytes([0xa7]) * 32 + struct.pack("<Q", 0x1020304050607080)
    assert parsed["framed"] == sha(expected)
    assert parsed["none"] == sha(prefix + struct.pack("<QQ", 0, 0))
    assert parsed["abc"] == sha(b"abc")
    assert parsed["graph_limits"] == "256 16384"
    if baseline is None:
        baseline = parsed
    assert parsed == baseline, "root/module/value/object/framing/DID identity changed"
    assert snapshot() == BEFORE, "non-selected source changed"
    assert selected.read_bytes() == source.read_bytes()
    row.update(mode=mode, measured=measured, clean=clean,
               selected_sha256=sha(source.read_bytes()), output_sha256=sha(output.encode()),
               fresh_required=[{"target": item["target"]["name"], "fresh": item["fresh"]} for item in required])
    rows.append(row)
    (OUT / "root-progress.json").write_text(json.dumps({"rows": rows, "sources": BEFORE}, indent=2) + "\n")
    print(json.dumps({k: row[k] for k in ["mode", "measured", "wall_seconds", "child_user_seconds", "child_system_seconds", "fresh_required"]}), flush=True)


try:
    run("control", "warmup", False)
    for index, mode in enumerate(["control", "fixed-shifts", "fixed-shifts", "control"]):
        run(mode, f"trial-{index}", True)
    medians = {mode: statistics.median(r["wall_seconds"] for r in rows if r["measured"] and r["mode"] == mode)
               for mode in ["control", "fixed-shifts"]}
    receipt = {"passed": True, "scope": "Small native actual-root compile screen, not runtime performance or full application/canonical qualification",
               "source_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
               "toolchain": subprocess.check_output(["rustc", "-Vv"], env=ENV, text=True),
               "rows": rows, "sources": BEFORE, "identities": baseline,
               "median_wall_seconds": medians, "change_percent": 100 * (medians["fixed-shifts"] / medians["control"] - 1),
               "native_target": str(TARGET), "environment": {name: ENV[name] for name in ["CARGO_BUILD_JOBS", "CARGO_BUILD_FINGERPRINT", "CARGO_UNSTABLE_CHECKSUM_FRESHNESS", "CARGO_INCREMENTAL"]}}
    (OUT / "root-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"passed": True, "median_wall_seconds": medians, "change_percent": receipt["change_percent"]}), flush=True)
finally:
    (HERE / "selected/src/sha.rs").write_bytes((HERE / "control/src/sha.rs").read_bytes())
