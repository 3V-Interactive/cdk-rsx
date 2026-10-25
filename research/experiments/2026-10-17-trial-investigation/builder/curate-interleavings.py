#!/usr/bin/env python3
"""Archive an existing interleaving run without executing builders or tests."""

import base64
import hashlib
import json
import os
from pathlib import Path
import stat
import zlib

LANE = Path(__file__).resolve().parent
REPO = LANE.parents[3]
TREE = LANE / "evidence/interleavings-vytqw06u"
FIXES = LANE.parent.parent / "2026-10-17-trial-fixes"
IGNORE = "/" + str(TREE.relative_to(REPO)) + "/"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sdk_snapshot():
    path = FIXES / "source-frozen.json"
    raw = path.read_bytes()
    frozen = json.loads(raw)
    changed = {}
    for name, expected in frozen["files"].items():
        actual = sha((REPO / name).read_bytes())
        if actual != expected:
            changed[name] = {"expected": expected, "actual": actual}
    if changed:
        raise ValueError(f"frozen SDK differs: {changed}")
    return {"manifest": str(path.relative_to(REPO)), "manifest_sha256": sha(raw),
            "sdk_source_id": frozen["sdk_source_id"], "source_file_count": len(frozen["files"]),
            "changed_files": changed}


def inventory():
    files, links = {}, {}
    for base, directories, names in os.walk(TREE, followlinks=False):
        directories.sort()
        for name in sorted([*directories, *names]):
            path = Path(base) / name
            relative = str(path.relative_to(TREE))
            info = path.lstat()
            metadata = {"mode": stat.S_IMODE(info.st_mode), "mtime_ns": info.st_mtime_ns,
                        "ctime_ns": info.st_ctime_ns}
            if stat.S_ISLNK(info.st_mode):
                links[relative] = {**metadata, "link_text": os.readlink(path),
                                   "target_exists": path.exists()}
            elif stat.S_ISREG(info.st_mode):
                files[relative] = {**metadata, "data": path.read_bytes()}
        directories[:] = [name for name in directories if not (Path(base) / name).is_symlink()]
    return dict(sorted(files.items())), dict(sorted(links.items()))


def main():
    before_sdk = sdk_snapshot()
    older_paths = [LANE / "evidence/latest-interleavings.json",
                   *(FIXES / "builder" / name for name in (
                       "fake-process-evidence.json", "investigation-symlink-audit.json",
                       "curation-verification.json", "curate-fake-evidence.py"))]
    older_hashes = {str(path.relative_to(REPO)): sha(path.read_bytes()) for path in older_paths}
    files, links = inventory()
    blobs, indices = [], {}

    def blob(data):
        digest = sha(data)
        if digest not in indices:
            value = {"sha256": digest, "bytes": len(data)}
            try:
                value["utf8"] = data.decode("utf-8")
            except UnicodeDecodeError:
                value["base64"] = base64.b64encode(data).decode("ascii")
            compressed = base64.b64encode(zlib.compress(data, 9)).decode("ascii")
            if len(json.dumps({"zlib_base64": compressed})) < len(json.dumps(value)) - 120:
                value.pop("utf8", None)
                value.pop("base64", None)
                value["zlib_base64"] = compressed
            indices[digest] = len(blobs)
            blobs.append(value)
        return indices[digest]

    rows = [[path, blob(value["data"]), value["mode"], value["mtime_ns"], value["ctime_ns"]]
            for path, value in files.items()]
    cases = []
    for case in json.loads(files["summary.json"]["data"])["cases"]:
        name = case["case"]
        event_path = name + "/events.jsonl"
        raw = files[event_path]["data"]
        records = [json.loads(line) for line in raw.decode("utf-8").splitlines()]
        result_path = name + "/result.json"
        result = json.loads(files[result_path]["data"])
        if records != result["events"]:
            raise ValueError(f"recorded event/result disagreement: {name}")
        case_files = {path: value for path, value in files.items() if path.startswith(name + "/")}
        markers = [[path, True, value["mtime_ns"], value["ctime_ns"]]
                   for path, value in case_files.items()
                   if path.startswith(name + "/events/") and not value["data"]]
        outputs = [{"path": path, "blob": blob(value["data"]), "bytes": len(value["data"]),
                    "sha256": sha(value["data"])} for path, value in case_files.items()
                   if path.startswith(name + "/out/")]
        cases.append({"case": name, "outcome": case, "result_path": result_path,
                      "result_blob": blob(files[result_path]["data"]),
                      "events_jsonl": {"path": event_path, "blob": blob(raw), "bytes": len(raw),
                                       "sha256": sha(raw), "records": records},
                      "zero_event_marker_rows": markers, "outputs_after_run": outputs,
                      "worker_log_paths": [path for path in case_files if path.endswith(("/v1.log", "/v2.log"))]})
    totals = {"cases": len(cases), "regular_files": len(files),
              "regular_file_bytes": sum(len(value["data"]) for value in files.values()),
              "zero_byte_files": sum(not value["data"] for value in files.values()),
              "zero_event_markers": sum(len(case["zero_event_marker_rows"]) for case in cases),
              "events_jsonl_files": len(cases),
              "event_records": sum(len(case["events_jsonl"]["records"]) for case in cases),
              "wasm_files": sum(path.endswith(".wasm") for path in files),
              "symlinks": len(links), "distinct_content_blobs": len(blobs)}
    receipt = {"schema": "cdk-rsx.builder-original-interleavings-archive.v1",
               "repo_relative_base": str(TREE.relative_to(REPO)),
               "purpose": "Durable exact evidence; original generated tree is preserved local reconstructible working state.",
               "file_row_columns": ["path_relative_to_base", "blob_index", "permission_mode_decimal", "mtime_ns", "ctime_ns"],
               "zero_event_marker_row_columns": ["path_relative_to_base", "existed", "mtime_ns", "ctime_ns"],
               "marker_rules": "Listed event markers existed and had zero bytes; their exact bytes and modes also appear in file_rows.",
               "time_rules": "mtime_ns and ctime_ns are original filesystem metadata at capture, not inferred event clocks. JSONL order and bytes are preserved independently. Access times are not captured or used for unchanged checks.",
               "blob_rules": "Encode utf8 as UTF-8; decode base64, or decode zlib_base64 then zlib-decompress. bytes and sha256 verify exact original content.",
               "scope_rules": "All regular files, including hidden mock locks, target files, Wasms, SDK/app stubs and worker logs, are captured without Git ignore filtering. Symlink text and metadata are captured without traversing targets.",
               "snapshot_rules": "Results and output files describe the completed historical run; per-process exit codes and the exact events are recorded evidence, not a newly rerun qualification.",
               "summary": json.loads(files["summary.json"]["data"]), "sdk_before": before_sdk,
               "source_hashes": {str(path.relative_to(REPO)): sha(path.read_bytes()) for path in (Path(__file__), LANE / "reproduce.py")},
               "older_receipt_hashes": older_hashes, "totals": totals, "cases": cases,
               "file_rows": rows, "symlinks": links, "blobs": blobs,
               "working_state_preserved_on_disk": True, "recommended_ignore_pattern": IGNORE}
    output = LANE / "evidence/curated-interleavings.json"
    output.write_text(json.dumps(receipt, ensure_ascii=True, separators=(",", ":")) + "\n")

    # Decode the saved on-disk receipt, and compare every byte and metadata row.
    saved = json.loads(output.read_bytes())
    decoded = []
    for value in saved["blobs"]:
        data = (value["utf8"].encode("utf-8") if "utf8" in value else
                base64.b64decode(value["base64"]) if "base64" in value else
                zlib.decompress(base64.b64decode(value["zlib_base64"])))
        if len(data) != value["bytes"] or sha(data) != value["sha256"]:
            raise ValueError("saved blob hash mismatch")
        decoded.append(data)
    recovered = {path: {"data": decoded[index], "mode": mode, "mtime_ns": mtime, "ctime_ns": ctime}
                 for path, index, mode, mtime, ctime in saved["file_rows"]}
    if recovered != files or saved["symlinks"] != links or inventory() != (files, links):
        raise ValueError("saved archive differs or original working tree changed")
    for case in saved["cases"]:
        event = case["events_jsonl"]
        raw = recovered[event["path"]]["data"]
        if len(raw) != event["bytes"] or sha(raw) != event["sha256"] or event["records"] != [json.loads(line) for line in raw.decode("utf-8").splitlines()]:
            raise ValueError("saved JSONL evidence mismatch")
    after_sdk = sdk_snapshot()
    if after_sdk != before_sdk or any(sha((REPO / path).read_bytes()) != digest for path, digest in older_hashes.items()):
        raise ValueError("SDK manifest or older receipts changed")
    verification = {"schema": "cdk-rsx.builder-original-interleavings-curation-verification.v1",
                    "archive": {"path": str(output.relative_to(REPO)), "bytes": output.stat().st_size,
                                "sha256": sha(output.read_bytes())}, "totals": totals,
                    "on_disk_readback_all_regular_bytes_and_metadata_exact": True,
                    "on_disk_readback_all_symlinks_exact": True, "all_jsonl_records_bytes_hashes_exact": True,
                    "all_original_tree_bytes_metadata_and_links_unchanged": True,
                    "older_receipts_unchanged": older_hashes, "sdk_before": before_sdk, "sdk_after": after_sdk,
                    "recommended_ignore_pattern": IGNORE,
                    "no_builds_tests_workers_or_sdk_writes": True}
    verify_path = LANE / "evidence/curated-interleavings-verification.json"
    verify_path.write_text(json.dumps(verification, indent=2) + "\n")
    print(json.dumps({"files": {str(path.relative_to(REPO)): {"bytes": path.stat().st_size,
                      "sha256": sha(path.read_bytes())} for path in (output, verify_path, Path(__file__))},
                      "totals": totals, "sdk_source_id": after_sdk["sdk_source_id"],
                      "recommended_ignore_pattern": IGNORE}, indent=2))


if __name__ == "__main__":
    main()
