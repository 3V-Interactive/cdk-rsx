#!/usr/bin/env python3
"""Verify the portable Rust page-control evidence using Python's standard library.

This program never builds code, starts a server, submits a call, or fetches a URL.
Original paths in manifests are provenance only. Decoded trace JSON is preserved
byte-for-byte; original gzip wrappers are hash-only unless explicitly retained.
"""
import argparse
import gzip
import hashlib
import io
import json
import math
import sys
import tarfile
from collections import Counter, defaultdict
from pathlib import Path, PurePosixPath

PIN = "2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f"
PRICE = 80000


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def safe_name(name):
    p = PurePosixPath(name)
    require(not p.is_absolute() and ".." not in p.parts and name not in ("", "."),
            f"unsafe packet path: {name!r}")
    return name


def number_equal(a, b):
    return math.isclose(float(a), float(b), rel_tol=1e-12, abs_tol=1e-8)


def ranges_count(ranges):
    end = -1
    result = 0
    for pair in ranges:
        require(len(pair) == 2, f"invalid range: {pair}")
        lo, hi = map(int, pair)
        require(0 <= lo < hi and lo >= end, f"unordered/overlapping range: {ranges}")
        result += hi - lo
        end = hi
    return result


def profile_audit(profile, instructions, fee):
    """Retain and check limits rather than treating every profile as exhaustive."""
    ledger = profile["ledger"]
    components = ("static_instructions", "dynamic_instructions", "api_instructions",
                  "stable_api_instructions", "heap_page_instructions",
                  "stable_page_instructions", "other_known_instructions")
    component_sum = sum(int(ledger[k]) for k in components)
    raw = int(ledger["raw_instructions"])
    reported = int(ledger["reported_instructions"])
    unexplained = int(ledger["unexplained_instructions"])
    adjustment = int(ledger["adjustment"])
    require(component_sum == raw, "profile component sum differs from raw ledger")
    require(reported == int(instructions), "profile reported total differs from execution")
    require(raw + adjustment + unexplained == reported,
            "profile adjustment/unexplained total does not reconcile")
    require(bool(ledger["reconciled"]) == (unexplained == 0),
            "profile reconciliation flag disagrees with unexplained debit")
    require(int(ledger["heap_page_instructions"]) + int(ledger["stable_page_instructions"]) == fee,
            "profile page ledger differs from exported page fee")
    limits = {k: bool(profile[k]) for k in
              ("truncated", "page_details_truncated", "stack_details_truncated")}
    limits["truncatedStacks"] = sum(bool(s.get("truncated")) for s in profile.get("stacks", []))
    limits["unexplainedInstructions"] = unexplained
    limits["adjustment"] = adjustment
    limits["reconciled"] = bool(ledger["reconciled"])
    limits["blocks"] = len(profile.get("blocks", []))
    limits["stacks"] = len(profile.get("stacks", []))
    return limits


def trace_audit(t, strict=True):
    require(t["format_version"] == 2, "unexpected trace format")
    require(int(t["wasm_page_size"]) == 65536, "unexpected charged-region geometry")
    require(t["server_binary_hash"] == PIN, "PocketIC binary mismatch")
    flags = ("truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
             "subnet_runtime_costs_truncated", "runtime_cost_totals_incomplete",
             "subnet_runtime_cost_totals_incomplete")
    limits = {k: bool(t[k]) for k in flags}
    limits.update({k: int(t[k]) for k in ("dropped_executions", "dropped_instructions")})
    if strict:
        require(not any(limits.values()), f"incomplete trace: {limits}")
    rows, profiles = [], []
    last = -1
    for r in t["executions"]:
        seq = int(r["sequence_number"])
        require(seq > last, "execution sequences are not strictly increasing")
        last = seq
        attempt = r["attempt"]
        if strict:
            require(not r["detail_truncated"] and not attempt["slice_details_truncated"],
                    "truncated execution/slice detail")
            require(attempt["instructions_available"] and attempt["memory_details_available"],
                    "unavailable instruction/memory details")
            require(attempt["status"] == "completed", "incomplete physical attempt")
        a, d = ranges_count(r["accessed_pages"]), ranges_count(r["dirty_pages"])
        fee, instructions = int(r["page_access_instructions"]), int(r["instructions"])
        require(fee == PRICE * (a + d), f"page fee {fee} != 80000*({a}+{d})")
        require(0 <= fee <= instructions, "invalid complete instruction/page fee relationship")
        require(r["module_hash_kind"] == "installed_uncompressed_sha256", "unexpected module hash kind")
        if attempt["instructions_available"]:
            require(int(attempt["total_round_instructions"]) >= instructions,
                    "physical round instructions below complete execution instructions")
        row = {"sequence": seq, "module": r["module_hash"], "api": r["api_type"],
               "function": r["function"], "outcome": r["outcome"],
               "disposition": r["disposition"]["state"],
               "instructions": instructions, "pageInstructions": fee,
               "accessedPages": a, "dirtyPages": d,
               "accessedRanges": r["accessed_pages"], "dirtyRanges": r["dirty_pages"],
               "dirtyTracked": r["dirty_pages_tracked"],
               "attempt": attempt, "logicalId": r["disposition"]["logical_execution_id"]}
        rows.append(row)
        if "instruction_profile" in r:
            profiles.append({"sequence": seq, **profile_audit(r["instruction_profile"], instructions, fee)})
    grouped = defaultdict(list)
    for r in rows:
        grouped[(r["module"], r["api"], r["function"], r["outcome"], r["disposition"])].append(r)
    groups = []
    for key, rs in sorted(grouped.items()):
        group = dict(zip(("module", "api", "function", "outcome", "disposition"), key))
        group["samples"] = len(rs)
        for field in ("instructions", "pageInstructions", "accessedPages", "dirtyPages"):
            values = [r[field] for r in rs]
            group[field] = {"sum": sum(values), "min": min(values), "max": max(values),
                            "mean": sum(values) / len(values)}
        group["accessedRanges"] = sorted({json.dumps(r["accessedRanges"], separators=(",", ":")) for r in rs})
        group["dirtyRanges"] = sorted({json.dumps(r["dirtyRanges"], separators=(",", ":")) for r in rs})
        groups.append(group)
    return {"executions": len(rows), "groups": groups, "limits": limits, "profiles": profiles}, rows


def summary_audit(s, t, rows, allow_missing=False):
    require(s["formatVersion"] == t["format_version"], "receipt format mismatch")
    require(s["serverBinaryHash"] == PIN, "receipt server hash mismatch")
    require(s["serverGeneration"] == t["server_generation"], "receipt server generation mismatch")
    require(str(s["traceGeneration"]) == str(t["trace_generation"]), "receipt trace generation mismatch")
    require(int(s["observedExecutions"]) == len(rows), "receipt physical execution count mismatch")
    require(len(s["rows"]) == len(rows), "receipt row count mismatch")
    expected = int(s["expectedCalls"])
    if not allow_missing:
        require(int(s["missingExecutionRows"]) == 0 and not s["cacheOrNoWasmExecution"],
                "cached or missing physical execution presented as valid measurement")
        require(len(rows) >= expected, "fewer physical executions than submitted calls")
        require(s["instructionTotalsComplete"] and s["memoryDetailsComplete"], "incomplete receipt details")
    for a, b in zip(s["rows"], rows):
        for k, v in (("sequence", b["sequence"]), ("instructions", b["instructions"]),
                     ("pageAccessInstructions", b["pageInstructions"]),
                     ("accessedPages", b["accessedPages"]), ("dirtyPages", b["dirtyPages"])):
            require(int(a[k]) == int(v), f"receipt row {k} mismatch")
        for k, v in (("api", b["api"]), ("function", b["function"]), ("moduleHash", b["module"])):
            require(a[k] == v, f"receipt row {k} mismatch")
        require(a["disposition"]["state"] == b["disposition"], "receipt disposition mismatch")
        require(a["attempt"] == b["attempt"], "receipt physical attempt mismatch")
    for category, g in s["groups"].items():
        rs = [b for a, b in zip(s["rows"], rows) if a["category"] == category]
        require(int(g["executions"]) == len(rs), "receipt category count mismatch")
        for k, v in (("instructions", "instructions"), ("pageAccessInstructions", "pageInstructions"),
                     ("accessedPages", "accessedPages"), ("dirtyPages", "dirtyPages")):
            require(int(g[k]) == sum(r[v] for r in rs), f"receipt category {k} mismatch")


def receipt_audit(receipt, raw, entry, t, rows, allow_missing=False):
    require(receipt["rawSha256"] == sha(raw), "receipt decoded trace hash mismatch")
    require(int(receipt["rawBytes"]) == len(raw), "receipt decoded trace byte count mismatch")
    # The original gzip is explicitly hash-only; these are captured provenance,
    # not a claim that its bytes were independently reconstructed offline.
    require(receipt["gzipSha256"] == entry["sourceSha256"], "receipt original gzip hash mismatch")
    require(int(receipt["gzipBytes"]) == entry["sourceBytes"], "receipt original gzip size mismatch")
    if receipt.get("beforeCycles") is not None and receipt.get("afterCycles") is not None:
        require(int(receipt["beforeCycles"]) - int(receipt["afterCycles"]) == int(receipt["cycleDebit"]),
                "receipt cycle debit mismatch")
    summary_audit(receipt["summary"], t, rows, allow_missing)


def pointer(obj, path):
    for component in path.strip("/").split("/") if path else []:
        component = component.replace("~1", "/").replace("~0", "~")
        obj = obj[int(component)] if isinstance(obj, list) else obj[component]
    return obj


def claim_audit(claim, documents, t, rows):
    """Check expectations from authors' selected result records, not path guesses."""
    ref = claim["reference"]
    obj = pointer(documents[ref["file"]], ref["pointer"])
    style = ref["style"]
    require(len(rows) == claim["expectedExecutions"], "selected physical execution count mismatch")
    require(sorted({r["module"] for r in rows}) == claim["modules"], "selected module mismatch")
    require(sorted({r["api"] for r in rows}) == claim["apis"], "selected protocol mismatch")
    require(sorted({r["function"] for r in rows}) == claim["functions"], "selected endpoint mismatch")
    if claim["status"] == "selected-success":
        require(all(r["outcome"] == "reply" for r in rows), "failed execution selected as successful")
        require(all(r["disposition"] in ("committed", "discarded", "not_applicable") for r in rows), "unknown disposition")
        require(all(r["disposition"] == ("not_applicable" if r["api"].replace("_", " ") == "non replicated query" else "discarded" if r["api"].replace("_", " ") in ("replicated query", "query") else "committed") for r in rows),
                "successful execution disposition mismatch")
    elif claim["status"] == "expected-rejection":
        require(all(r["outcome"] == "error" and r["disposition"] == "discarded" for r in rows),
                "expected rejection did not trap/discard")
    if style == "raw-series":
        require(int(obj["samples"]) == len(rows), "raw selected sample count mismatch")
        if "traceRawSha256" in obj:
            require(obj["traceRawSha256"] == sha(documents[ref["traceBytes"]]), "raw result trace hash mismatch")
        for key, field in (("meanTotalInstructions", "instructions"), ("meanPageFee", "pageInstructions")):
            require(number_equal(obj[key], sum(r[field] for r in rows) / len(rows)), f"raw mean {key} mismatch")
        if "sequenceRange" in obj:
            require([int(x) for x in obj["sequenceRange"]] == [rows[0]["sequence"], rows[-1]["sequence"]], "raw sequence range mismatch")
        require(len(obj["rows"]) == len(rows), "raw retained result row count mismatch")
        for a, b in zip(obj["rows"], rows):
            require(int(a["instructions"]) == b["instructions"] and int(a["pageFee"]) == b["pageInstructions"], "raw result debit mismatch")
            require(a["accessed"] == b["accessedRanges"] and a["dirty"] == b["dirtyRanges"], "raw result range mismatch")
    elif style == "raw-single":
        require(len(rows) == int(obj["samples"]) == 1, "raw diagnostic sample count mismatch")
        require(int(obj["totalInstructions"]) == rows[0]["instructions"] and int(obj["pageFee"]) == rows[0]["pageInstructions"], "raw diagnostic debit mismatch")
        require(obj["accessed"] == rows[0]["accessedRanges"] and obj["dirty"] == rows[0]["dirtyRanges"], "raw diagnostic range mismatch")
        if "profile" in obj:
            require(obj["profile"] == t["executions"][0]["instruction_profile"], "raw diagnostic profile mismatch")
    elif style == "summary":
        summary_audit(obj, t, rows)
    elif style == "receipt":
        summary_audit(obj["summary"], t, rows)
    elif style == "allocator-series":
        require(int(obj["count"]) == len(rows), "allocator sample count mismatch")
        summary_audit(obj["metadata"]["summary"], t, rows)
        for key, field in (("instructions", "instructions"), ("page_access_instructions", "pageInstructions")):
            d = obj["distributions"][key]
            values = [r[field] for r in rows]
            require(int(d["total"]) == sum(values) and int(d["min"]) == min(values) and int(d["max"]) == max(values), "allocator distribution mismatch")
            require(number_equal(d["mean"], sum(values) / len(values)), "allocator mean mismatch")
        histogram = Counter(json.dumps({"accessed": r["accessedRanges"], "dirty": r["dirtyRanges"]}, separators=(",", ":")) for r in rows)
        require(dict(histogram) == obj["rangesHistogram"], "allocator range histogram mismatch")
        require(sorted({int(v) for v in obj["accessedCounts"]}) == sorted({r["accessedPages"] for r in rows}), "allocator accessed counts mismatch")
        require(sorted({int(v) for v in obj["dirtyCounts"]}) == sorted({r["dirtyPages"] for r in rows}), "allocator dirty counts mismatch")
    elif style == "copy-series":
        require(int(obj["count"]) == len(rows), "copy sample count mismatch")
        summary_audit(obj["summary"], t, rows)
        require(int(obj["totalInstructions"]) == sum(r["instructions"] for r in rows), "copy instruction total mismatch")
        require(number_equal(obj["meanInstructions"], sum(r["instructions"] for r in rows) / len(rows)), "copy instruction mean mismatch")
        require(sorted({int(v) for v in obj["instructions"]}) == sorted({r["instructions"] for r in rows}), "copy debit values mismatch")
        require(sorted({int(v) for v in obj["pageInstructions"]}) == sorted({r["pageInstructions"] for r in rows}), "copy page fee values mismatch")
        require(all(r["accessedRanges"] == obj["accessed"] and r["dirtyRanges"] == obj["dirty"] for r in rows), "copy region sets mismatch")
    elif style != "snapshot":
        raise ValueError(f"unknown selected-reference style {style}")


def nested_sources_audit(documents, raw_files):
    """Verify explicitly frozen source manifests against retained source bytes."""
    checks = 0
    for area in ("raw",):
        key = f"{area}/results.json"
        if key not in documents:
            continue
        d = documents[key]
        for name, expected in d["sourceManifest"].items():
            require(sha(documents[f"{area}/source-and-tools/{name}"]) == expected, "raw final source hash mismatch")
            checks += 1
        for name, artifact in d["artifacts"].items():
            base = f"raw/artifacts/{name}/"
            require(sha(documents[base + "probe.wasm"]) == artifact["artifactSha256"], "raw artifact hash mismatch")
            require(len(documents[base + "probe.wasm"]) == artifact["wasmBytes"], "raw artifact byte count mismatch")
            for filename, expected in artifact["sourceHashes"].items():
                require(sha(documents[base + "source/" + filename]) == expected, "raw artifact source hash mismatch")
                checks += 1
    key = "collections/artifacts/final-source-manifest.json"
    if key in documents:
        archive = documents["collections/artifacts/final-study-source.tgz"]
        with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as tf:
            members = {safe_name(m.name): tf.extractfile(m).read() for m in tf if m.isfile()}
        for f in documents[key]:
            data = members[f["path"]]
            require(sha(data) == f["sha256"] and len(data) == f["bytes"], "collections source archive mismatch")
            checks += 1
        d = documents["collections/api-probes/results.json"]
        for probe in d["probes"]:
            name = f"collections/api-probes/{probe['name']}.rs"
            require(sha(documents[name]) == probe["sourceSha256"], "native API probe source mismatch")
            require((probe["exitCode"] == 0) == probe["expectedSuccess"], "API probe unexpected outcome")
            checks += 1
        for source in d["sources"]:
            name = "collections/api-probes/pinned-source/" + source["path"].split("/library/", 1)[1]
            require(sha(documents[name]) == source["sha256"], "pinned API source mismatch")
            checks += 1
        result = documents["collections/results.json"]
        capabilities = result["actualWasmCapabilities"]
        for key in ("inPoolBeforeGrow", "growMoved", "inPoolAfterGrow", "vecCloneInPool", "boxInPool", "boxCloneInPool",
                    "stringObjectInPool", "clonedStringObjectInPool", "nestedVecPayloadInPool", "clonedNestedVecPayloadInPool",
                    "hashValueInPool", "hashCloneValueInPool"):
            require(int(capabilities[key]) == 1, f"allocator capability failed: {key}")
        for key in ("stringPayloadInPool", "clonedStringPayloadInPool", "liveAfterDrop", "liveAfterTreeDrops", "liveAfterHashDrops"):
            require(int(capabilities[key]) == 0, f"allocator ownership/deallocation result mismatch: {key}")
        require(capabilities["finalAllocationCount"] == capabilities["finalFreeCount"], "allocator live allocation leak in capability proof")
        capacity = dict(zip(result["nearCapacity"]["fields"], map(int, result["nearCapacity"]["values"])))
        for key in ("additionalAllocationRejected", "growRejected", "oldContentsPreservedAfterFailedGrow"):
            require(capacity[key] == 1, "near-capacity allocation safety failed")
        require(capacity["liveAfterAllDrops"] == 0 and capacity["allocations"] == capacity["frees"], "near-capacity deallocation mismatch")
        analysis = documents["collections/full/analysis.json"]
        full = documents["collections/full/results.json"]
        analysis_rows = {(r["case"], r["name"]): r for r in analysis["sequences"]}
        total_executions = 0
        for case in full["cases"]:
            for seq in case["sequences"]:
                name = seq["trace"].split("/results/", 1)[1].removesuffix(".gz")
                rs = documents[name]["executions"]
                a = analysis_rows[(case["label"], seq["name"])]
                total_executions += len(rs)
                for field, values in (("instructions", [int(r["instructions"]) for r in rs]),
                        ("pageAccessInstructions", [int(r["page_access_instructions"]) for r in rs]),
                        ("accessedRegions", [ranges_count(r["accessed_pages"]) for r in rs]),
                        ("dirtyRegions", [ranges_count(r["dirty_pages"]) for r in rs])):
                    require(int(a[field]) == sum(values) and int(a[field + "Min"]) == min(values)
                            and int(a[field + "Max"]) == max(values), "collections analysis range/total mismatch")
                    require(number_equal(a[field + "Mean"], sum(values) / len(values)), "collections analysis mean mismatch")
        require(total_executions == analysis["executions"] == result["businessMeasuredExecutions"], "collections aggregate execution count mismatch")
    key = "ic-review/source-receipt.json"
    if key in documents:
        d = documents[key]
        catalog = documents["ic-review/compiled-catalog.json"]
        # JSON values are retained separately from bytes; the byte-level packet
        # manifest checks the catalog's original exact encoding.
        require(d["catalog"]["embedded_server_binary_sha256"] == PIN, "catalog server identity mismatch")
        require(sha(raw_files["ic-review/compiled-catalog.json"]) == d["catalog"]["raw_json_sha256"], "compiled catalog exact hash mismatch")
        for source in d["ic"]["reviewed_files"] + d["catalog"]["source_files"]:
            name = "ic-review/pinned-source/" + source["path"].split("/srv/shared/ic/", 1)[1]
            require(sha(documents[name]) == source["sha256"], "IC reviewed/catalog source mismatch")
            require(len(documents[name]) == source["bytes"], "IC source size mismatch")
            checks += 1
    for area in ("allocator", "allocator-v2"):
        key = area + "/artifact-manifest.json"
        if key not in documents:
            continue
        for artifact in documents[key]:
            name = area + "/artifacts/" + Path(artifact["installedGzipPath"]).name
            data = raw_files[name]
            require(sha(data) == artifact["installedGzipSha256"] and len(data) == artifact["installedGzipBytes"], "allocator install payload mismatch")
            decoded = gzip.decompress(data)
            require(sha(decoded) == artifact["rawSha256"] and len(decoded) == artifact["rawBytes"], "allocator raw module mismatch")
            checks += 1
        receipt = documents[area + "/build-receipt.json"]
        for source in receipt["inputs"]:
            if "/probe/" not in source["path"]:
                continue
            basename = Path(source["path"]).name
            name = area + ("/sources/v1/" if area == "allocator" and basename in ("Cargo.toml", "Cargo.lock", "lib.rs", "build.sh") else "/sources/") + basename
            require(sha(raw_files[name]) == source["sha256"], "allocator frozen source mismatch")
            require(len(raw_files[name]) == source["bytes"], "allocator frozen source size mismatch")
            checks += 1
        if area == "allocator-v2":
            for proof in documents["allocator-v2/run1/results.json"]["safety"]:
                values = list(map(int, proof["safetyReport"]))
                require(len(values) == 27 and values[26] == 1 and values[17] == 0, "allocator safety result mismatch")
                require(len(set(values[:17])) == 17, "allocator simultaneous allocations overlap")
                scratch = [p for p in values[:17] if values[18] <= p < values[18] + 24576]
                require(len(scratch) == (16 if "scratch" in proof["policy"] else 0), "allocator scratch overflow routing mismatch")
                if proof["policy"].startswith("compact"):
                    require(values[22] == 1, "allocator failed-reallocation safety result mismatch")
    if "rsx/final-source-hashes.json" in documents:
        for name, expected in documents["rsx/final-source-hashes.json"]["files"].items():
            require(sha(raw_files["rsx/final-source/" + name]) == expected, "RSX selected source mismatch")
            checks += 1
        for receipt in documents["rsx/artifact-receipts.json"]:
            manifest_name = "rsx/" + receipt["manifest"]
            require(sha(raw_files[manifest_name]) == receipt["manifestSha256"], "RSX canonical manifest mismatch")
            manifest = documents[manifest_name]
            require(manifest["wasmSha256"] == receipt["wasmSha256"] and manifest["sourceUnchangedDuringBuild"], "RSX canonical build identity mismatch")
            wasm_name = manifest_name.removesuffix(".manifest.json") + ".wasm"
            require(sha(raw_files[wasm_name]) == receipt["wasmSha256"], "RSX deployed module mismatch")
            checks += 1
        for variant in documents["rsx/results.json"]["variants"]:
            run = documents[f"rsx/runs/{variant['name']}/results.json"]
            require(run["artifact"]["wasmSha256"] == variant["wasmSha256"], "RSX aggregate artifact mismatch")
            datasets = {d["name"]: d for d in run["datasets"]}
            for scenario in variant["scenarios"]:
                phases = {p["method"]: p for p in datasets[scenario["name"]]["phases"]}
                for method in scenario["methods"]:
                    summary = phases[method["method"]]["repeated"]["summary"]
                    require(int(summary["observedExecutions"]) == method["calls"], "RSX aggregate sample count mismatch")
                    rs = summary["rows"]
                    require(sum(int(r["instructions"]) for r in rs) == method["totalInstructions"] and
                            sum(int(r["pageAccessInstructions"]) for r in rs) == method["totalPageInstructions"], "RSX aggregate total mismatch")
                    require(number_equal(method["perCall"]["instructions"], method["totalInstructions"] / len(rs)), "RSX aggregate mean mismatch")
    if "copy-review/results.json" in documents:
        artifact = documents["copy-review/results.json"]["artifact"]
        require(sha(raw_files["copy-review/artifact/probe.wasm"]) == artifact["wasmSha256"], "copy module mismatch")
        for name, expected in artifact["sources"].items():
            require(sha(raw_files["copy-review/artifact/source/" + name]) == expected, "copy frozen source mismatch")
            checks += 1
    if "gaps/rollback/artifact/build.json" in documents:
        artifact = documents["gaps/rollback/artifact/build.json"]
        require(sha(raw_files["gaps/rollback/artifact/probe.wasm"]) == artifact["wasmSha256"], "rollback module mismatch")
        for name, expected in artifact["sources"].items():
            require(sha(raw_files["gaps/rollback/artifact/source/" + name]) == expected, "rollback frozen source mismatch")
            checks += 1
    return checks


def load_packet(root, packet):
    path = root / packet["file"]
    data = path.read_bytes()
    require(sha(data) == packet["sha256"] and len(data) == packet["bytes"], f"packet hash/size mismatch: {path.name}")
    metadata = json.loads((root / packet["manifest"]).read_bytes())
    require(sha((root / packet["manifest"]).read_bytes()) == packet["manifestSha256"], "packet manifest hash mismatch")
    expected = {"chunks/" + key: size for key, size in metadata["chunks"].items()}
    documents, raw_files = {}, {}
    blobs = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:*") as tf:
        seen = set()
        for member in tf:
            name = safe_name(member.name)
            require(member.isfile() and name not in seen and name in expected, f"unexpected/duplicate packet member: {name}")
            seen.add(name)
            raw = tf.extractfile(member).read()
            require(len(raw) == expected[name] and sha(raw) == name.split("/", 1)[1], f"chunk hash/size mismatch: {name}")
            blobs[name.split("/", 1)[1]] = raw
        require(seen == set(expected), "packet files missing")
    for entry in metadata["files"]:
        name = safe_name(entry["name"])
        require(name not in raw_files, f"duplicate reconstructed file: {name}")
        raw = b"".join(blobs[key] for key in entry["chunks"])
        require(len(raw) == entry["bytes"] and sha(raw) == entry["sha256"], f"reconstructed hash/size mismatch: {name}")
        raw_files[name] = raw
        documents[name] = json.loads(raw) if name.endswith(".json") else raw
    return metadata, documents, raw_files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", type=Path, default=Path(__file__).resolve().parent / "evidence")
    parser.add_argument("--area", action="append", help="check only named packet areas")
    parser.add_argument("--extract", type=Path, help="write verified retained files to a new directory")
    parser.add_argument("--json", type=Path, help="save the offline verification receipt")
    args = parser.parse_args()
    root = args.evidence.resolve()
    index = json.loads((root / "manifest.json").read_bytes())
    require(index["format"] == "rust-page-control-evidence-v1", "unknown evidence format")
    require(index["serverSha256"] == PIN, "evidence server identity mismatch")
    if args.area:
        require(set(args.area) <= {p["area"] for p in index["packets"]}, "unknown evidence area requested")
    if args.extract:
        require(not args.extract.exists(), "--extract destination must not already exist")
    output = {"offline": True, "serverSha256": PIN, "areas": [], "limitations": index["limitations"]}
    source_checks = 0
    for packet in index["packets"]:
        if args.area and packet["area"] not in args.area:
            continue
        metadata, documents, raw_files = load_packet(root, packet)
        files_by_name = {e["name"]: e for e in metadata["files"]}
        counts = Counter()
        for selected in metadata["traces"]:
            name = selected["name"]
            raw, t = raw_files[name], documents[name]
            status = selected["status"]
            allow_missing = status == "rejected-exposure"
            audited, rows = trace_audit(t, strict=not allow_missing)
            require(audited == selected["audit"], f"trace summary changed: {name}")
            receipt = documents[selected["receipt"]]
            receipt_audit(receipt, raw, files_by_name[name], t, rows, allow_missing)
            for claim in selected.get("claims", []):
                claim_audit(claim, {**documents, **{k: v for k, v in raw_files.items() if k.endswith("trace.json")}}, t, rows)
            if status == "rejected-exposure":
                require(receipt["summary"].get("cacheOrNoWasmExecution") or int(receipt["summary"].get("missingExecutionRows", 0)) or receipt.get("callError") or not rows or any(r["outcome"] != "reply" for r in rows),
                        "rejected exposure has no recorded failure/cache/trap signal")
            counts[status + ":traces"] += 1
            counts[status + ":executions"] += len(rows)
            counts["profiles"] += len(audited["profiles"])
        output["areas"].append({"area": packet["area"], "files": len(metadata["files"]),
                                "packetBytes": packet["bytes"], "counts": dict(counts),
                                "hashOnlyFiles": len(metadata.get("hashOnly", []))})
        source_checks += nested_sources_audit(documents, raw_files)
        for note in ([packet["notes"]] if "notes" in packet else []) + packet.get("additionalNotes", []):
            raw = (root / safe_name(note["file"])).read_bytes()
            require(sha(raw) == note["sha256"] and len(raw) == note["bytes"], "portable note copy hash mismatch")
            require(sha(raw_files[note["originalMember"]]) == note["originalSha256"], "original note hash mismatch")
        if args.extract:
            args.extract.mkdir(parents=True, exist_ok=True)
            for name, raw in raw_files.items():
                destination = args.extract / safe_name(name)
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(raw)
        print(f"PASS {packet['area']}: {len(metadata['files'])} files, {len(metadata['traces'])} traces")
    output["sourceChecks"] = source_checks
    if args.json:
        args.json.write_text(json.dumps(output, indent=2) + "\n")
    print(f"PASS offline evidence; {output['sourceChecks']} frozen source checks; no builds or calls")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, tarfile.TarError, json.JSONDecodeError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        sys.exit(1)
