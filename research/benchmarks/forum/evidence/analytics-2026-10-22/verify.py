"""Verify the portable forum packet using only Python's standard library."""
import base64
import csv
import gzip
import hashlib
import io
import json
import subprocess
import sys
import tarfile
from decimal import Decimal, ROUND_DOWN
from pathlib import Path, PurePosixPath

HERE = Path(__file__).resolve().parent
PIN = "2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f"
sha = lambda data: hashlib.sha256(data).hexdigest()


def read_json(path):
    data = path.read_bytes()
    return json.loads(gzip.decompress(data) if path.name.endswith(".gz") else data)


def safe_name(name):
    value = PurePosixPath(name)
    assert not value.is_absolute() and ".." not in value.parts
    assert value.name != "game_of_compute_and_memory.md"


def mean(values):
    value = (Decimal(sum(values)) / len(values)).quantize(Decimal(".000001"), rounding=ROUND_DOWN)
    return format(value, "f").rstrip("0").rstrip(".") if "." in format(value, "f") else str(value)


def check_stats(actual, values):
    assert actual["samples"] == len(values)
    assert int(actual["total"]) == sum(values)
    assert int(actual["min"]) == min(values) and int(actual["max"]) == max(values)
    assert actual["mean"] == mean(values)


def ranges(items):
    return sum(int(end) - int(start) for start, end in items)


def category(row):
    api = row["api_type"].lower()
    return "inspection" if "inspect" in api else "query" if "non replicated" in api or api.startswith("composite ") else "replicated"


def complete(trace, wasm):
    assert trace["format_version"] == 2 and trace["server_binary_hash"] == PIN
    assert int(trace["wasm_page_size"]) == 65_536
    assert not trace["truncated"] and int(trace["dropped_executions"]) == int(trace["dropped_instructions"]) == 0
    assert not trace["dropped_instructions_incomplete"]
    last = -1
    for row in trace["executions"]:
        sequence = int(row["sequence_number"]); assert sequence > last; last = sequence
        assert row["module_hash"] == wasm and row["attempt"]["instructions_available"]
        assert row["attempt"]["memory_details_available"] and not row["detail_truncated"]


def main():
    files = read_json(HERE / "FILES.json")
    assert files["format"] == "forum-analytics-portable-v1"
    for record in files["files"]:
        safe_name(record["path"])
        data = (HERE / record["path"]).read_bytes()
        assert len(data) == record["bytes"] and sha(data) == record["sha256"], record["path"]
    report = files["report"]
    assert report["path"] == "../../analytics-2026-10-22.md"
    data = (HERE / report["path"]).read_bytes()
    assert sha(data) == report["sha256"] and len(data) == report["bytes"]
    manifest = read_json(HERE / "artifacts/manifest.json.gz")
    assert manifest["format"] == "cdk-rsx-typed-root-artifacts-v1" and manifest["sourceUnchangedDuringBuild"]
    wasm = manifest["wasmSha256"]
    prepared = gzip.decompress((HERE / "artifacts/prepared.wasm.gz").read_bytes())
    assert sha(prepared) == wasm and len(prepared) == 1_209_460
    wire_bytes = (HERE / "artifacts/wire.json").read_bytes()
    assert any(record["sha256"] == sha(wire_bytes) and record["path"].endswith(".wire.json") for record in manifest["outputs"])
    wire = json.loads(wire_bytes)
    capture = next(method for method in wire["methods"] if method["name"] == "capture_archive_selected")
    assert capture["requestAllocation"] == 3 * 1024 * 1024 and capture["requestNodes"] == 128 * 1024
    source = read_json(HERE / "artifacts/source-archive.json.gz")
    assert source["format"] == "cdk-rsx-exact-source-v1" and len(source["files"]) == len(manifest["sources"]) == 473
    records = {record["path"]: record for record in manifest["sources"]}
    for record in source["files"]:
        safe_name(record["path"])
        data = base64.b64decode(record["contents_base64"], validate=True)
        assert len(data) == record["bytes"] and sha(data) == record["sha256"]
        original = records[source["recorded_build_root"] + record["path"]]
        assert original["sha256"] == record["sha256"] and original["bytes"] == len(data)
    host = read_json(HERE / "host-sources.json.gz")
    by_path = {}
    for record in host:
        assert Path(record["path"]).name != "game_of_compute_and_memory.md"
        data = base64.b64decode(record["contents_base64"], validate=True)
        assert len(data) == record["bytes"] and sha(data) == record["sha256"]
        by_path[record["path"]] = record
    native = read_json(HERE / "native/receipt.json")
    native_log = gzip.decompress((HERE / "native/output.log.gz").read_bytes())
    assert native["status"] == "PASS" and native["tests"] == 36 and b"36 passed; 0 failed" in native_log
    assert native["logSha256"] == sha(native_log)
    csv_rows = list(csv.DictReader((HERE / "measurements.csv").open()))
    totals = {"sourceFiles": len(records), "packetFiles": len(files["files"]), "rows": 0, "executions": 0, "profiles": 0, "query": 0, "replicated": 0, "fixtures": {}}
    for fixture, wanted_calls in [("small", 675), ("large", 835)]:
        result = read_json(HERE / fixture / "results.json.gz")
        assert result["status"] == "PASS" and result["artifact"]["wasmSha256"] == wasm
        assert result["session"]["binarySha256"] == PIN
        assert sha(gzip.decompress((HERE / "server-catalog.json.gz").read_bytes())) == result["session"]["catalogSha256"]
        for record in result["host"].values():
            assert by_path[record["path"]]["sha256"] == record["sha256"]
        package = result["session"]["picPackage"]
        assert package["version"] == "0.16.1" and by_path[package["path"]]["sha256"] == package["sha256"]
        with tarfile.open(HERE / fixture / "raw-traces.tar.gz", "r:gz") as bundle:
            contents = {}
            for member in bundle:
                safe_name(member.name); assert member.isfile()
                assert member.name not in contents
                contents[member.name] = bundle.extractfile(member).read()
        def trace(label):
            directory = "traces/" + label + "/"
            compressed = contents[directory + "trace.json.gz"]
            raw = gzip.decompress(compressed)
            receipt = json.loads(contents[directory + "receipt.json"])
            assert sha(raw) == receipt["rawSha256"] and sha(compressed) == receipt["gzipSha256"]
            before = json.loads(contents[directory + "cycles-before.json"])["cycles"]
            after = json.loads(contents[directory + "cycles-after.json"])["cycles"]
            assert before - after == int(receipt["cycleDebit"])
            decoded = json.loads(raw); complete(decoded, wasm)
            return decoded, receipt
        assert len(result["rows"]) == 30 and sum(row["calls"] for row in result["rows"]) == wanted_calls
        assert len([row for row in result["rows"] if not row.get("profiles")]) == 27
        for row in result["rows"]:
            raw, receipt = trace(row["label"])
            executions = [item for item in raw["executions"] if category(item) != "inspection"]
            assert len(executions) == row["calls"] == sum(row["callsPerSample"])
            assert row["samples"] == (1 if row.get("profiles") else 16)
            per_sample = []; cursor = 0
            for count in row["callsPerSample"]:
                selected = executions[cursor:cursor + count]; cursor += count
                for item in selected:
                    group = category(item); totals[group] += 1
                    assert item["attempt"]["status"] == "completed"
                    assert item["disposition"]["state"] == ("not_applicable" if group == "query" else "committed")
                per_sample.append({"instructions": sum(int(item["instructions"]) for item in selected),
                    "fees": sum(int(item["page_access_instructions"]) for item in selected), "access": sum(ranges(item["accessed_pages"]) for item in selected),
                    "dirty": sum(ranges(item["dirty_pages"]) for item in selected) if all(item["dirty_pages_tracked"] for item in selected) else None})
            for key, field in [("instructions", "instructions"), ("fees", "heapPageFees"), ("access", "heapAccessRegions")]:
                check_stats(row[field], [sample[key] for sample in per_sample])
            if any(sample["dirty"] is None for sample in per_sample):
                assert row["heapDirtyRegions"] is None
            else:
                check_stats(row["heapDirtyRegions"], [sample["dirty"] for sample in per_sample])
            for group in ["replicated", "query", "inspection"]:
                selected = [item for item in raw["executions"] if category(item) == group]
                actual = row["groups"][group]
                assert actual["executions"] == len(selected)
                assert int(actual["instructions"]) == sum(int(item["instructions"]) for item in selected)
                assert int(actual["pageAccessInstructions"]) == sum(int(item["page_access_instructions"]) for item in selected)
                assert int(actual["accessedPages"]) == sum(ranges(item["accessed_pages"]) for item in selected)
                if any(not item["dirty_pages_tracked"] for item in selected): assert actual["dirtyPages"] is None
                else: assert int(actual["dirtyPages"]) == sum(ranges(item["dirty_pages"]) for item in selected)
            assert row["stablePageFees"] is None and int(row["cycleDebit"]) == int(receipt["cycleDebit"])
            csv_row = next(item for item in csv_rows if item["fixture"] == fixture and item["scenario"] == row["label"])
            assert csv_row["instructions_mean"] == row["instructions"]["mean"] and int(csv_row["calls"]) == row["calls"]
            for item in executions:
                profile = item.get("instruction_profile")
                if not profile: continue
                ledger = profile["ledger"]
                assert ledger["reconciled"] and int(ledger["unexplained_instructions"]) == 0 and not profile["page_details_truncated"]
                known = sum(int(ledger[key]) for key in ["static_instructions", "dynamic_instructions", "api_instructions", "stable_api_instructions", "heap_page_instructions", "stable_page_instructions", "other_known_instructions"])
                assert known == int(item["instructions"]) == int(ledger["reported_instructions"]) == int(ledger["raw_instructions"])
                assert sum(int(charge["instructions"]) for charge in profile["page_charges"]) == int(ledger["heap_page_instructions"]) + int(ledger["stable_page_instructions"])
                assert row["profiles"][0]["costsComplete"] and row["profiles"][0]["physicalAttributionComplete"] == (not profile["stack_details_truncated"])
                totals["profiles"] += 1
            totals["rows"] += 1; totals["executions"] += len(executions)
        assert len(result["lifecycle"]) == 4 and all(stage["status"] == "PASS" for stage in result["lifecycle"])
        for label, method in [("rollback-reply", "rollback_reply"), ("rollback-like", "probe_like_then_trap")]:
            raw, _ = trace(label)
            assert len(raw["executions"]) == 1
            item = raw["executions"][0]
            assert item["function"] == "canister_update " + method and item["disposition"]["state"] == "discarded"
        trace("populated-same-code-keep")
        continuation = next(stage for stage in result["lifecycle"] if stage["name"] == "partially-imported-range-index-kept-and-continued")
        assert continuation["importedBefore"] == 256 and continuation["posts"] == (512 if fixture == "small" else 4096)
        assert continuation["continuationCalls"] == (1 if fixture == "small" else 15)
        accuracy = read_json(HERE / fixture / "accuracy.json")
        assert accuracy["analytics"] == result["accuracy"] and accuracy["discovery"] == result["discoveryAccuracy"]
        totals["fixtures"][fixture] = {"rows": 30, "scenarioExecutions": wanted_calls, "lifecycle": 4, "status": "PASS"}
    assert totals["executions"] == 1510 and totals["query"] == 550 and totals["replicated"] == 960 and totals["profiles"] == 6
    independent = HERE / "independent-reviews"
    for fixture, count in [("small", 675), ("large", 835)]:
        replay = subprocess.run([sys.executable, str(independent / "audit-costs.py"), str(HERE / fixture / "results.json.gz"), str(HERE / fixture / "raw-traces.tar.gz")], check=True, capture_output=True, text=True)
        audit = json.loads(replay.stdout)
        assert audit["status"] == "PASS_SAVED_ROWS" and audit["terminalRunStatus"] == "PASS" and audit["calls"] == count
    replay = subprocess.run([sys.executable, str(independent / "audit-accuracy.py"), str(HERE / "small/results.json.gz"), str(HERE / "large/results.json.gz")], check=True, capture_output=True, text=True)
    accuracy = json.loads(replay.stdout)
    assert accuracy["status"] == "PASS" and len(accuracy["fixtures"]) == 2
    totals["independentAccuracy"] = [{"fixture": item["fixture"], "acceptedEvents": item["acceptedEvents"], "status": item["status"]} for item in accuracy["fixtures"]]
    totals["status"] = "PASS"
    print(json.dumps(totals, indent=2))


if __name__ == "__main__":
    main()
