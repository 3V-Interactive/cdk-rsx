#!/usr/bin/env python3
"""Archive existing fake-process evidence; never run tests or modify working trees."""

import base64
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import zlib

LANE = Path(__file__).resolve().parent
REPO = LANE.parents[3]
INVESTIGATION = LANE.parent.parent / "2026-10-17-trial-investigation/builder"
EMPTY_SHA256 = hashlib.sha256(b"").hexdigest()
IGNORE_PATTERNS = [
    "/research/experiments/2026-10-17-trial-fixes/builder/fake-tests/",
    "/research/experiments/2026-10-17-trial-fixes/builder/fake-tests-02/",
    "/research/experiments/2026-10-17-trial-investigation/builder/evidence/interleavings-*/*/sdk/bin/",
]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sdk_snapshot():
    path = LANE.parent / "source-frozen.json"
    frozen = json.loads(path.read_bytes())
    changes = {name: sha((REPO / name).read_bytes()) for name, expected in frozen["files"].items()
               if sha((REPO / name).read_bytes()) != expected}
    if changes:
        raise ValueError(f"frozen SDK source differs before/after evidence curation: {changes}")
    return {"manifest": str(path.relative_to(REPO)), "manifest_sha256": sha(path.read_bytes()),
            "sdk_source_id": frozen["sdk_source_id"], "source_file_count": len(frozen["files"]), "changed_files": changes}


def inventory(folder):
    files, links = {}, {}
    for base, dirs, names in os.walk(folder, followlinks=False):
        dirs.sort()
        names.sort()
        for name in [*dirs, *names]:
            path = Path(base) / name
            relative = str(path.relative_to(folder))
            if path.is_symlink():
                links[relative] = {"link_text": os.readlink(path), "exists": path.exists()}
            elif path.is_file():
                files[relative] = {"bytes": path.read_bytes(), "mode": stat.S_IMODE(path.stat().st_mode)}
        dirs[:] = [name for name in dirs if not (Path(base) / name).is_symlink()]
    return dict(sorted(files.items())), dict(sorted(links.items()))


def main():
    before_sdk = sdk_snapshot()
    blobs, blob_ids = [], {}

    def blob(data):
        digest = sha(data)
        if digest not in blob_ids:
            value = {"sha256": digest, "bytes": len(data)}
            try:
                value["utf8"] = data.decode("utf-8")
            except UnicodeDecodeError:
                value["base64"] = base64.b64encode(data).decode("ascii")
            packed = base64.b64encode(zlib.compress(data, 9)).decode("ascii")
            if len(packed) + 32 < len(json.dumps(value, ensure_ascii=True)) - 100:
                value.pop("utf8", None)
                value.pop("base64", None)
                value["zlib_base64"] = packed
            blob_ids[digest] = len(blobs)
            blobs.append(value)
        return blob_ids[digest]

    runs, captured = [], {}
    totals = {"test_cases": 0, "regular_files": 0, "regular_file_bytes": 0, "zero_byte_files": 0,
              "zero_event_marker_files": 0, "events_jsonl_files": 0, "event_records": 0, "symlinks": 0}
    for directory, log_name in (("fake-tests", "tests.log"), ("fake-tests-02", "tests-02.log")):
        suite_log = (LANE / log_name).read_bytes()
        suite_text = suite_log.decode("utf-8")
        failed_methods = sorted(set(re.findall(r"^FAIL: (\w+) ", suite_text, re.MULTILINE)))
        summary = re.search(r"Ran (\d+) tests in ([\d.]+)s", suite_text)
        suite = {"log": log_name, "log_blob": blob(suite_log), "tests_run": int(summary[1]),
                 "elapsed_seconds": float(summary[2]), "result": "passed" if suite_text.rstrip().endswith("OK") else "failed",
                 "failed_methods": failed_methods, "failure_occurrences": len(re.findall(r"^FAIL: ", suite_text, re.MULTILINE))}
        cases = []
        for case in sorted((LANE / directory).iterdir()):
            if not case.is_dir() or case.is_symlink():
                continue
            files, links = inventory(case)
            captured[str(case.relative_to(LANE))] = (files, links)
            method = case.name.rsplit("-", 1)[0]
            markers = [[path, True] for path, value in files.items()
                       if path.startswith("events/") and not value["bytes"]]
            marker_paths = {row[0] for row in markers}
            file_rows = [[path, blob(value["bytes"]), value["mode"]] for path, value in files.items()
                         if path not in marker_paths]
            event_data = files.get("events.jsonl", {}).get("bytes")
            records = [json.loads(line) for line in event_data.decode("utf-8").splitlines()] if event_data is not None else []
            event_receipt = {"path": "events.jsonl", "exists": event_data is not None, "records": records}
            if event_data is not None:
                event_receipt.update(blob=blob(event_data), bytes=len(event_data), sha256=sha(event_data))
            else:
                event_receipt["reason"] = "lock-order workers use zero-byte marker events instead of JSONL"
            workers = []
            for path, value in files.items():
                if not path.startswith("workers/") or not path.endswith(".json"):
                    continue
                identifier = Path(path).stem
                cfg = json.loads(value["bytes"])
                log = files.get(identifier + ".log")
                diagnostics = [line for line in log["bytes"].decode("utf-8").splitlines() if line.startswith("build-app:")] if log else []
                completion = f"events/{identifier}.success" in marker_paths
                outcome = "success event recorded" if completion else "no success event recorded"
                if "sigkill_orphan" in method:
                    outcome = "SIGKILL parent and resumed orphan path (asserted by the named test)"
                elif "cancellation_kills" in method and identifier == "a":
                    outcome = "SIGINT cancellation path; worker diagnostic retained"
                elif cfg.get("fail"):
                    outcome = "injected " + cfg["fail"] + " failure path; worker diagnostic retained"
                elif f"events/{identifier}.order-complete" in marker_paths:
                    outcome = "lock-order completion marker recorded"
                workers.append({"id": identifier, "configuration_file": path, "configuration_blob": blob(value["bytes"]),
                                "requested_stem": cfg["name"], "requested_revision": cfg["revision"],
                                "success_event_exists": completion, "outcome_evidence": outcome,
                                "log_blob": blob(log["bytes"]) if log else None, "diagnostics": diagnostics,
                                "destination_marker_after_test": {"path": f"output/{cfg['name']}.SHA256SUMS",
                                    "exists": f"output/{cfg['name']}.SHA256SUMS" in files}})
            publications = []
            descriptors = []
            for path, value in files.items():
                if path.startswith("output/") and path.endswith(".build.json"):
                    publications.append({"path": path, "blob": blob(value["bytes"]), "receipt": json.loads(value["bytes"])})
                if path.startswith("output/") and path.endswith((".wasm", ".did", ".memory.json", ".inspect.json", ".SHA256SUMS")):
                    descriptors.append({"path": path, "blob": blob(value["bytes"]), "sha256": sha(value["bytes"]), "bytes": len(value["bytes"])})
            cases.append({"path": case.name, "method": method,
                          "test_outcome": "failed" if method in failed_methods else "passed",
                          "test_outcome_basis": "existing unittest suite log and its failure method list; no tests rerun",
                          "zero_event_marker_rows": markers, "events_jsonl": event_receipt,
                          "workers": workers, "publications_after_test": publications,
                          "output_descriptor_hashes": descriptors, "file_rows": file_rows, "symlinks": links})
            totals["test_cases"] += 1
            totals["regular_files"] += len(files)
            totals["regular_file_bytes"] += sum(len(v["bytes"]) for v in files.values())
            totals["zero_byte_files"] += sum(not v["bytes"] for v in files.values())
            totals["zero_event_marker_files"] += len(markers)
            totals["events_jsonl_files"] += event_data is not None
            totals["event_records"] += len(records)
            totals["symlinks"] += len(links)
        runs.append({"path": directory, "suite": suite, "cases": cases})

    sources = {str(path.relative_to(REPO)): sha(path.read_bytes()) for path in (
        REPO / "ver1/tools/build-app.py", REPO / "ver1/tools/test-build-app.py",
        REPO / "ver1/tools/test-build-app-concurrency.py", REPO / "ver1/tools/test-build-app-integration.py",
        LANE / "source-frozen.json", Path(__file__))}
    receipt = {"schema": "cdk-rsx.builder-fake-process-archive.v1", "repo_relative_base": str(LANE.relative_to(REPO)),
               "purpose": "Durable exact evidence; fake-tests*/ are preserved local reconstructible working state, not source trees to commit.",
               "path_rules": "Original relative path = repo_relative_base/run.path/case.path/row[0]. Listed markers existed at capture.",
               "file_row_columns": ["path_relative_to_case", "blob_index", "permission_mode_decimal"],
               "zero_event_marker_row_columns": ["path_relative_to_case", "existed"],
               "zero_event_marker_bytes": 0, "zero_event_marker_sha256": EMPTY_SHA256,
               "blob_rules": "UTF-8 encode utf8; base64 decode base64; or base64 decode then zlib decompress zlib_base64. Each recovers exact original bytes verified by bytes and sha256. Structured primary event records remain uncompressed.",
               "snapshot_rules": "Publications and marker existence are end-of-test destination snapshots; another worker can replace a prior successful worker's named output.",
               "source_hash_rules": "Canonical current sources match final source-frozen receipt. First suite predates only the cleanup-glob assertion correction; its original failed suite log is retained.",
               "source_hashes": sources, "sdk_before": before_sdk, "totals": totals, "runs": runs, "blobs": blobs,
               "working_state_preserved_on_disk": True, "recommended_ignore_patterns": IGNORE_PATTERNS}
    output = LANE / "fake-process-evidence.json"
    output.write_text(json.dumps(receipt, ensure_ascii=True, separators=(",", ":")) + "\n")

    # Verify archive fidelity from recorded bytes, without executing any code.
    for case_path, original in captured.items():
        if inventory(LANE / case_path) != original:
            raise ValueError(f"working evidence changed while curating: {case_path}")
    for value in blobs:
        if "utf8" in value:
            data = value["utf8"].encode("utf-8")
        elif "base64" in value:
            data = base64.b64decode(value["base64"])
        else:
            data = zlib.decompress(base64.b64decode(value["zlib_base64"]))
        if len(data) != value["bytes"] or sha(data) != value["sha256"]:
            raise ValueError("archive byte verification failed")

    aliases, targets = [], []
    _, old_links = inventory(INVESTIGATION)
    for path, value in old_links.items():
        target = value["link_text"]
        if target not in targets:
            targets.append(target)
        aliases.append([path, targets.index(target), value["exists"]])
    audit = {"schema": "cdk-rsx.builder-investigation-symlink-audit.v1",
             "repo_relative_base": str(INVESTIGATION.relative_to(REPO)),
             "alias_row_columns": ["path_relative_to_base", "target_index", "target_exists"],
             "alias_rows": aliases, "targets": [{"link_text": target, "absolute": Path(target).is_absolute(),
                 "repo_relative_source": str(Path(target).relative_to(REPO)), "sha256": sha(Path(target).read_bytes())} for target in targets],
             "generator": {"path": str((INVESTIGATION / "reproduce.py").relative_to(REPO)),
                           "sha256": sha((INVESTIGATION / "reproduce.py").read_bytes()),
                           "rule": "The reproducer creates four sdk/bin executable aliases to itself for each of five cases."},
             "classification": "All twenty absolute links are generated fake executable aliases, not SDK/compiler binaries or authored source.",
             "recommended_ignore_pattern": IGNORE_PATTERNS[2],
             "keep_source": ["reproduce.py", "probe-native.py", "native-probe/Cargo.toml", "native-probe/Cargo.lock", "native-probe/src/lib.rs"],
             "preserved_on_disk": True}
    audit_path = LANE / "investigation-symlink-audit.json"
    audit_path.write_text(json.dumps(audit, indent=2) + "\n")
    after_sdk = sdk_snapshot()
    if before_sdk != after_sdk:
        raise ValueError("SDK freeze manifest changed during research-only curation")
    verification = {"schema": "cdk-rsx.builder-curation-verification.v1", "sdk_before": before_sdk, "sdk_after": after_sdk,
                    "all_original_trees_unchanged": True, "all_archived_blob_bytes_hash_verified": True,
                    "files": {path.name: {"bytes": path.stat().st_size, "sha256": sha(path.read_bytes())} for path in (output, audit_path)},
                    "totals": totals, "distinct_content_blobs": len(blobs), "exact_jsonl_records": totals["event_records"],
                    "investigation_generated_symlinks": len(aliases), "recommended_ignore_patterns": IGNORE_PATTERNS,
                    "no_builds_tests_child_workers_or_sdk_writes": True}
    (LANE / "curation-verification.json").write_text(json.dumps(verification, indent=2) + "\n")
    print(json.dumps(verification, indent=2))


if __name__ == "__main__":
    main()
