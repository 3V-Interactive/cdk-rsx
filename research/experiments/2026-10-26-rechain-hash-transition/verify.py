#!/usr/bin/env python3
"""Verify frozen evidence and independent SHA vectors; never build or mutate source."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent

def sha(data):
    return hashlib.sha256(data).hexdigest()

def load(name):
    return json.loads((ROOT / name).read_text())

def pattern(length):
    return bytes(i % 251 for i in range(length))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--git-repo", type=Path, help="Optionally verify frozen Git objects, never the current working tree")
    args = parser.parse_args()
    sums = {}
    for line in (ROOT / "SHA256SUMS").read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert sha((ROOT / name).read_bytes()) == digest, name
        sums[name] = digest
    files = {str(p.relative_to(ROOT)) for p in ROOT.rglob("*") if p.is_file() and p.name != "SHA256SUMS"}
    assert files == set(sums), "SHA256SUMS must cover every packet file"
    copies = load("copy-manifest.json")["copied_files"]
    for row in copies:
        data = (ROOT / row["path"]).read_bytes()
        assert len(data) == row["bytes"] and sha(data) == row["sha256"], row["path"]
    receipt = load("native/qualification.json")
    assert sha((ROOT / "native/qualification.json").read_bytes()) == "a3b053fff2c9a181d9d88492be93ae558ea5e50bc1a9a28c6510562dc1c2934d"
    assert (ROOT / "native/toolchain.txt").read_text() == receipt["toolchain"]
    assert load("native/certification-proof.json") == receipt["certification"]
    for name, field in [("root-manifests.patch", "root_manifests_patch_sha256"), ("root-lockfiles.patch", "root_locks_patch_sha256")]:
        assert sha((ROOT / "native" / name).read_bytes()) == receipt[field], name
    total = receipt["certification"]["tests_passed"]
    checks = [("certification", receipt["certification"])]
    for row in receipt["test_results"]:
        total += row["unit_tests_passed"] + row["doctests_passed"]
        checks.append((row["workspace"], row))
    assert total == 138
    for name, row in checks:
        log = (ROOT / "native" / (name + "-native.log")).read_bytes()
        lock = (ROOT / "native" / (name + "-Cargo.lock")).read_bytes()
        assert sha(log) == row["log_sha256"] and sha(lock) == row["lock_sha256"], name
        count = row.get("unit_tests_passed", row.get("tests_passed"))
        assert f"{count} passed; 0 failed" in log.decode(), name
        if row.get("doctests_passed"):
            assert f"{row['doctests_passed']} passed; 0 failed" in log.decode(), name
    identities = load("source-identities.json")
    patch = identities["source_patch"]
    assert sha((ROOT / patch["path"]).read_bytes()) == patch["sha256"]
    old = receipt["tested_source_files_sha256"]
    new = receipt["source_files_sha256"]
    differences = {name for name in old if old[name] != new[name]}
    archived = load("source/test-time-noncode-artifacts.json")["artifacts"]
    assert differences == set(archived) == set(identities["receipt_inventory_differences"])
    assert all(old[name] == new[name] for name in old if name.endswith((".rs", ".toml")))
    for name, row in archived.items():
        data = base64.b64decode(row["data"], validate=True)
        assert len(data) == row["bytes"] and sha(data) == row["sha256"] == old[name], name
    vectors = load("oracles/vectors.json")
    for row in vectors["certification"]:
        kind = row["node"]
        parts = {
            "empty": lambda: [],
            "fork": lambda: [bytes.fromhex(row["left_hex"]), bytes.fromhex(row["right_hex"])],
            "leaf": lambda: [pattern(row["data_mod251_length"])],
            "labeled": lambda: [pattern(row["label_mod251_length"]), bytes.fromhex(row["content_hex"])],
        }[kind]()
        domain = ("ic-hashtree-" + kind).encode()
        assert sha(bytes([len(domain)]) + domain + b"".join(parts)) == row["expected_hex"], row
    verified_sources = 0
    if args.git_repo:
        commit = receipt["frozen_commits"][-1]
        for name, digest in new.items():
            data = subprocess.check_output(["git", "-C", str(args.git_repo), "show", commit + ":" + name])
            assert sha(data) == digest, name
            verified_sources += 1
        for name, digest in receipt["certification"]["production_sources"].items():
            source_commit = commit if name.startswith("rrt/vendor/") else receipt["source_base"]
            data = subprocess.check_output(["git", "-C", str(args.git_repo), "show", source_commit + ":" + name])
            assert sha(data) == digest, name
            verified_sources += 1
        data = subprocess.check_output(["git", "-C", str(args.git_repo), "diff", "--binary", "--unified=0", receipt["source_base"], commit])
        assert sha(data) == patch["sha256"], "exact source patch export"
    print(json.dumps({"packet_files_verified": len(sums), "original_files_copied_exactly": len(copies), "native_checks_recorded": total, "independent_sha256_vectors_verified": len(vectors["certification"]), "frozen_git_source_hashes_verified": verified_sources, "builds_executed": 0}, indent=2))

if __name__ == "__main__":
    main()
