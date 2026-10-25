#!/usr/bin/env python3
"""Validate and compare matched actual-query codec measurements."""
import argparse
import base64
import binascii
import hashlib
import json
from pathlib import Path
import re
import statistics


PREFIX = "research/experiments/2026-10-17-candid-wasm-size/"
PAYLOADS = ("small", "repeated_records", "large_vector_blob")
EXPECTED_CASES = [
    (f"codec_query_{index:03}", f"endpoint_{index:03}", case)
    for index in (1, 65, 127) for case in PAYLOADS
]
PHASES = (
    ("fresh_queries", "fresh_committed_state_query", 1),
    ("queries_after_update", "query_after_matching_update", 2),
)
REQUIRED_SOURCES = {
    PREFIX + name for name in (
        "Cargo.toml", "Cargo.lock", "canister/Cargo.toml", "canister/build.rs",
        "canister/src/lib.rs", "canister/src/echo.rs", "canister/src/measurement.rs",
        "canister/src/schema.rs.in", "canister/src/bin/describe.rs",
        "canister/src/root/mod.rs", "canister/src/root/memory/mod.rs",
        "canister/src/root/memory/v1.rs", "canister/tests/codec_contract.rs",
        "runner/Cargo.toml", "runner/src/main.rs", "runner/src/bin/instructions.rs",
        "runner/src/bin/queries.rs", "query_metrics.rs", "measure_instructions.py",
        "record_source.py",
    )
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def integer(value, name, minimum=0):
    require(type(value) is int and value >= minimum, f"invalid {name}: {value!r}")
    return value


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def valid_digest(value, name):
    require(isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value),
            f"invalid SHA-256 for {name}")


def digest_map(values, name):
    require(isinstance(values, dict) and values, f"empty or invalid {name}")
    for path, digest in values.items():
        require(isinstance(path, str) and path, f"invalid path in {name}")
        valid_digest(digest, f"{name}/{path}")
    return sha256(json.dumps(values, sort_keys=True, separators=(",", ":")).encode())


def read(directory, name):
    return json.loads((directory / name).read_text())


def blob(directory, name):
    path = (directory / name).resolve()
    require(path.is_relative_to(directory.resolve()), f"artifact path leaves directory: {name}")
    data = path.read_bytes()
    return data, {"bytes": len(data), "sha256": sha256(data)}


def query_caller(ordinal):
    raw = b"QM" + ordinal.to_bytes(8, "big")
    checksum = binascii.crc32(raw).to_bytes(4, "big")
    encoded = base64.b32encode(checksum + raw).decode().lower().rstrip("=")
    return "-".join(encoded[index:index + 5] for index in range(0, len(encoded), 5))


def case_key(case):
    return case["query_method"], case["update_method"], case["case"]


def source_info(source):
    require(source["endpoints"] == 128 and source["schema"] == "distinct",
            "require the 128 distinct-schema fixture")
    require(source["features"] == ["measure-queries"], "require measure-queries artifacts")
    require(REQUIRED_SOURCES <= source["source_hashes"].keys(),
            "source receipt omits required fixture or runner files")
    hashes = {}
    for key in ("source_hashes", "sdk_sources_sha256", "candid_sources_sha256",
                "candid_derive_sources_sha256", "dependency_manifests_sha256"):
        hashes[key] = digest_map(source[key], key)
    require(set(source["dependency_manifests_sha256"]) == {"candid", "candid_derive"},
            "unexpected codec manifest receipt")
    for package in ("candid", "candid_derive"):
        require(source[package]["version"] == "0.10.38", f"unexpected {package} version")
        require(source[package]["source_path"], f"missing {package} source path")
        require(source[package]["upstream_git"], f"missing {package} upstream provenance")
    require(source["candid"]["de_rs_sha256"] == source["candid_sources_sha256"]["src/de.rs"],
            "decoder digest disagrees with full Candid source receipt")
    require("src/derive.rs" in source["candid_derive_sources_sha256"],
            "derive source receipt is incomplete")
    return hashes


def check_metrics(sample, request, context):
    for field in ("decode_instructions", "encode_instructions"):
        integer(sample[field], f"{context}/{field}", 1)
    integer(sample["counter_read_instructions"], f"{context}/counter_read_instructions")
    require(sample["argument_bytes"] == request["bytes"], f"{context}: argument bytes differ")
    require(sample["reply_bytes"] == request["bytes"], f"{context}: echo length differs")
    require(sample["reply_sha256"] == request["sha256"], f"{context}: echo hash differs")
    require(sample["exact_roundtrip"] is True, f"{context}: exact echo check missing")


def validate_residency(directory, report):
    if "residency" not in report:
        return None
    residency = report["residency"]
    for field in ("fresh_separate_canister", "module_hash_verified", "all_exact_roundtrips"):
        require(residency[field] is True, f"residency: {field} is not true")
    sweeps = integer(residency["sweeps"], "residency sweeps", 1)
    require(residency["methods_per_sweep"] == 64, "residency requires all 64 update schemas")
    probes = read(directory, "residency-probes.json")
    require([probe["method"] for probe in probes] ==
            [f"endpoint_{index:03}" for index in range(1, 128, 2)],
            "residency method set/order differs")
    inputs = []
    for probe in probes:
        require(probe["input"] == f"{probe['method']}.residency.args", "unexpected residency input path")
        data, info = blob(directory, probe["input"])
        require(info["bytes"] == probe["bytes"] and 0 < info["bytes"] < 128 * 1024,
                "invalid residency input length")
        inputs.append({"method": probe["method"], "data": data, **info})
    observations = residency["observations"]
    require(len(observations) == sweeps + 1, "residency observation count differs")
    initial = integer(observations[0]["wasm_memory_bytes"], "initial Wasm extent")
    previous = initial
    for index, observation in enumerate(observations):
        extent = integer(observation["wasm_memory_bytes"], "Wasm extent")
        require(observation["completed_sweeps"] == index, "residency sweep index differs")
        require(observation["committed_updates"] == index * 64, "residency update count differs")
        require(extent % 65_536 == 0 and observation["wasm_pages_64k"] == extent // 65_536,
                "residency extent/page count differs")
        require(extent >= previous, "committed grown Wasm extent decreased")
        if index:
            require(observation["growth_from_install_bytes"] == extent - initial,
                    "residency growth differs from extent")
        previous = extent
    return {"report": residency, "probes": probes, "inputs": inputs}


def validate_artifact(directory):
    report = read(directory, "query-instructions.json")
    source = read(directory, "source-receipt.json")
    source_hashes = source_info(source)
    size = read(directory, "size.json")
    artifacts = {}
    for name, key in (("raw.wasm", "raw"), ("prepared.wasm", "prepared")):
        _, info = blob(directory, name)
        require(info["bytes"] == size[key]["bytes"] and info["sha256"] == size[key]["sha256"],
                f"{directory}/{name}: size receipt disagrees with artifact")
        artifacts[key] = info
    require(size["prepared"]["methods"] == 132, "query artifact must expose 128 echoes, 3 probes and metrics")
    require(report["prepared_wasm_sha256"] == artifacts["prepared"]["sha256"] and
            report["prepared_wasm_bytes"] == artifacts["prepared"]["bytes"],
            "query report refers to a different prepared artifact")
    did, did_info = blob(directory, "service.did")
    require(report["service_did_sha256"] == did_info["sha256"], "query report DID hash differs")
    valid_digest(report["pocket_ic"]["sha256"], "PocketIC executable")
    require(isinstance(report["pocket_ic"]["version"], str) and report["pocket_ic"]["version"],
            "missing PocketIC version")
    require(report["instrumentation"]["counter"] == "ic0.performance_counter(0)",
            "unexpected instruction counter")
    samples = integer(report["query_samples_per_phase"], "query samples per phase", 3)
    probes = read(directory, "query-probes.json")
    require([case_key(probe) for probe in probes] == EXPECTED_CASES, "query probe set/order differs")
    require([case_key(case) for case in report["cases"]] == EXPECTED_CASES,
            "query report is incomplete, duplicated or differently ordered")
    ordinal = 0
    callers = set()
    inputs = []
    for probe, case in zip(probes, report["cases"]):
        key = case_key(case)
        require(probe["input"] == f"{case['update_method']}.{case['case']}.args",
                f"{key}: unexpected query input path")
        data, request = blob(directory, probe["input"])
        require(request["bytes"] == probe["bytes"] and 0 < request["bytes"] < 128 * 1024,
                f"{key}: invalid request length")
        require(case["request_bytes"] == request["bytes"] and case["request_sha256"] == request["sha256"],
                f"{key}: request receipt differs from actual bytes")
        require(case["fresh_install"] is True and case["module_hash_verified"] is True,
                f"{key}: fresh install/hash verification missing")
        inputs.append({"key": key, "data": data, **request})
        update = case["matching_update"]
        require(update["method"] == case["update_method"] and update["sequence"] == 1,
                f"{key}: matching update or scratch sequence differs")
        check_metrics(update, request, f"{key}/matching_update")
        for field, phase, sequence in PHASES:
            require(len(case[field]) == samples, f"{key}/{phase}: wrong sample count")
            for index, sample in enumerate(case[field]):
                ordinal += 1
                context = f"{key}/{phase}/{index}"
                require(sample["sample"] == index and sample["phase"] == phase,
                        f"{context}: wrong sample index/phase")
                require(sample["sequence"] == sequence, f"{context}: query scratch state was not discarded")
                require(sample["caller"] == query_caller(ordinal), f"{context}: caller schedule differs")
                require(sample["caller"] not in callers, f"{context}: caller reused; cached result possible")
                callers.add(sample["caller"])
                check_metrics(sample, request, context)
                outer = integer(sample["outer_report_reply_bytes"], f"{context}/outer report bytes", 1)
                require(request["bytes"] < outer <= 128 * 1024, f"{context}: invalid outer report length")
                require(sample["outer_report_encoding_excluded"] is True,
                        f"{context}: outer encoding was included")
    require(len(callers) == 9 * 2 * samples, "query caller/sample count differs")
    _, receipt_info = blob(directory, "source-receipt.json")
    _, report_info = blob(directory, "query-instructions.json")
    _, probe_info = blob(directory, "query-probes.json")
    return {
        "directory": directory, "report": report, "source": source, "size": size,
        "did": did, "probes": probes, "inputs": inputs,
        "residency": validate_residency(directory, report),
        "provenance": {
            "directory": str(directory.resolve()), "wasm": artifacts, "service_did": did_info,
            "source_receipt_sha256": receipt_info["sha256"],
            "query_report_sha256": report_info["sha256"], "query_probes_sha256": probe_info["sha256"],
            "source_map_sha256": source_hashes, "candid": source["candid"],
            "candid_derive": source["candid_derive"],
        },
    }


def stats(values):
    return {"samples": len(values), "median": statistics.median(values), "min": min(values), "max": max(values)}


def change(before, after):
    return {"baseline": before, "candidate": after, "change": after - before,
            "change_percent": 100 * (after - before) / before if before else None}


def metric(sample, codec):
    if codec == "decode_plus_encode":
        return sample["decode_instructions"] + sample["encode_instructions"]
    return sample[codec + "_instructions"]


def compare_metric(before, after, codec):
    baseline = stats([metric(sample, codec) for sample in before])
    candidate = stats([metric(sample, codec) for sample in after])
    return {"baseline": baseline, "candidate": candidate,
            "median_change": change(baseline["median"], candidate["median"])}


def compare_residency(before, after):
    require((before is None) == (after is None), "residency protocol is present in only one revision")
    if before is None:
        return None
    require(before["probes"] == after["probes"] and before["inputs"] == after["inputs"],
            "residency payloads differ")
    left, right = before["report"], after["report"]
    for field in ("methods_per_sweep", "sweeps", "interpretation"):
        require(left[field] == right[field], f"unmatched residency {field}")
    observations = []
    initial_left = left["observations"][0]["wasm_memory_bytes"]
    initial_right = right["observations"][0]["wasm_memory_bytes"]
    for a, b in zip(left["observations"], right["observations"]):
        observations.append({
            "completed_sweeps": a["completed_sweeps"], "committed_updates": a["committed_updates"],
            "wasm_memory_bytes": change(a["wasm_memory_bytes"], b["wasm_memory_bytes"]),
            "baseline_wasm_pages_64k": a["wasm_pages_64k"], "candidate_wasm_pages_64k": b["wasm_pages_64k"],
            "baseline_growth_from_install_bytes": a["wasm_memory_bytes"] - initial_left,
            "candidate_growth_from_install_bytes": b["wasm_memory_bytes"] - initial_right,
        })
    return {"methods_per_sweep": left["methods_per_sweep"], "sweeps": left["sweeps"],
            "observations": observations,
            "interpretation": "Committed grown Wasm linear-memory extent, including pre-reserved runtime arenas; not live allocations or isolated cache storage. Flat extent does not establish zero retained allocation."}


def compare(before, after):
    left_source, right_source = before["source"], after["source"]
    # Compare the complete maps: no filtering, explanatory-source exceptions or
    # allowances for missing fixture, test, helper or runner entries.
    for field in ("compiler", "release_profile", "rustflags", "endpoints", "schema", "features",
                  "sdk_base_revision", "sdk_sources_sha256", "source_hashes"):
        require(left_source[field] == right_source[field], f"unmatched build input: {field}")
    for package in ("candid", "candid_derive"):
        require(left_source[package]["upstream_git"] == right_source[package]["upstream_git"],
                f"unmatched {package} upstream provenance")
    left, right = before["report"], after["report"]
    for field in ("pocket_ic", "instrumentation", "query_samples_per_phase", "service_did_sha256"):
        require(left[field] == right[field], f"unmatched query protocol: {field}")
    require(before["did"] == after["did"], "service DID bytes differ")
    require(before["probes"] == after["probes"] and before["inputs"] == after["inputs"],
            "query argument bytes or probe descriptors differ")
    rows = []
    for a, b in zip(left["cases"], right["cases"]):
        row = {field: a[field] for field in ("query_method", "update_method", "case", "request_bytes", "request_sha256")}
        row["phases"] = {}
        for field, phase, _ in PHASES:
            for old, new in zip(a[field], b[field]):
                for identity in ("sample", "phase", "sequence", "caller", "argument_bytes", "reply_bytes",
                                 "reply_sha256", "outer_report_reply_bytes", "outer_report_encoding_excluded", "exact_roundtrip"):
                    require(old[identity] == new[identity], f"{case_key(a)}/{phase}: unmatched {identity}")
            row["phases"][phase] = {
                codec: compare_metric(a[field], b[field], codec)
                for codec in ("decode", "encode", "decode_plus_encode")
            }
            row["phases"][phase]["counter_controls"] = {
                "baseline": stats([sample["counter_read_instructions"] for sample in a[field]]),
                "candidate": stats([sample["counter_read_instructions"] for sample in b[field]]),
            }
        row["matching_update"] = {
            codec: change(metric(a["matching_update"], codec), metric(b["matching_update"], codec))
            for codec in ("decode", "encode", "decode_plus_encode")
        }
        rows.append(row)
    source_changes = {}
    for field in ("candid_sources_sha256", "candid_derive_sources_sha256", "dependency_manifests_sha256"):
        old, new = left_source[field], right_source[field]
        source_changes[field] = [name for name in sorted(old.keys() | new.keys()) if old.get(name) != new.get(name)]
    return {
        "validation": "Full fixture/runner/SDK source maps and build settings match; actual Wasm, DID and input hashes validated; all query cases, deterministic unique callers, phases, scratch sequences, sample counts and exact-echo observations validated. No source exceptions applied.",
        "source_validation_scope": "Recorded source maps are compared in full; source receipts are build-time snapshots, not a rehash of mutable checkout files at comparison time.",
        "pocket_ic": left["pocket_ic"], "artifacts": {"baseline": before["provenance"], "candidate": after["provenance"]},
        "codec_source_changes": source_changes,
        "instruction_units": "Raw ic0.performance_counter(0) deltas. Counter overhead is not subtracted. decode_plus_encode is the per-sample sum of the two codec intervals, not full query cost; outer report encoding is excluded.",
        "query_samples_per_phase": left["query_samples_per_phase"],
        "query_samples_per_revision": len(left["cases"]) * 2 * left["query_samples_per_phase"],
        "cases": rows,
        "residency": compare_residency(before["residency"], after["residency"]),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    try:
        report = compare(validate_artifact(args.baseline), validate_artifact(args.candidate))
    except (ValueError, KeyError, TypeError, OSError, OverflowError) as error:
        parser.error(f"comparison rejected: {error}")
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2) + "\n")
    for row in report["cases"]:
        for phase, codecs in row["phases"].items():
            changes = ", ".join(f"{codec} {codecs[codec]['median_change']['change_percent']:+.2f}%"
                                for codec in ("decode", "encode", "decode_plus_encode"))
            print(f"{row['query_method']}/{row['case']} {phase}: {changes}")


if __name__ == "__main__":
    main()
