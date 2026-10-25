#!/usr/bin/env python3
"""Snapshot the fixture, fingerprint SDK inputs, then use its canonical builder."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

lane = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("mode")
parser.add_argument("--sdk", type=Path, required=True)
parser.add_argument("--fail", action="store_true")
parser.add_argument("--versions", nargs="+", choices=("v1", "v2", "fail"), help="build only these revisions; defaults to v1/v2, plus fail with --fail")
parser.add_argument("--fixture", type=Path, default=Path("canister"), help="fixture directory relative to this lane, or an absolute directory")
parser.add_argument("--extra-features", default="", help="explicit research fixture features, applied to every selected revision")
args = parser.parse_args()
sdk = args.sdk.resolve()
fixture_source = (lane / args.fixture).resolve()
output = lane / "artifacts" / args.mode
app = output / "build-inputs"
app.mkdir(parents=True, exist_ok=True)
# A snapshot must neither merge old files nor preserve timestamps that let
# Cargo reuse another same-named research fixture's root artifacts.
if (app / "src").exists():
    shutil.rmtree(app / "src")
shutil.copytree(fixture_source / "src", app / "src", copy_function=shutil.copyfile)
shutil.copy2(fixture_source / "Cargo.lock", app / "Cargo.lock")
manifest = (fixture_source / "Cargo.toml").read_text()
for name in ("cdk-rsx", "cdk-rsx-store", "cdk-rsx-collections"):
    manifest = manifest.replace(f"../../../../../ver1/crates/{name}", str(sdk / "crates" / name))
manifest = manifest.replace("../../../../../ver1/examples/custom-collections", str(sdk / "examples/custom-collections"))
(app / "Cargo.toml").write_text(manifest)
frozen = output / "sdk-inputs.sha256"
subprocess.run(["python3", sdk / "tools/source-manifest.py", frozen], check=True)
before = frozen.read_bytes()
fixture = {str(p.relative_to(app)): hashlib.sha256(p.read_bytes()).hexdigest()
           for p in sorted(app.rglob("*")) if p.is_file()}
expected_endpoints = {name: mode for mode, name in re.findall(
    r"#\[cdk_rsx::(query|update)\]\s*fn\s+(\w+)", (app / "src/lib.rs").read_text())}
assert expected_endpoints, "fixture must declare ordinary typed endpoints"
package_name = re.search(r'(?m)^name\s*=\s*"([^"]+)"', manifest).group(1)
artifact_checks = {}
versions = args.versions or ("v1", "v2", *(("fail",) if args.fail else ()))
for placement in ("retained", "stable"):
    for version in versions:
        # Features and SDK checkouts share the Cargo target cache. Force both
        # native Candid descriptors and Wasm for this exact root source copy.
        for source in (app / "src").rglob("*"):
            if source.is_file():
                source.touch()
        (app / "Cargo.toml").touch()
        features = [f for f in args.extra_features.split(",") if f]
        if placement == "stable": features.append("stable")
        if version != "v1": features.append("revision-two")
        if version == "fail": features.append("fail-after-conversion")
        command = ["python3", sdk / "tools/build-app.py", "--manifest-path", app / "Cargo.toml",
                   "--out-dir", output, "--name", f"{placement}-{version}", "--offline", "--locked"]
        if features: command += ["--features", ",".join(features)]
        with (output / f"build-{placement}-{version}.log").open("w") as log:
            subprocess.run(command, check=True, stdout=log, stderr=subprocess.STDOUT)
        build_log = (output / f"build-{placement}-{version}.log").read_text()
        compiles = build_log.count(f"Compiling {package_name} v")
        assert compiles >= 2, f"expected fresh native and Wasm root compilation, observed {compiles}"
        did = (output / f"{placement}-{version}.did").read_text().split("service :", 1)[1]
        methods = list(re.finditer(r"(?m)^  (\w+)\s*:", did))
        actual_endpoints = {}
        for i, method in enumerate(methods):
            declaration = did[method.end():methods[i + 1].start() if i + 1 < len(methods) else len(did)]
            actual_endpoints[method.group(1)] = "query" if re.search(r"\)\s+query\s*;", declaration) else "update"
        assert actual_endpoints == expected_endpoints, (expected_endpoints, actual_endpoints)
        # build-app.py's cdk-rsx-wasm check-candid independently checks the
        # actual Wasm exports/modes and exact public Candid metadata bytes.
        artifact_checks[f"{placement}-{version}"] = {"fresh_root_compilations": compiles,
            "source_endpoint_inventory_matches": True, "wasm_exports_checked_by": "cdk-rsx-wasm check-candid"}
subprocess.run(["python3", sdk / "tools/source-manifest.py", output / "sdk-inputs-after.sha256"], check=True)
assert before == (output / "sdk-inputs-after.sha256").read_bytes(), "SDK changed while building"
evidence = lane / "evidence" / "build" / args.mode
evidence.mkdir(parents=True, exist_ok=True)
inventory_hash = hashlib.sha256(before).hexdigest()
inventory_path = lane / "evidence" / "sdk-inputs" / f"{inventory_hash}.sha256"
inventory_path.parent.mkdir(parents=True, exist_ok=True)
inventory_path.write_bytes(before)
reports = {}
report_prefixes = tuple(f"{placement}-{version}." for placement in ("retained", "stable") for version in versions)
for report in sorted(output.iterdir()):
    if report.is_file() and report.name.startswith(report_prefixes) and report.name.endswith((".json", ".did", ".toolchain.txt", ".SHA256SUMS")):
        reports[report.name] = json.loads(report.read_text()) if report.suffix == ".json" else report.read_text()
(evidence / "reports.json").write_text(json.dumps(reports, indent=2) + "\n")
for placement in ("retained", "stable"):
    for version in versions:
        name = f"build-{placement}-{version}.log"
        (evidence / f"{name}.gz").write_bytes(gzip.compress((output / name).read_bytes(), mtime=0))
result = {"sdk": str(sdk), "sdk_git_head": subprocess.check_output(["git", "-C", sdk, "rev-parse", "HEAD"], text=True).strip(), "fixture_source": str(fixture_source),
          "sdk_source_inventory_sha256": inventory_hash, "sdk_source_inventory_path": str(inventory_path.relative_to(lane)), "fixture_inputs": fixture, "built_versions": list(versions),
          "extra_fixture_features": args.extra_features,
          "expected_source_endpoints": expected_endpoints, "fresh_artifact_checks": artifact_checks,
          "artifacts": {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(output.glob("*.wasm"))}}
if (sdk / "RESEARCH_SDK.json").exists():
    result["research_sdk_snapshot_provenance"] = json.loads((sdk / "RESEARCH_SDK.json").read_text())
(lane / f"{args.mode}-build.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result, indent=2))
