#!/usr/bin/env python3
"""Reuse exact baseline direct-control samples without changing original evidence."""
import argparse
import hashlib
import json
from pathlib import Path


# This fixture's direct implementations share only these Ashroot definitions;
# database/index/backend/schema implementation changes are the work measured.
SHARED_FILES = {
    "benches/ashroot-overhead/" + name
    for name in ("Cargo.toml", "Cargo.lock", "build.py", "cases.json", "oracle.mjs", "run.mjs")
} | {
    "cdk-rsx/ver1/crates/cdk-rsx-ashroot/" + name
    for name in ("Cargo.toml", "src/lib.rs", "src/key.rs", "src/macros.rs", "src/planner.rs")
}
ASHROOT_PREFIX = "cdk-rsx/ver1/crates/cdk-rsx-ashroot/"
SHARED_PREFIXES = ("cdk-rsx/", "benches/ashroot-overhead/src/")
BUILD_SETTINGS = ("toolchain", "target", "profile", "rustflags", "cargo_profile",
                  "wasm_tool_sha256", "runtime")
SCOPE = ("Exact existing samples, states, traces and immutable binaries; no rebuild or fresh-run claim. "
         "The fixed shared-source/build-setting check establishes reuse applicability for this fixture, "
         "not identical code generation from a hypothetical direct rebuild against changed Ashroot.")


def record(path):
    path = Path(path).resolve()
    raw = path.read_bytes()
    return {"path": str(path), "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def matrix(path, expected=None):
    receipt = record(path)
    if expected:
        assert receipt == expected, ("source artifact matrix changed", path)
    value = json.loads(Path(receipt["path"]).read_bytes())
    assert value["format"] == "ashroot-overhead-artifacts-v1", path
    assert value["completedUtc"] and all(b["exitCode"] == 0 for b in value["builds"]), path
    return value, receipt


def manifest(value, engine, role, version, expected=None):
    entry = value["engines"][engine][role][version]
    stem = Path(entry if isinstance(entry, str) else entry["stem"]).resolve()
    receipt = record(str(stem) + ".manifest.json")
    if expected:
        assert stem == Path(expected["stem"]).resolve()
        assert receipt["path"] == str(Path(expected["manifest"]).resolve())
        assert receipt["sha256"] == expected["manifestSha256"], receipt["path"]
    result = json.loads(Path(receipt["path"]).read_bytes())
    assert result["format"] == "cdk-rsx-typed-root-artifacts-v1", receipt["path"]
    assert result["sourceUnchangedDuringBuild"] is True, receipt["path"]
    assert result["canonicalBuild"]["source_unchanged_during_build"] is True, receipt["path"]
    assert result["commit"] == value["source"]["newstackHead"], receipt["path"]
    assert "counted" not in result["features"], receipt["path"]
    wasm = record(str(stem) + ".wasm")
    assert wasm["sha256"] == result["wasmSha256"], wasm["path"]
    if expected:
        assert wasm["sha256"] == expected["wasmSha256"], wasm["path"]
    return result, receipt


def closure(value):
    root = Path(value["canonicalBuild"]["manifest_path"]).parents[2]
    assert Path(value["canonicalBuild"]["manifest_path"]).relative_to(root).as_posix() == \
        "benches/ashroot-overhead/Cargo.toml"
    selected = {}
    for source in value["sources"]:
        path = Path(source["path"])
        name = path.relative_to(root).as_posix() if path.is_relative_to(root) else str(path)
        # Effective Cargo configuration outside the checkout is also an input.
        if path.is_relative_to(root) and name not in SHARED_FILES and (
                name.startswith(ASHROOT_PREFIX) or not name.startswith(SHARED_PREFIXES)):
            continue
        assert name not in selected, ("duplicate source input", name)
        selected[name] = {"bytes": source["bytes"], "sha256": source["sha256"]}
    assert SHARED_FILES <= selected.keys(), ("missing required shared input", SHARED_FILES - selected.keys())
    assert any(p.startswith("cdk-rsx/") for p in selected)
    assert any(p.startswith("benches/ashroot-overhead/src/") for p in selected)
    return selected


def settings(value):
    return {"compiler": value["compiler"], **{k: value["canonicalBuild"][k] for k in BUILD_SETTINGS},
            "features": sorted(set(value["features"]) - {"reference", "flat"})}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("runs",nargs="+",type=Path)
    p.add_argument("--variant",required=True)
    p.add_argument("--output",required=True,type=Path)
    p.add_argument("--against-artifacts", required=True, action="append", type=Path,
                   help="Candidate artifact matrix; repeat for disjoint engine/version shards")
    args=p.parse_args()
    candidates = {}
    for path in args.against_artifacts:
        value, receipt = matrix(path)
        for engine, roles in value["engines"].items():
            for version in roles["ashroot"]:
                key = (engine, version)
                assert key not in candidates, ("duplicate candidate engine/version", key)
                candidate, artifact = manifest(value, engine, "ashroot", version)
                assert not {"reference", "flat"} & set(candidate["features"]), artifact["path"]
                candidates[key] = (value, receipt, candidate, artifact)
    sources = []
    compared = set()
    # Complete applicability checks before composing any output files.
    for path in args.runs:
        path = path.resolve()
        source_receipt = record(path)
        source = json.loads(path.read_bytes())
        assert source["format"] == "ashroot-overhead-run-v1" and not source.get("failures")
        source_matrix, source_matrix_receipt = matrix(source["provenance"]["artifactMatrix"]["path"],
                                                      source["provenance"]["artifactMatrix"])
        audits = []
        for identity, artifact in source["artifacts"].items():
            engine, role, version = identity.split(":")
            if role not in ("reference", "flat"):
                continue
            baseline, baseline_receipt = manifest(source_matrix, engine, role, version, artifact)
            candidate_matrix, candidate_matrix_receipt, candidate, candidate_receipt = candidates[(engine, version)]
            sdk = source_matrix["source"]["sdkHead"]
            assert sdk == source["provenance"]["sdkHead"] == candidate_matrix["source"]["sdkHead"], identity
            before, after = closure(baseline), closure(candidate)
            changed = sorted(k for k in before.keys() | after.keys() if before.get(k) != after.get(k))
            assert not changed, ("shared control inputs changed", identity, changed)
            assert settings(baseline) == settings(candidate), ("control build settings changed", identity)
            compared.add((engine, version))
            audits.append({"artifact": identity, "candidateArtifact": f"{engine}:ashroot:{version}",
                "sourceMatrix": source_matrix_receipt, "candidateMatrix": candidate_matrix_receipt,
                "sourceManifest": baseline_receipt, "candidateManifest": candidate_receipt,
                "sdkHead": sdk, "sharedInputs": len(before), "sharedClosureSha256": digest(before),
                "buildSettingsSha256": digest(settings(baseline))})
        assert audits, ("source run has no direct-control artifacts", path)
        sources.append((path, source_receipt, source, audits))
    assert compared == candidates.keys(), ("candidate engine/version without baseline controls", candidates.keys() - compared)
    args.output.mkdir(parents=True,exist_ok=False)
    receipts=[]
    for number,(path,source_receipt,source,audits) in enumerate(sources,1):
        rows=[r for r in source["measurements"] if r["role"] in ("reference","flat")]
        assert rows and all(r["status"] in ("PASS","NOT_APPLICABLE") for r in rows)
        for row in rows:
            if row["status"]=="PASS":
                assert Path(row["state"]["path"]).is_file() and Path(row["trace"]["path"]).is_file()
        receipt={**source_receipt,
            "variant":source.get("variant"),"samples":len(rows),
            "scope":SCOPE,"applicability":{"status":"PASS","comparisons":audits}}
        result={**source,"variant":args.variant,"status":"INCOMPLETE","measurements":rows,
            "artifacts":{key:value for key,value in source["artifacts"].items()
                if key.split(":")[1] in ("reference","flat")},
            "scope":{**source["scope"],"roles":["reference","flat"],"completeMatrix":False},
            "provenance":{**source["provenance"],"reusedControlSource":receipt}}
        output=args.output/f"controls-{number:02d}.json"
        data=(json.dumps(result,indent=2)+"\n").encode();output.write_bytes(data)
        receipts.append({**receipt,"composedPath":str(output.resolve()),
            "composedSha256":hashlib.sha256(data).hexdigest()})
    (args.output/"receipt.json").write_text(json.dumps({"format":"ashroot-exact-control-reuse-v2",
        "variant":args.variant,"scope":SCOPE,"sharedFiles":sorted(SHARED_FILES),
        "sharedPrefixes":list(SHARED_PREFIXES),"buildSettings":["compiler",*BUILD_SETTINGS,"features"],
        "sources":receipts},indent=2)+"\n")
    print(json.dumps({"status":"COMPOSED_PARTIAL_PROFILE","files":len(receipts)}))
if __name__=="__main__":main()
