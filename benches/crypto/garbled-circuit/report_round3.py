#!/usr/bin/env python3
"""Report completed round-3 artifacts; never build or substitute projected costs."""
import argparse
from decimal import Decimal
import hashlib
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EVIDENCE = ROOT / "research/crypto/experiments/2026-10-31-garbled-circuit"
OUTPUT = ROOT / "research/crypto/benchmarks/2026-10-31-garbled-circuit-round3.md"
SUITE = "c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf"
PIC = "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6"
PROFILES = ("game-prg-chacha8-v1", "game-prg-chacha12-v1", "control-prg-chacha20-v1")
FIELDS = ("raw_cost", "whole_message_cost", "page_fee_cost")
GC_CASES = ("xor", "gf-double", "aes-setup", "aes-block", "gate-hash", "and-garble", "and-evaluate",
            "prg-init", "prg-session-init", "prg-session-stream", "prg-secret32",
            "eq8-garble-gate-only", "eq8-evaluate-gate-only")
FINAL_FEATURES = {"game-prg-simd", "prg-simd", "prg-xof4"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def transcript(row):
    return [sample["reply"]["checksums"] for sample in row["samples"]]


class Dataset:
    def __init__(self, directory, count, features, final=False, game_cases=50):
        self.directory = directory.resolve()
        self.artifact = read(self.directory / "artifact.json")
        self.correctness = read(self.directory / "correctness.json")
        self.host = read(self.directory / "host-receipt.json")
        self.session = read(self.directory / "session/receipt.json")
        self.result = read(self.directory / "results.json")
        require(self.result["status"] == "PASS", f"Incomplete results: {directory}")
        require(self.session["binarySha256"] == PIC, f"Different PocketIC: {directory}")
        require(set(self.artifact["features"]) == set(features), f"Different features: {directory}")
        self.rows, controls, blocked = {}, 0, 0
        for row in self.result["rows"]:
            if row["status"] == "BLOCKED":
                blocked += 1
                require(all(row[field] is None for field in ("raw_cost", "harness_cost", "adjusted_cost", "cost_per_query")),
                        f"Invented OT cost: {directory}")
                continue
            require(row["status"] == "MEASURED" and row["sample_count"] == 2, f"Incomplete population: {directory}")
            require(row["wall_time_median_ns"] is None and row["wall_time_p95_ns"] is None
                    and row["peak_heap_bytes"] is None, f"Unqualified timing/heap statistic: {directory}")
            require(all(row[field] is None for field in ("sent_payload_bytes", "received_payload_bytes",
                    "sent_framing_bytes", "received_framing_bytes", "rounds")), f"Invented network measurement: {directory}")
            require(row["source_commit"] == self.artifact["commit"]
                    and row["artifact_hash"] == self.artifact["wasmSha256"], f"Row artifact mismatch: {directory}")
            require(len(row["samples"]) == 2 and all(s["ok"] and s["reply"]["ok"]
                    and s["endpoint"]["memoryDetailsAvailable"] for s in row["samples"]), f"Failed sample: {directory}")
            if row["benchmark"].endswith(".empty-harness"):
                controls += 1
                continue
            key = row["benchmark"], row["batch"], row["prg_bytes"]
            require(key not in self.rows, f"Duplicate population: {key}")
            self.rows[key] = row
        require((len(self.rows), controls, blocked) == (count, count, 52), f"Unexpected populations: {directory}")
        expected = {"native_exhaustive_pairs": 65536, "wasm_bounded_pairs": 1024, "xof_bytewise_cases": 64,
                    "game_prg_bytewise_cases": game_cases,
                    "aes32_bytewise_cases": 32}
        if final:
            expected["secret_batch_bytewise_cases"] = 51
        for field, value in expected.items():
            require(self.correctness[field] == value, f"Missing qualification: {directory}/{field}")

    def row(self, case, batch=1000, size=0):
        row = self.rows[(case, batch, size)]
        if case.startswith(PROFILES):
            profile = case.rsplit(".", 1)[0]
            require(row["profile_id"] == profile and row["suite_id"] is None
                    and row["gc_suite_compatible"] is False and row["key_context"], f"Wrong PRG contract: {case}")
        elif not case.startswith("aes32-"):
            require(row["suite_id"] == SUITE, f"Wrong GC contract: {case}")
        return row


def per(row, field, denominator=1):
    return Decimal(row[field]) / denominator


def number(value):
    return f"{value:,.1f}"


def costs(row, denominator=1):
    return [number(per(row, field, denominator)) for field in FIELDS]


def table(headers, rows):
    return ["| " + " | ".join(headers) + " |", "| " + " | ".join("---" for _ in headers) + " |",
            *("| " + " | ".join(map(str, row)) + " |" for row in rows)]


def generate(args):
    sets = {
        "round2_gc": Dataset(args.round2_gc, 79, ("batched-aes", "prg-simd", "prg-xof4"), game_cases=44),
        "round2_game": Dataset(args.round2_game, 24, FINAL_FEATURES | {"batched-aes"}, game_cases=44),
        "combined": Dataset(args.combined, 79, FINAL_FEATURES | {"batched-aes"}),
        "aes_screen": Dataset(args.aes_screen, 79, FINAL_FEATURES | {"aes-simd"}),
        "control": Dataset(args.control, 88, FINAL_FEATURES | {"batched-aes"}, final=True),
        "selected": Dataset(args.selected, 88, FINAL_FEATURES | {"aes-simd"}, final=True),
    }
    old, game, combined, screen, control, selected = (sets[k] for k in sets)
    require(len({d.host["source"]["sdk_commit"] for d in sets.values()}) == 1, "SDK source pins differ")
    for data in sets.values():
        for key, row in data.rows.items():
            matched = selected.rows[key]
            require(row["suite_id"] == matched["suite_id"] and row.get("profile_id") == matched.get("profile_id")
                    and row.get("key_context") == matched.get("key_context"), f"Changed contract: {key}")
            require(transcript(row) == transcript(matched), f"Changed output transcript: {key}")
    require(control.correctness["native_reference_sha256"] == selected.correctness["native_reference_sha256"],
            "Final images used different native fixtures")
    counter = read(args.counter / "correctness.json")
    counter_artifact = read(args.counter / "artifact.json")
    require(read(args.counter / "results.json")["status"] == "PASS"
            and set(counter_artifact["features"]) == FINAL_FEATURES | {"aes-simd", "instrumentation"},
            "Missing separate instrumented qualification")
    require(counter["secret_batch_bytewise_cases"] == 51
            and counter["native_reference_sha256"] == selected.correctness["native_reference_sha256"],
            "Different instrumented fixtures")
    counts = counter["probe"]["reply"]["structural_counts"]["some"]
    require(int(counts["alice_hashes"]) == 28 * 1024 and int(counts["bob_hashes"]) == 14 * 1024,
            "Unexpected equality hash counts")
    audits = {}
    for name, data, directory, artifact, trace_count in (
        ("control", control, args.control, control.artifact, 712),
        ("selected", selected, args.selected, selected.artifact, 712),
        ("counter", None, args.counter, counter_artifact, 6),
    ):
        audit = read(args.review_root / (name + "-ic-audit.json"))
        require(audit["status"] == "PASS" and audit["artifact"]["wasm_sha256"] == artifact["wasmSha256"]
                and audit["artifact"]["manifest_sha256"] == artifact["manifestSha256"], f"Different audited image: {name}")
        require(audit["result_sha256"] == hashlib.sha256((directory / "results.json").read_bytes()).hexdigest()
                and audit["traces"]["trace_count"] == trace_count, f"Incomplete audited trace set: {name}")
        require(audit["populations"]["secret_batch_cases"] == 51
                and audit["populations"]["secret_batch_bytes_compared"] == 21696
                and audit["populations"]["secret_batch_rejections"] == 9, f"Incomplete bytewise batch audit: {name}")
        if data:
            require(audit["populations"]["native_checksum_items_compared"] == 48524
                    and audit["populations"]["body_rows"] == 88, f"Incomplete population audit: {name}")
        audits[name] = audit
    require(len({a["artifact"]["sdk_source_closure_sha256"] for a in audits.values()}) == 1,
            "Final SDK source closures differ")
    require(audits["selected"]["artifact"]["archive_gc_source_hashes"] ==
            audits["counter"]["artifact"]["archive_gc_source_hashes"],
            "Instrumented proof uses a different selected algorithm source")
    historical_audit = read(args.aes_screen.parent / "review/aes002-ic-audit.json")
    require(historical_audit["artifact"]["sdk_source_closure_sha256"] ==
            audits["selected"]["artifact"]["sdk_source_closure_sha256"], "SDK changed since screening")
    for profile in PROFILES:
        for batch in (1, 100, 1000):
            stream, batched = selected.row(profile + ".secret32", batch), selected.row(profile + ".batch-secret32", batch)
            require(transcript(stream) == transcript(batched), "Batch changed query/secret bytes")

    relative = lambda p: os.path.relpath(p, args.output.parent).replace(os.sep, "/")
    # Links refer to curated permanent evidence, even when CLI inputs are original runs.
    e = args.evidence_root
    links = {"round2_gc": relative(e / "round2/ic/optimized-results"),
             "round2_game": relative(e / "round2/game-simd/results"),
             "combined": relative(e / "round3/combined"), "screen": relative(e / "round3/aes-screen"),
             "final": relative(e / "round3/final")}
    lines = ["# Portable crypto function costs — round 3", "",
        "The selected GC backend uses eight-lane SIMD AES with paired garbling and scratch reuse. "
        "The separate ChaCha profiles use direct output writers and a batch API for independent 32-byte secrets. "
        "Both final AES64 control and selected SIMD images pass all 88 populations; their existing outputs match the frozen earlier contracts.", "",
        "All costs below are measured **IC instructions** from prepared Wasm64 on pinned PocketIC normal13: "
        "two fresh samples per body and separate empty harness. Counter 0 body, whole checked update and page fees are separate columns; "
        "page fees are already part of whole updates. No harness subtraction or N=1 projection is used. "
        "Values are rounded to 0.1; exact totals and sample transcripts remain in JSON.", "",
        "Current selected function costs:", ""]
    current, exact = [], []
    def add(label, case, batch=1000, size=0, width=1):
        row = selected.row(case, batch, size)
        denominator = batch * width
        unit = "real AES block" if width > 1 or case.startswith("aes32-") else ("actual fill" if size else "operation/query")
        current.append([label, f"{batch:,}", unit, *costs(row, denominator)])
        exact.append({"label": label, "benchmark": case, "invocations": batch, "fill_bytes": size,
                      "real_blocks_per_invocation": width if case.startswith("aes32-") else None,
                      "profile_id": row.get("profile_id"), "suite_id": row["suite_id"],
                      **{f: {"numerator": row[f], "denominator": str(denominator)} for f in FIELDS}})
    for case in GC_CASES:
        add("GC " + case, case)
    for case, width in (("aes32-block", 1), ("aes32-pair", 2), ("aes32-four", 4)):
        add("Generic " + case, case, width=width)
    for profile in PROFILES:
        add(profile + ".secret32", profile + ".secret32")
    for profile, case in [("GC BLAKE3", "prg-fill"), *((p, p + ".fill") for p in PROFILES)]:
        for size in (65536, 1048576):
            add(profile + f" fill {size:,} B", case, batch=1, size=size)
    lines += table(["Function/profile", "Actual invocations", "Per", "Raw body", "Whole update", "Page fees"], current)
    lines += ["", "Generic AES32 remains the general-key fixslice32 reference: widths 1/2/4 mean 1000/2000/4000 real blocks. "
        "The single-block wrapper uses one zero dummy lane. The old GC-wide AES32 selection is not retained as a candidate. "
        "Selected `aes-setup` is construction/retention of a zero-sized fixed-public-zero-key owner using an immutable schedule; "
        "it is **not general secret-key expansion**. Cached encrypt/hash/gate rows exclude setup.", "",
        "The batch API performs one actual call that writes N independent secrets; the stream fixture constructs, fills and retires N streams. Every returned secret equals "
        "`stream(first_query + i, purpose).fill(32)` for the same named profile. Costs per secret use each measured population:", ""]
    batch_rows, batch_exact = [], []
    for profile in PROFILES:
        for batch in (1, 100, 1000):
            stream, batched = selected.row(profile + ".secret32", batch), selected.row(profile + ".batch-secret32", batch)
            batch_rows.append([profile, str(batch), number(per(stream, "raw_cost", batch)),
                number(per(batched, "raw_cost", batch)), number(per(stream, "whole_message_cost", batch)),
                number(per(batched, "whole_message_cost", batch)), number(per(batched, "page_fee_cost", batch))])
            batch_exact.append({"profile_id": profile, "actual_secrets": batch,
                "stream": {f: stream[f] for f in FIELDS}, "batch": {f: batched[f] for f in FIELDS},
                "per_secret_denominator": str(batch)})
    lines += table(["Profile", "Actual N", "Stream body/secret", "Batch body/secret", "Stream whole/secret",
                    "Batch whole/secret", "Batch page fees/secret"], batch_rows)
    require(all(Decimal(selected.row(p + '.batch-secret32', 1)['raw_cost']) > Decimal(selected.row(p + '.secret32', 1)['raw_cost'])
                for p in PROFILES), "Reassess single-secret batch conclusion")
    lines += ["", "At N=1 the batch body is more expensive than the ordinary stream for every profile; the N=100 and N=1000 rows show the measured amortization. "
        "These populations are reported individually, without assuming linear scaling.", "",
        "Round 2 → final selected, at N=1000 per operation/query:", ""]
    improvements = []
    for case in ("gf-double", "aes-block", "gate-hash", "and-garble", "and-evaluate",
                 "eq8-garble-gate-only", "eq8-evaluate-gate-only", "prg-secret32"):
        before, after = old.row(case), selected.row(case)
        improvements.append([case, number(per(before, "raw_cost", 1000)) + " → " + number(per(after, "raw_cost", 1000)),
            number(per(before, "whole_message_cost", 1000)) + " → " + number(per(after, "whole_message_cost", 1000)),
            f"{(1-Decimal(after['raw_cost'])/Decimal(before['raw_cost']))*100:.2f}%"])
    lines += table(["GC operation", "Body", "Whole checked update", "Body reduction"], improvements)
    lines += ["", "Checkpoint bodies at N=1000 (per operation/query):", ""]
    stages = []
    for case in ("gate-hash", "and-garble", "and-evaluate", "eq8-garble-gate-only", "eq8-evaluate-gate-only"):
        stages.append([case, *(number(per(d.row(case), "raw_cost", 1000)) for d in (old, combined, screen, control, selected))])
    lines += table(["GC operation", "Round 2", "Combined79", "AES screen79", "Final control88", "Final selected88"], stages)
    lines += ["", "The final control uses AES64 and the selected image enables SIMD AES with matching fixture contracts. "
        "Their comparison includes the compiled feature/kernel and layout differences recorded in their exact source archives. "
        "Earlier combined/AES screen images are complete historical artifacts with different compiled layouts. "
        "Their changes are not an isolated instruction estimate for scratch reuse or any single patch. "
        "The [combined checkpoint](" + links["combined"] + "/README.md) and [AES screening checkpoint](" + links["screen"] + "/README.md) retain their narrower proof scopes.", "",
        "The nine matched SIMD PRG comparisons preserve each profile's bytes and use actual measured populations:", ""]
    prg_changes = []
    for profile in PROFILES:
        for suffix, batch, size, label in (("secret32", 1000, 0, "N1000 secret32"), ("fill", 1, 65536, "64 KiB fill"),
                                          ("fill", 1, 1048576, "1 MiB fill")):
            before, after = game.row(profile + "." + suffix, batch, size), selected.row(profile + "." + suffix, batch, size)
            prg_changes.append([profile + " " + label,
                number(per(before, "raw_cost", batch)) + " → " + number(per(after, "raw_cost", batch)),
                number(per(before, "whole_message_cost", batch)) + " → " + number(per(after, "whole_message_cost", batch))])
    lines += table(["Profile/population", "Round 2 SIMD → final body", "Round 2 SIMD → final whole"], prg_changes)
    rejected = read(args.evidence_root / "round3/rejected-constant-round/manifest.json")
    rejected_costs = read(args.evidence_root / "round3/rejected-constant-round/cost-summary.json")
    require(rejected["status"] == "REJECTED_AFTER_PASS88" and rejected["all_88_transcripts_match_retained_final"],
            "Missing rejected-candidate receipt")
    rejected_eq = next(r for r in rejected_costs["actual_measured_comparisons"] if r["benchmark"] == "eq8-garble-gate-only")
    require(rejected_eq["retained"]["whole_message_cost"] == selected.row("eq8-garble-gate-only")["whole_message_cost"],
            "Rejected candidate compared a different selected image")
    eq_delta = (Decimal(rejected_eq["candidate"]["whole_message_cost"]) - Decimal(rejected_eq["retained"]["whole_message_cost"])) / 1000
    lines += ["", "The later compile-known constant-round AES candidate passed the same 88 populations but was rejected: "
        f"equality garbling whole cost rose by {eq_delta:,.0f} instructions/query and its prepared module grew by "
        f"{rejected_costs['module_size_delta_bytes']:,} bytes, without a clear whole-GC benefit. "
        "The final source was restored to the qualified image above. Its separate [screening evidence](" +
        relative(args.evidence_root / "round3/rejected-constant-round/README.md") + ") remains archived."]
    b3, c8 = selected.row("prg-secret32"), selected.row(PROFILES[0] + ".secret32")
    lines += ["", f"Current short-secret fixtures use {number(per(b3, 'raw_cost', 1000))} body / "
        f"{number(per(b3, 'whole_message_cost', 1000))} whole for BLAKE3 versus {number(per(c8, 'raw_cost', 1000))} body / "
        f"{number(per(c8, 'whole_message_cost', 1000))} whole for stream-based ChaCha8. "
        "Cross-profile fixtures have different output layouts and post-checks. Compare both columns; a faster kernel alone does not establish an end-to-end protocol win. "
        "Session preparation is outside the secret bodies. Stream secret32 includes construction, overwrite and retirement per query; "
        "batch secret32 includes the complete one-call batch operation and helper retirement. Bulk-fill streams are staged.", "",
        "The GC suite remains `" + SUITE + "`: identical BLAKE3 randomness domains, gate identities, 272-byte garbling draw, "
        "128-byte Alice labels, 224-byte tables and 16-byte return label. The three named ChaCha profiles have null GC suite IDs "
        "and separate BLAKE3 key contexts; SIMD/direct writers/batching preserve each profile's bytes, not GC-suite compatibility. "
        "ChaCha8/12 remain explicitly experimental reduced-round choices.", "",
        *table(["Standalone profile", "Session-key derivation context"],
            [[profile, "`" + selected.row(profile + '.secret32')["key_context"] + "`"] for profile in PROFILES]), "",
        "Session keys derive from the benchmark seed and session once; query streams use `LE64(query) || purpose || [0;3]` as their IETF nonce. "
        "Inputs are deterministic public benchmark fixtures staged outside the body. They are not a source of production entropy.", "",
        "Qualification and accounting:", "",
        "- Final control and selected each pass 88 bodies and 88 separate harness populations, with two fresh samples each. "
        "Existing 79-population output transcripts match the archived contracts; all nine new batch populations match their stream counterparts.",
        "- The shared native reference checks 65,536 equality pairs. Each installed final image passes 1024 actual-Wasm equality pairs, 64 BLAKE3 byte cases, "
        "50 game-PRG cases, 32 AES cases and 51 batch cases. Probes cover domains, overwrite/canaries, chunking, positions, "
        "final counter blocks and atomic range rejection. The selected and separate instrumented images additionally execute "
        "32 × 8 = 256 general-key SIMD AES lanes per probe invocation, covering constructor plus `encrypt_eight`; "
        "this does not qualify every generic typed SIMD API. Control AES32 and historical screen probes have their own scopes.",
        "- Separate instrumented Wasm confirms 28 Alice / 14 Bob hashes per equality (28,672 / 14,336 across 1024 pairs). "
        "Its costs are excluded from primary rows. Native oracle checks are correctness evidence, not IC performance.",
        "- Counter 0 includes typed loops, black boxes, output writes and helper retirement. Retained-owner checksums, verification, "
        "reply/wrapper work and cleanup remain in the authoritative whole update. Alice garbling's whole update also evaluates its output after timing; "
        "it is not pure Alice protocol cost. Empty harnesses and complete attempt/page ledgers remain archived separately.",
        "- Wall-time median/p95 and peak live heap remain null. Two traced samples and host actor durations do not qualify runtime wall-clock statistics. "
        "Memory pages are capacities, not peak live allocations. Network bytes, framing and rounds remain null for local function fixtures.",
        "- Wasm64 IC OT integration remains blocked. All 52 base/chosen/cold/warm/preprocessed/full-protocol rows remain BLOCKED with null costs. "
        "No local label selection, portable OT reference meter, or linear projection substitutes for a complete private protocol.", "",
        "Frozen artifacts and reproducibility:", ""]
    identities = []
    for name, data in (("Final control", control), ("Final selected", selected)):
        identities.append([name, "`" + data.artifact["wasmSha256"] + "`", ", ".join(data.artifact["features"])])
    lines += table(["Image", "Prepared Wasm SHA256", "Actual features"], identities)
    lines += ["", "The parent source commit is `" + selected.artifact["commit"] + "`; exact canonical archived inputs, not that commit alone "
        "or live files, identify the compiled candidate. The SDK pin remains `" + selected.host["source"]["sdk_commit"] + "`; "
        "the SDK, root runtime and allocator are unchanged. PocketIC normal13 executable SHA256 is `" + PIC + "`. "
        "Primary images have instrumentation disabled.", "",
        "Permanent evidence: [final control JSON](" + links["final"] + "/control-results/results.json), "
        "[selected JSON](" + links["final"] + "/selected-results/results.json), "
        "[selected CSV](" + links["final"] + "/selected-results/results.csv), "
        "[instrumented correctness](" + links["final"] + "/counter-checks/correctness.json), "
        "[independent selected IC audit](" + links["final"] + "/review/selected-ic-audit.json), "
        "[final manifest/source receipts](" + links["final"] + "/manifest.json), "
        "[round 2 GC baseline](" + links["round2_gc"] + "/results.json) and "
        "[round 2 SIMD baseline](" + links["round2_game"] + "/results.json). "
        "Original immutable final runs remain at `/srv/shared/code/newstack/playground/gc-20261031/round3-final-001`; "
        "historical combined001 and AES002 remain at their original playground paths. Curated gzip copies are storage encodings; "
        "installation receipts retain submitted transport identities.", "",
        "Regenerate after curation:", "", "```sh", "python3 benches/crypto/garbled-circuit/report_round3.py", "```", ""]
    return "\n".join(lines), {"format": "gc-round3-report-v1", "current": exact, "batch": batch_exact,
        "audits": {name: {"wasm_sha256": a["artifact"]["wasm_sha256"], "traces": a["traces"]["trace_count"],
                    "sdk_source_closure_sha256": a["artifact"]["sdk_source_closure_sha256"]} for name, a in audits.items()},
        "inputs": {key: {"directory": str(d.directory), "results_sha256": hashlib.sha256((d.directory / 'results.json').read_bytes()).hexdigest(),
                   "artifact": d.artifact} for key, d in sets.items()}, "instrumented_artifact": counter_artifact}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence-root", type=Path, default=EVIDENCE)
    parser.add_argument("--round2-gc", type=Path)
    parser.add_argument("--round2-game", type=Path)
    parser.add_argument("--combined", type=Path)
    parser.add_argument("--aes-screen", type=Path)
    parser.add_argument("--control", type=Path)
    parser.add_argument("--selected", type=Path)
    parser.add_argument("--counter", type=Path)
    parser.add_argument("--review-root", type=Path, help="Independent final IC audits (defaults to curated final/review)")
    parser.add_argument("--output", type=Path, default=OUTPUT)
    parser.add_argument("--json", type=Path, help="Optional exact numerators, denominators and input identities")
    args = parser.parse_args()
    if args.review_root is None:
        args.review_root = args.evidence_root / "round3/final/review"
    for key, suffix in {"round2_gc": "round2/ic/optimized-results", "round2_game": "round2/game-simd/results",
        "combined": "round3/combined/results", "aes_screen": "round3/aes-screen/results",
        "control": "round3/final/control-results", "selected": "round3/final/selected-results",
        "counter": "round3/final/counter-checks"}.items():
        if getattr(args, key) is None:
            setattr(args, key, args.evidence_root / suffix)
    report, exact = generate(args)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(report)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps(exact, indent=2) + "\n")
    print(args.output)


if __name__ == "__main__":
    main()
