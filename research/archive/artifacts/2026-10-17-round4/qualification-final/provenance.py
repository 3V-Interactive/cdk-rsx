#!/usr/bin/env python3
"""Check the frozen source/artifacts and record the exact qualification executables."""
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def entry(path):
    data = path.read_bytes()
    return {
        "path": str(path.relative_to(ROOT)),
        "sha256": digest(data),
        "bytes": len(data),
    }


sources = json.loads((HERE / "source.json").read_text())
with tarfile.open(HERE / "source.tar.gz") as archive:
    for relative, expected in sources.items():
        assert digest((ROOT / relative).read_bytes()) == expected, relative
        assert digest(archive.extractfile(relative).read()) == expected, relative

guards = {}
artifacts = {}
for label, directory in (("apps", "ic-apps"), ("ic", "ic")):
    target = ROOT / "ver1/target" / directory
    before = target / "source-before-build.sha256"
    after = target / "source-after-build.sha256"
    assert before.read_bytes() == after.read_bytes()
    assert before.read_bytes() == (HERE / "source-build.sha256").read_bytes()
    guards[label] = {
        "source_inputs": len(before.read_text().splitlines()),
        "before": entry(before),
        "after": entry(after),
    }
    with tarfile.open(HERE / f"{label}-artifacts.tar.gz") as archive:
        for line in (target / "SHA256SUMS").read_text().splitlines():
            expected, relative = line.split("  ", 1)
            path = ROOT / "ver1" / relative
            artifact = entry(path)
            assert artifact["sha256"] == expected, relative
            archived = archive.extractfile(str(Path(relative).relative_to("target")))
            assert digest(archived.read()) == expected, relative
            artifacts[artifact["path"]] = artifact
    result = json.loads((HERE / f"{label}-report.json").read_text())
    assert result["provenance_checked_before_execution_and_report"] is True
    assert result["artifact_sha256"] == (target / "SHA256SUMS").read_text()
    if label == "apps":
        assert result["source_manifest_sha256"] == digest(before.read_bytes())
        harnesses = result["harness_sha256"]
    else:
        assert result["source_sha256"] == before.read_text()
        harnesses = result["qualification_harness_sha256"]
    for filename, expected in harnesses.items():
        assert sources[f"ver1/tests/{label}/src/{filename}"] == expected

server = ROOT / "ver1/tmp/pocketic16/pocket-ic"
report = {
    "baseline_commit": subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip(),
    "qualification_source": entry(HERE / "source.json"),
    "source_files": len(sources),
    "source_archive_and_live_hashes_match_after_execution": True,
    "source_build_guards": guards,
    "executables": {
        label: entry(HERE / f"{label}-runner.bin") for label in ("apps", "ic")
    },
    "pocket_ic": entry(server),
    "pocket_ic_version": subprocess.check_output(
        [str(server), "--version"], text=True
    ).strip(),
    "installed_wasm_count": sum(path.endswith(".wasm") for path in artifacts),
    "artifacts": artifacts,
    "evidence": {
        path.name: entry(path)
        for path in sorted(HERE.iterdir())
        if path.is_file() and path.name != "execution-provenance.json"
    },
    "environment": {
        "CARGO_INCREMENTAL": "0",
        "build_target_directory": "ver1/target",
        "compiler": "nightly-2026-10-15",
    },
    "scope": (
        "Round4 selected Radix inline fixed values, specialized keyless value traversal and private-release admission reuse; existing13 app/IC Wasms requalified against the exact selected source. Reused new-collection lifecycle/conversion qualification and the dedicated pooled/inline-value boundary probe have separate artifact and execution receipts. "
        "The separate full operation benchmark matrix has its own source freeze, "
        "artifacts, executions and reports."
    ),
}
assert report["installed_wasm_count"] == 13
assert len(artifacts) == 51
(HERE / "execution-provenance.json").write_text(json.dumps(report, indent=2) + "\n")
print(f"PASS: {len(sources)} frozen inputs; 51 artifacts; 13 Wasms; exact runners/server")
