#!/usr/bin/env python3
"""Extract this full Small comparison; never build, run a guest, or read sources.

With --collect-from, read the named recorded JSON/log receipts and create the
public inputs. Otherwise regenerate every table/report from the bundled inputs.
Only recorded totals are used; exact arithmetic derives means and percentages.
"""
import argparse
import csv
import hashlib
import io
import json
import re
import shlex
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
PRIMARY_EXAMPLES = [
    "network-following-page-50", "network-followers-hub-50", "following-feed-50",
    "people-suggestions-20", "tagged-topics-50", "related-topics-10",
    "post-backlinks-hub-50", "conversation-context-8-64-256",
]
PHASES = ["installed", "populated", "graphPopulated", "beforeLifecycle", "afterLifecycle"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_json(path):
    return json.loads(path.read_bytes())


def dump(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def identity(path):
    data = path.read_bytes()
    return {"file": path.name, "bytes": len(data), "sha256": sha(data)}


def rational(total, denominator):
    return str(Fraction(int(total), int(denominator)))


def csv_text(rows):
    output = io.StringIO(newline="")
    writer = csv.DictWriter(output, fieldnames=list(rows[0]))
    writer.writeheader()
    writer.writerows(rows)
    return output.getvalue()


def trace_summary(value):
    return {
        key: value[key] for key in [
            "instructionTotalsComplete", "memoryDetailsComplete", "expectedCalls",
            "observedExecutions", "missingExecutionRows", "droppedExecutions",
        ] if key in value
    } | {"replicated": {
        key: item for key, item in value.get("groups", {}).get("replicated", {}).items()
        if key in ["executions", "instructions", "pageAccessInstructions", "committed", "discarded"]
    }}


def collect(root, comparison_bytes):
    comparison = json.loads(comparison_bytes)
    result = {
        "format": "forum-app-full-small-public-qualification-v1",
        "comparisonSha256": sha(comparison_bytes),
        "mergedMainCommit": "b3f634d8",
        "scope": "Recorded full Small qualification only; no scale extrapolation.",
        "runs": {},
        "functions": [],
        "publicSourceBoundary": (
            "Both measured guests include the same local SDK inputs. This packet "
            "contains receipt identities, not unpublished SDK changes, source "
            "archives, binaries, traces, or source inventories. Analysis is "
            "reproducible from these inputs; rebuilding exact guests additionally "
            "requires the receipt-pinned compiler and source inputs."
        ),
    }
    full_runs = {}
    for side, directory, artifact_directory, native_log in [
        ("before", "forum-baseline-small-04", "artifacts-forum-baseline-01", "full-feature-native-attempt3.log"),
        ("after", "forum-app-candidate-small-01", "artifacts-forum-app-candidate-01", "app-candidate-native.log"),
    ]:
        run_path = root / directory / "results.json"
        receipt_path = root / directory / "receipt.json"
        manifest_path = root / artifact_directory / "forum-analytics-bench.manifest.json"
        run, receipt, manifest = map(read_json, [run_path, receipt_path, manifest_path])
        assert identity(run_path)["sha256"] == comparison[side]["sha256"]
        assert identity(manifest_path)["sha256"] == comparison[side]["artifact"]["manifestSha256"]
        assert run["status"] == "PASS"
        full_runs[side] = run
        output = {Path(row["path"]).name: row for row in manifest["outputs"]}
        build = manifest["canonicalBuild"]
        artifact = comparison[side]["artifact"]
        installed_hash_bytes = run["installed"]["status"]["module_hash"][0]
        installed_hash = bytes(int(installed_hash_bytes[str(index)]) for index in range(32)).hex()
        assert installed_hash == artifact["installationPayloadSha256"]
        native_path = root / "preflight" / native_log
        native = re.search(r"test result: ok\. (\d+) passed; (\d+) failed", native_path.read_text())
        assert native and int(native.group(2)) == 0
        primary = [row for row in run["rows"] if not row.get("diagnostic", False)]
        assert all(
            group["unavailableInstructionCounters"] == 0
            and group["unavailableMemoryDetails"] == 0
            for row in primary for group in row["groups"].values()
        )
        result["runs"][side] = {
            "resultReceipt": identity(run_path),
            "runReceipt": identity(receipt_path),
            "manifestReceipt": identity(manifest_path),
            "native": {"passed": int(native.group(1)), "failed": 0, "logReceipt": identity(native_path)},
            "started": run["started"],
            "totalRows": len(run["rows"]),
            "primaryRows": len(primary),
            "primarySamples": sum(row["samples"] for row in primary),
            "primaryPhysicalCalls": sum(row["calls"] for row in primary),
            "hostRunMillis": run["hostMillis"],
            "artifact": {
                "sourceCommit": artifact["commit"],
                "preparedWasm": {key: output["forum-analytics-bench.wasm"][key] for key in ["bytes", "sha256"]},
                "gzipInstallationPayload": {
                    "bytes": int(run["installed"]["status"]["memory_metrics"]["wasm_binary_size"]),
                    "sha256": artifact["installationPayloadSha256"],
                    "bytesSource": "Recorded installed canister wasm_binary_size; runner installs gzipSync(prepared wasm).",
                },
                "wireSha256": artifact["interfaceSha256"],
                "sourceInventoryReceipt": {
                    key: output["forum-analytics-bench.source-before.json"][key] for key in ["bytes", "sha256"]
                },
                "capturedSourceFiles": artifact["sourceFiles"],
                "verifiedSourceAndOutputFiles": artifact["filesChecked"],
                "collectionPolicy": artifact["archivedCollectionPolicy"],
                "sourceUnchangedDuringBuild": manifest["sourceUnchangedDuringBuild"],
            },
            "buildClass": {
                "target": build["target"], "toolchain": build["toolchain"],
                "compiler": manifest["compiler"], "features": build["features"],
                "profile": build["profile"], "cargoProfile": build["cargo_profile"],
                "fingerprint": build["cargo_fingerprint"],
                "debug": {key: build["debug"][key] for key in ["debuginfo", "strip", "deployed_debug"]},
                "rustflags": [flag for flag in build["rustflags"] if not flag.startswith("--remap-path-prefix=")],
                "wasmToolSha256": build["wasm_tool_sha256"],
            },
            "server": {key: run["session"][key] for key in [
                "binarySha256", "binaryVersion", "catalogSha256", "settings", "node",
            ]} | {"picPackage": {key: run["session"]["picPackage"][key] for key in ["version", "sha256"]}},
            "hostInputs": {name: {key: item[key] for key in ["bytes", "sha256"]} for name, item in run["host"].items()},
            "recordedRunCommand": "node bench/forum-analytics/run.mjs " + shlex.join(receipt["argv"]),
            "recordedRunWorkingDirectory": "harness",
            "capacity": {phase: {
                "totalCanisterBytes": run[phase]["status"]["memory_size"],
                "metrics": run[phase]["status"]["memory_metrics"],
            } for phase in PHASES},
            "graphChecks": run["graphAccuracy"]["checks"],
            "graphSampleCounts": {kind: len(run["graphAccuracy"][kind]) for kind in ["sampledUsers", "sampledTopics", "sampledPosts"]},
            "firstFollowGrowth": {"status": run["firstFollowGrowth"]["status"], "rollback": trace_summary(run["firstFollowGrowth"]["rollback"].get("summary", {}))},
            "hiddenPrefix": {key: run["hiddenPrefix"][key] for key in ["status", "hiddenRelatedPosts", "visibleTailPosts", "setupCalls"]},
            "lifecycle": [{"name": item["name"], "status": item["status"]} | (
                {"trace": trace_summary(item["summary"])} if "summary" in item else {}
            ) for item in run["lifecycle"]],
            "graphProfilePairs": run["graphProfilePairs"],
            "additionalQualifications": {kind: run[kind]["status"] for kind in ["expiry", "longResolution", "engagementCapacity"]},
            "population": {key: run["population"][key] for key in ["batches", "instructions", "pageFees"]},
            "graphPopulation": {key: run["graphPopulation"][key] for key in ["calls", "instructions", "includedHeapPageFees", "exactEdges", "hostMillis"]},
            "primaryCompleteCountersAvailable": True,
            "separateStablePageFeesAvailable": all(row["stablePageFees"] is not None for row in primary),
        }
    assert result["runs"]["before"]["hostInputs"] == result["runs"]["after"]["hostInputs"]
    assert result["runs"]["before"]["server"] == result["runs"]["after"]["server"]
    before_rows = {row["label"]: row for row in full_runs["before"]["rows"]}
    after_rows = {row["label"]: row for row in full_runs["after"]["rows"]}
    for row in comparison["rows"]:
        if row["diagnostic"]:
            continue
        before, after = before_rows[row["scenario"]], after_rows[row["scenario"]]
        assert before["samples"] == after["samples"] == row["samples"]
        assert before["calls"] == after["calls"] == row["calls"]
        assert before["callsPerSample"] == after["callsPerSample"]
        assert before["replyDigest"] == after["replyDigest"]
        assert set(before["functions"]) == set(after["functions"])
        for side, recorded in [("before", before), ("after", after)]:
            assert Fraction(row[side + "Instructions"]) == Fraction(int(recorded["instructions"]["total"]), row["samples"])
            assert Fraction(row[side + "IncludedHeapFees"]) == Fraction(int(recorded["heapPageFees"]["total"]), row["samples"])
        for function in sorted(before["functions"]):
            a, b = before["functions"][function], after["functions"][function]
            assert a["calls"] == b["calls"]
            result["functions"].append({
                "scenario": row["scenario"], "function": function, "calls": a["calls"],
                "beforeInstructionsTotal": a["instructions"]["total"],
                "afterInstructionsTotal": b["instructions"]["total"],
                "beforeInstructionsPerCall": rational(a["instructions"]["total"], a["calls"]),
                "afterInstructionsPerCall": rational(b["instructions"]["total"], b["calls"]),
                "beforeIncludedHeapFeesPerCall": rational(a["pageFees"]["total"], a["calls"]),
                "afterIncludedHeapFeesPerCall": rational(b["pageFees"]["total"], b["calls"]),
            })
    result["appOnlySourceProof"] = read_json(root / "app-candidate-source-build-proof.json")
    result["unchangedRrtControlProof"] = read_json(root / "app-candidate-rrt-reuse-proof.json")
    # Keep the public per-function inputs compact instead of repeating ten
    # dictionary keys for every row. CSV expansion preserves the column order.
    result["functionColumns"] = list(result["functions"][0])
    result["functions"] = [list(row.values()) for row in result["functions"]]
    return result


def report(comparison, qualification, rows, summary):
    before, after = (qualification["runs"][side] for side in ["before", "after"])
    by_name = {row["scenario"]: row for row in rows}
    lines = [
        "# App-only graph optimization: full Small qualification",
        "",
        "**Full Small PASS: 21 cheaper, 64 tied, 0 costlier primary scenarios; exact protocol and returned replies match.** "
        "This is the complete suite, not the graph-only screen. Each run contains 101 rows: 85 primary rows, "
        "1,315 primary samples and 1,811 physical calls; 16 diagnostic/profile rows stay separate.",
        "",
        "The seeded Small forum contains **100 users, 16 categories, 200 topics, 2,000 posts and 6,000 likes**. "
        "Graph seeding adds 792 follows, 800 topic-tag edges, 1,800 reply parents and 800 citations. "
        "These results establish this fixture's behavior and costs; they do not establish a 300,000-user/1,000,000-post speedup.",
        "",
        "The app change batches scoped read-only Board/Accounts projections, avoids discarded biography/title copies "
        "and small feed allocations, and selects bounded ranked results before copying payloads. Persistent layouts, "
        "public Wire schemas, graph windows, scores/reasons, cursors, authorization and visibility are unchanged.",
        "",
        "## Complete guest instructions",
        "",
        "The table shows rounded whole instruction means per scenario sample, including Wire, reply, cleanup and page fees. "
        "Every example below has 16 samples and 16 physical calls. [rows.csv](rows.csv) contains all 85 primary scenarios "
        "with exact rational means and physical denominators; [functions.csv](functions.csv) gives exact per-function totals and per-call means. "
        "Scenario suffixes denote query limits, not guaranteed response sizes. Unlike scenarios are not summed into throughput.",
        "",
        "| Scenario | Before instructions/sample | After instructions/sample | Reduction | Included heap fees/sample, before → after |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for name in PRIMARY_EXAMPLES:
        row = by_name[name]
        reduction = -float(Fraction(row["instructionDeltaPercent"]))
        lines.append(f'| {name} | {round(Fraction(row["beforeInstructions"])):,} | {round(Fraction(row["afterInstructions"])):,} | {reduction:.3f}% | {round(Fraction(row["beforeIncludedHeapFees"])):,} → {round(Fraction(row["afterIncludedHeapFees"])):,} |')
    lines += [
        "",
        "The original ordinary forum scenarios and follow/citation/reply mutations remain tied in instructions. "
        "Topic-tag validation/projection also gets cheaper. Included heap fees are already part of the instruction "
        "column: do not add them again. Separate stable-page-fee counters are unavailable, not zero.",
        "",
        "## Population and capacity tradeoffs",
        "",
        "| Recorded admission phase | Calls each | Before instructions | After instructions | Included fees, before → after |",
        "| --- | ---: | ---: | ---: | ---: |",
        f'| Ordinary forum seed | {comparison["population"]["before"]["batches"]} | {int(comparison["population"]["before"]["instructions"]):,} | {int(comparison["population"]["after"]["instructions"]):,} | {int(comparison["population"]["before"]["pageFees"]):,} → {int(comparison["population"]["after"]["pageFees"]):,} |',
        f'| Exact graph seed | {comparison["graphPopulation"]["before"]["calls"]} | {int(comparison["graphPopulation"]["before"]["instructions"]):,} | {int(comparison["graphPopulation"]["after"]["instructions"]):,} | {int(comparison["graphPopulation"]["before"]["includedHeapPageFees"]):,} → {int(comparison["graphPopulation"]["after"]["includedHeapPageFees"]):,} |',
        "",
        "These are complete recorded committed seed calls, including preparation. Other setup, hidden-prefix "
        "and lifecycle work remains separately recorded; these two phases are not a total run-cost estimate.",
        "",
        "| Bytes | Before | After |",
        "| --- | ---: | ---: |",
        f'| Prepared Wasm | {before["artifact"]["preparedWasm"]["bytes"]:,} | {after["artifact"]["preparedWasm"]["bytes"]:,} |',
        f'| Gzip installation payload | {before["artifact"]["gzipInstallationPayload"]["bytes"]:,} | {after["artifact"]["gzipInstallationPayload"]["bytes"]:,} |',
    ]
    for phase in PHASES:
        lines.append(f'| Main canister total capacity: {phase} | {int(before["capacity"][phase]["totalCanisterBytes"]):,} | {int(after["capacity"][phase]["totalCanisterBytes"]):,} |')
    lines += [
        "",
        "The compressed payload and reported total capacity grow **5,104 bytes**. Heap capacity remains "
        "16,842,752 bytes; stable capacity is 3,801,088 after graph population and 7,864,320 after the later lifecycle "
        "fixture for both artifacts. Capacity is reserved/grown memory, not live application allocation. "
        "The gzip identity is distinct from prepared Wasm; the recorded installed module hash matches the gzip payload hash.",
        "",
        "## Correctness and timing limits",
        "",
        "Native gates pass 106 tests before and 110 after. Both complete IC runs pass all graph checks, the first-follow "
        "directory-growth trap/restoration, five graph mutation traps, five ordinary mutation traps, a 131-hidden/3-visible "
        "advancing-cursor fixture, populated same-code KEEP with fresh work, partial archive continuation, rolling expiry, "
        "long resolution and category-capacity checks. Graph oracle checks sample 17 users, topics and posts per run. "
        "Five graph profile/unprofiled pairs have identical replies and zero complete-instruction/page-fee delta. "
        "This does not establish arbitrary cross-version upgrades.",
        "",
        "Host timing is diagnostic and includes transport/oracle/trace work; sessions overlapped other host workloads. "
        "It is not simulated IC latency or evidence of a latency speedup. For example:",
        "",
        "| Host wall p50 milliseconds | Before | After |",
        "| --- | ---: | ---: |",
    ]
    for name in ["following-feed-50", "people-suggestions-20", "tagged-topics-50", "conversation-context-8-64-256"]:
        row = by_name[name]
        lines.append(f'| {name} | {row["beforeHostP50Millis"]:.3f} | {row["afterHostP50Millis"]:.3f} |')
    lines += [
        "",
        "## Identities and reproduction",
        "",
        f'Baseline source commit: `{before["artifact"]["sourceCommit"]}`. Measured candidate source commit: '
        f'`{after["artifact"]["sourceCommit"]}`; the app change was later merged as Main `b3f634d8`.',
        "",
        f'Prepared Wasm SHA-256 before: `{before["artifact"]["preparedWasm"]["sha256"]}`. '
        f'After: `{after["artifact"]["preparedWasm"]["sha256"]}`.',
        "",
        f'Both use server `{before["server"]["binaryVersion"]}`, SHA-256 '
        f'`{before["server"]["binarySha256"]}`, and Wire SHA-256 `{before["artifact"]["wireSha256"]}`. '
        "[qualification.json](qualification.json) pins manifest/source-inventory/gzip identities, compiler/build class, "
        "all host-input hashes, sample/function totals and individual recovery outcomes.",
        "",
        "Both measured guests include **identical local SDK inputs** (446 captured inputs matched). "
        "The packet omits their unpublished contents, source archives, binaries and raw traces. "
        "Its tables can be reproduced independently; rebuilding the exact guests requires those separately retained "
        "receipt-pinned inputs. Exact unchanged Nyxus/Hylix RRT control inventories allowed reuse of the already-qualified "
        "Heavy16 controls; no second RRT build/run or RRT speedup is claimed.",
        "",
        "Regenerate and check the compact packet without building or running a guest:",
        "",
        "```sh",
        "python3 extract.py --check",
        "sha256sum -c SHA256SUMS",
        "```",
        "",
        "To select the same primary rows directly from the original comparison, use its recorded file as input:",
        "",
        "```sh",
        "python3 extract.py --comparison /path/to/comparison-app-small-01/comparison.json --check",
        "```",
        "",
        "The recorded full-run commands, from the frozen harness checkout, were:",
        "",
        "```sh",
        before["recordedRunCommand"],
        after["recordedRunCommand"],
        "```",
        "",
        "The matched build class used the canonical builder with `--features rollback-probe --offline --locked --debug` "
        "for `bench/forum-analytics/Cargo.toml`, target `wasm64-unknown-unknown`, toolchain `nightly-2026-10-15`, "
        "thin LTO/codegen-units 1/opt-level 3, panic abort, SIMD128, content fingerprints and the same canonical integration path. "
        "The debug sidecar retained DWARF; the deployed artifact records `deployed_debug=false`. These commands are provenance, not a claim "
        "that an unpinned checkout recreates the recorded binaries.",
        "",
        "The packet was extracted from existing JSON only. No guest instructions were remeasured or invented.",
    ]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collect-from", type=Path, help="Local recorded results directory; never source archives")
    parser.add_argument("--comparison", type=Path)
    parser.add_argument("--out", type=Path, default=HERE)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    output = args.out.resolve()
    output.mkdir(parents=True, exist_ok=True)
    comparison_path = args.comparison or (
        args.collect_from / "comparison-app-small-01/comparison.json" if args.collect_from else HERE / "comparison.json"
    )
    comparison_bytes = comparison_path.read_bytes()
    comparison = json.loads(comparison_bytes)
    assert comparison["fixture"] == "small" and comparison["graphDiagnosticScreenOnly"] is False
    assert comparison["status"] == "PASS_EXACT_PROTOCOL_AND_REPLIES" and not comparison["replyMismatchRows"]
    qualification = collect(args.collect_from, comparison_bytes) if args.collect_from else read_json(HERE / "qualification.json")
    assert sha(comparison_bytes) == qualification["comparisonSha256"]
    rows = [row for row in comparison["rows"] if not row["diagnostic"]]
    assert len(rows) == 85 and all(row["replyDigestEqual"] for row in comparison["rows"])
    signs = [Fraction(row["instructionDelta"]) for row in rows]
    summary = {
        "scopeLabel": "fullSmall", "fixture": comparison["fixture"], "config": comparison["config"],
        "comparisonSha256": sha(comparison_bytes), "fullSuite": True,
        "primaryRows": len(rows), "primarySamples": sum(row["samples"] for row in rows),
        "primaryPhysicalCalls": sum(row["calls"] for row in rows),
        "diagnosticRowsExcluded": sum(row["diagnostic"] for row in comparison["rows"]),
        "cheaper": sum(sign < 0 for sign in signs), "tied": sum(sign == 0 for sign in signs),
        "costlier": sum(sign > 0 for sign in signs), "allRecordedRepliesEqual": True,
        "scope": comparison["scope"],
    }
    assert (summary["cheaper"], summary["tied"], summary["costlier"]) == (21, 64, 0)
    assert summary["primarySamples"] == 1315 and summary["primaryPhysicalCalls"] == 1811
    generated = {
        "comparison.json": comparison_bytes,
        "qualification.json": dump(qualification).encode(),
        "summary.json": dump(summary).encode(),
        "rows.csv": csv_text(rows).encode(),
        "functions.csv": csv_text([
            dict(zip(qualification["functionColumns"], row, strict=True))
            for row in qualification["functions"]
        ]).encode(),
        "README.md": report(comparison, qualification, rows, summary).encode(),
    }
    generated["SHA256SUMS"] = ("".join(
        f"{sha(data)}  {name}\n" for name, data in sorted(generated.items())
    ) + f"{sha(Path(__file__).read_bytes())}  extract.py\n").encode()
    for name, data in generated.items():
        path = output / name
        if args.check:
            assert path.read_bytes() == data, f"Generated file differs: {name}"
        else:
            path.write_bytes(data)
    print(dump({"status": "PASS", "mode": "check" if args.check else "extract", "summary": summary}))


if __name__ == "__main__":
    main()
