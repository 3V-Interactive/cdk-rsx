#!/usr/bin/env python3
"""Rehash canonical source/output closures and compare normalized source bytes."""
import argparse
import base64
import gzip
import hashlib
import json
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("control", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def audit(directory):
    manifest_path = directory / "manifest.json"
    manifest = json.loads(manifest_path.read_bytes())
    assert manifest["sourceUnchangedDuringBuild"]
    assert manifest["canonicalBuild"]["source_unchanged_during_build"]
    assert manifest["canonicalBuild"]["profile"] == {
        "lto": "thin", "codegen_units": 1, "opt_level": 3, "panic": "abort"}
    archive_path = directory / "reactor_cell.source-archive.json.gz"
    archive = json.loads(gzip.decompress(archive_path.read_bytes()))
    prefix = archive["recorded_build_root"].rstrip("/") + "/"
    source_rows = {row["path"].removeprefix(prefix): (row["bytes"], row["sha256"])
                   for row in manifest["sources"]}
    assert len(source_rows) == len(manifest["sources"])
    assert source_rows == {row["path"]: (row["bytes"], row["sha256"])
                           for row in archive["files"]}
    for row in archive["files"]:
        content = base64.b64decode(row["contents_base64"])
        assert len(content) == row["bytes"] and sha(content) == row["sha256"]
    outputs = []
    for row in manifest["outputs"]:
        path = directory / Path(row["path"]).name
        content = path.read_bytes()
        assert len(content) == row["bytes"] and sha(content) == row["sha256"]
        outputs.append({"name": path.name, "bytes": len(content), "sha256": sha(content)})
    wasm = directory / "reactor_cell.wasm"
    raw = directory / "reactor_cell.raw.wasm"
    assert sha(wasm.read_bytes()) == manifest["wasmSha256"]
    assert sha(raw.read_bytes()) == manifest["canonicalBuild"]["raw_wasm_sha256"]
    return manifest, source_rows, {
        "directory": str(directory), "manifest_sha256": sha(manifest_path.read_bytes()),
        "factory_commit": manifest["commit"], "source_files": len(source_rows),
        "checked_outputs": len(outputs), "outputs": outputs,
        "installed_wasm": {"bytes": wasm.stat().st_size, "sha256": sha(wasm.read_bytes())},
        "raw_wasm": {"bytes": raw.stat().st_size, "sha256": sha(raw.read_bytes())},
        "features": manifest["features"], "server_sha256": manifest["server"]["sha256"],
        "source_unchanged_during_build": True,
        "compatibility": manifest["canonicalBuild"]["compatibility"],
    }


a, sources_a, summary_a = audit(args.control)
b, sources_b, summary_b = audit(args.candidate)
source_deltas = {path: {"control": sources_a.get(path), "candidate": sources_b.get(path)}
                 for path in sources_a.keys() | sources_b.keys()
                 if sources_a.get(path) != sources_b.get(path)}
output = {"status": "PASS", "scope": "Canonical artifact/source integrity only; no runtime performance claim.",
          "control": summary_a, "candidate": summary_b,
          "normalized_source_differences": source_deltas,
          "installed_wasm_change_percent": 100 * (summary_b["installed_wasm"]["bytes"]
              - summary_a["installed_wasm"]["bytes"]) / summary_a["installed_wasm"]["bytes"]}
args.output.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")
print(json.dumps({"status": "PASS", "control": summary_a["installed_wasm"],
                  "candidate": summary_b["installed_wasm"],
                  "source_differences": list(source_deltas),
                  "installed_wasm_change_percent": output["installed_wasm_change_percent"]}))
