#!/usr/bin/env python3
"""Generate the fixed round-2 report from complete, already measured results.

This command never builds, starts a server, substitutes a smaller population,
or rereads live algorithm sources as evidence for an archived artifact.
"""
import argparse
from decimal import Decimal
import hashlib
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EVIDENCE = ROOT / "research/crypto/experiments/2026-10-31-garbled-circuit"
OUTPUT = ROOT / "research/crypto/benchmarks/2026-10-31-garbled-circuit-round2.md"
GC_SUITE = "c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf"
PIC = "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6"
PROFILES = ("game-prg-chacha8-v1", "game-prg-chacha12-v1", "control-prg-chacha20-v1")
SIZES = (16, 128, 1024, 65536, 1048576)
FIELDS = ("raw_cost", "whole_message_cost", "page_fee_cost")
GC_CASES = (
    "xor", "gf-double", "aes-setup", "aes-block", "gate-hash", "and-garble", "and-evaluate",
    "prg-init", "prg-session-init", "prg-session-stream", "prg-secret32",
    "eq8-garble-gate-only", "eq8-evaluate-gate-only",
)
HISTORICAL = {
    "prior": "/srv/shared/code/newstack/playground/gc-20261031/final-round-001/optimized-results",
    "gc": "/srv/shared/code/newstack/playground/gc-20261031/round2-001/optimized-results",
    "aes32": "/srv/shared/code/newstack/playground/gc-20261031/round2-001/aes32-results",
    "simd": "/srv/shared/code/newstack/playground/gc-20261031/game-simd-001/results",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


class Dataset:
    def __init__(self, directory, count, expected_features):
        self.directory = directory.resolve()
        self.artifact = read(self.directory / "artifact.json")
        self.correctness = read(self.directory / "correctness.json")
        self.host = read(self.directory / "host-receipt.json")
        self.session = read(self.directory / "session/receipt.json")
        data = read(self.directory / "results.json")
        require(data["status"] == "PASS", f"Incomplete result: {directory}")
        require(self.session["binarySha256"] == PIC, f"Different PocketIC: {directory}")
        require(set(self.artifact["features"]) == set(expected_features), f"Different features: {directory}")
        self.rows = {}
        blocked = []
        controls = 0
        for row in data["rows"]:
            if row["status"] == "BLOCKED":
                blocked.append(row)
                require(all(row[field] is None for field in ("raw_cost", "harness_cost", "adjusted_cost", "cost_per_query")),
                        f"Invented blocked cost: {directory}")
                continue
            require(row["status"] == "MEASURED" and row["sample_count"] == 2, f"Unmeasured row: {directory}")
            require(row["wall_time_median_ns"] is None and row["wall_time_p95_ns"] is None
                    and row["peak_heap_bytes"] is None, f"Unexpected unqualified metric: {directory}")
            require(len(row["samples"]) == 2 and all(sample["ok"] and sample["reply"]["ok"]
                    for sample in row["samples"]), f"Failed sample: {directory}")
            if row["benchmark"].endswith(".empty-harness"):
                controls += 1
                continue
            key = row["benchmark"], row["batch"], row["prg_bytes"]
            require(key not in self.rows, f"Duplicate population: {key}")
            self.rows[key] = row
        require(len(self.rows) == count and controls == count and len(blocked) == 52,
                f"Unexpected population counts: {directory}")
        for field, value in (("native_exhaustive_pairs", 65536), ("wasm_bounded_pairs", 1024), ("xof_bytewise_cases", 64)):
            require(self.correctness[field] == value, f"Missing qualification: {directory}/{field}")

    def row(self, case, batch=1000, size=0):
        row = self.rows[(case, batch, size)]
        if case.startswith(PROFILES):
            profile = case.rsplit(".", 1)[0]
            require(row["profile_id"] == profile and row["suite_id"] is None
                    and row["gc_suite_compatible"] is False, f"Wrong PRG contract: {case}")
        elif not case.startswith("aes32-"):
            require(row["suite_id"] == GC_SUITE, f"Wrong GC contract: {case}")
        return row


def per(row, field, denominator=1):
    return Decimal(row[field]) / denominator


def number(value):
    return f"{value:,.1f}"


def costs(row, denominator):
    return [number(per(row, field, denominator)) for field in FIELDS]


def reduction(before, after, field):
    return (1 - Decimal(after[field]) / Decimal(before[field])) * 100


def table(headers, rows):
    return ["| " + " | ".join(headers) + " |", "| " + " | ".join("---" for _ in headers) + " |",
            *("| " + " | ".join(map(str, row)) + " |" for row in rows)]


def generate(args):
    datasets = {
        "prior": Dataset(args.prior, 46, ("batched-aes", "prg-simd", "prg-xof4")),
        "gc": Dataset(args.gc, 79, ("batched-aes", "prg-simd", "prg-xof4")),
        "aes32": Dataset(args.aes32, 79, ("aes32", "prg-simd", "prg-xof4")),
        "simd": Dataset(args.game_simd, 24, ("batched-aes", "game-prg-simd", "prg-simd", "prg-xof4")),
    }
    prior, gc, aes32, simd = (datasets[key] for key in ("prior", "gc", "aes32", "simd"))
    require(len({data.host["source"]["sdk_commit"] for data in datasets.values()}) == 1, "SDK controls differ")
    for before, after in ((prior, gc), (simd, gc)):
        for key, row in before.rows.items():
            matched = after.rows[key]
            require(row["suite_id"] == matched["suite_id"], f"Suite changed: {key}")
            require([sample["reply"]["checksums"] for sample in row["samples"]] ==
                    [sample["reply"]["checksums"] for sample in matched["samples"]], f"Matched output changed: {key}")
    for data in (gc, aes32, simd):
        require(data.correctness["game_prg_bytewise_cases"] == 44 and data.correctness["aes32_bytewise_cases"] == 32,
                "Missing new-primitive bytewise qualification")
    relative = lambda path: os.path.relpath(path, args.output.parent).replace(os.sep, "/")
    evidence = args.evidence_root.resolve()
    links = {"prior": relative(evidence / "ic-optimized/optimized-results"),
             "gc": relative(evidence / "round2/ic/optimized-results"),
             "aes32": relative(evidence / "round2/ic/aes32-results"),
             "simd": relative(evidence / "round2/game-simd/results")}
    lines = ["# Portable crypto function costs — round 2", "",
        "The GC default remains batched AES64 with the two-word GF doubling improvement. AES32 helps evaluation but substantially worsens garbling. "
        "The separate SIMD ChaCha8/12 profiles improve bulk PRG costs; they have different randomness contracts from the frozen BLAKE3 GC suite.", "",
        "All figures are actual prepared Wasm64 updates on the same pinned PocketIC normal13 binary, with two freshly staged samples per population. "
        "The table reports raw Counter 0 body, complete checked update, and page fees in **IC instructions**. Page fees are already included in whole updates. "
        "No harness subtraction, extrapolation from N=1, or native timing is used. Values are rounded to 0.1; exact totals, controls and every sample remain in JSON.", "",
        "Current function costs:", ""]
    current = []
    exact = []
    def add(label, unit, source, case, batch=1000, size=0, width=1):
        row = source.row(case, batch, size)
        denominator = batch * width
        current.append([label, f"{batch:,}", unit, *costs(row, denominator)])
        exact.append({"label": label, "benchmark": case, "actual_invocations": batch, "fill_bytes": size,
            "actual_blocks_per_invocation": width if case.startswith("aes32-") else None,
            "profile_id": row.get("profile_id"), "suite_id": row["suite_id"],
            **{field: {"numerator": row[field], "denominator": str(denominator)} for field in FIELDS}})
    for case in GC_CASES:
        add("GC " + case, "per operation/query", gc, case)
    for case, width in (("aes32-block", 1), ("aes32-pair", 2), ("aes32-four", 4)):
        add("Generic " + case, "per real AES block", gc, case, width=width)
    for profile in PROFILES:
        add(profile + ".secret32 (SIMD)", "per 32-byte derivation", simd, profile + ".secret32")
    for source, profile, case in [(gc, "GC BLAKE3", "prg-fill"),
                                  *((simd, profile, profile + ".fill") for profile in PROFILES)]:
        for size in SIZES:
            add(profile + f" fill {size:,} B", "per actual fill", source, case, batch=1, size=size)
    lines += table(["Function/profile", "Actual invocations", "Cost unit", "Raw body", "Whole update", "Page fees"], current)
    lines += ["", "GC and generic AES32 rows above use the new GC64 image; the generic AES32 calls still execute the separate u32 backend. "
        "One/two/four-block AES calls process 1000/2000/4000 real blocks, so their per-block denominators are explicit. "
        "A one-block AES32 call includes one zero dummy lane; a pair has two real blocks and four blocks use two pairs. "
        "The full [79-population GC64 JSON](" + links["gc"] + "/results.json) and [79-population AES32 JSON](" + links["aes32"] + "/results.json) retain every requested batch and size.", "",
        "Cached AES/hash/AND rows exclude schedule construction; `aes-setup` measures construction and retention separately. "
        "Equality garbling includes fresh per-query BLAKE3 PRG construction. Prepared-prefix stream construction is distinct from the actual `prg-secret32` work. "
        "The [fixture contract](" + relative(ROOT / "benches/crypto/garbled-circuit/README.md") + ") records staging and verification boundaries.", "",
        "The frozen GC suite is `" + GC_SUITE + "`. The three standalone profiles are `game-prg-chacha8-v1`, `game-prg-chacha12-v1` and "
        "`control-prg-chacha20-v1`; their GC suite IDs are null. Each derives one session key under its own BLAKE3 context and uses "
        "`LE64(query) || purpose || [0;3]` as the IETF nonce. The generic AES profile is `rustcrypto-aes128-fixslice32-v1`. "
        "SIMD preserves each named profile's exact bytes; it does not make ChaCha comply with the BLAKE3 GC contract. ChaCha8/12 remain explicitly experimental reduced-round choices.", "",
        "Before/after GC comparison at N=1000, per actual operation/query:", ""]
    before_after = []
    for case in ("gf-double", "and-garble", "and-evaluate", "eq8-garble-gate-only", "eq8-evaluate-gate-only"):
        old, new = prior.row(case), gc.row(case)
        before_after.append([case, number(per(old, "raw_cost", 1000)) + " → " + number(per(new, "raw_cost", 1000)),
            f"{reduction(old, new, 'raw_cost'):.2f}%", number(per(old, "whole_message_cost", 1000)) + " → " + number(per(new, "whole_message_cost", 1000)),
            f"{reduction(old, new, 'whole_message_cost'):.2f}%"])
    lines += table(["GC operation", "Prior → new body", "Body reduction", "Prior → new whole", "Whole reduction"], before_after)
    lines += ["", "GF doubling saves exactly 210 body instructions per operation in this N=1000 measurement; its whole-call total falls by 210,000 with unchanged page fees. "
        "The other rows compare complete qualified artifacts; they do not isolate every compiler/layout effect.", "",
        "AES32 is not the garbler default. Against matched GC64 at N=1000:", ""]
    alternative = []
    for case in ("and-garble", "and-evaluate", "eq8-garble-gate-only", "eq8-evaluate-gate-only"):
        old, new = gc.row(case), aes32.row(case)
        alternative.append([case, number(per(old, "raw_cost", 1000)) + " → " + number(per(new, "raw_cost", 1000)),
            f"{-reduction(old, new, 'raw_cost'):+.2f}%", number(per(old, "whole_message_cost", 1000)) + " → " + number(per(new, "whole_message_cost", 1000)),
            f"{-reduction(old, new, 'whole_message_cost'):+.2f}%"])
    lines += table(["GC operation", "AES64 → AES32 body", "Body change", "AES64 → AES32 whole", "Whole change"], alternative)
    lines += ["", "Positive changes are additional cost. AES32's evaluator savings do not offset its substantial garbler regression for the selected shared GC backend.", "",
        "The nine matched scalar-to-SIMD PRG improvements use identical profile IDs, keys, nonces, output bytes and actual sizes:", ""]
    improvements = []
    for profile in PROFILES:
        for suffix, batch, size, label in (("secret32", 1000, 0, "N1000 secret32, per query"),
                                          ("fill", 1, 65536, "64 KiB actual fill"),
                                          ("fill", 1, 1048576, "1 MiB actual fill")):
            old, new = gc.row(profile + "." + suffix, batch, size), simd.row(profile + "." + suffix, batch, size)
            require(old["profile_id"] == new["profile_id"] and old["key_context"] == new["key_context"], "PRG contracts differ")
            require([sample["reply"]["checksums"] for sample in old["samples"]] ==
                    [sample["reply"]["checksums"] for sample in new["samples"]], "PRG bytes/checksums differ")
            improvements.append([profile + " " + label, number(per(old, "raw_cost", batch)) + " → " + number(per(new, "raw_cost", batch)),
                f"{reduction(old, new, 'raw_cost'):.2f}%", number(per(old, "whole_message_cost", batch)) + " → " + number(per(new, "whole_message_cost", batch)),
                f"{reduction(old, new, 'whole_message_cost'):.2f}%"])
    lines += table(["Profile/population", "Scalar → SIMD body", "Body reduction", "Scalar → SIMD whole", "Whole reduction"], improvements)
    b3, c8 = gc.row("prg-secret32"), simd.row(PROFILES[0] + ".secret32")
    lines += ["", f"The short-secret cross-profile result needs both columns: BLAKE3 uses {number(per(b3, 'raw_cost', 1000))} body / "
        f"{number(per(b3, 'whole_message_cost', 1000))} whole instructions per query, while SIMD ChaCha8 uses "
        f"{number(per(c8, 'raw_cost', 1000))} body / {number(per(c8, 'whole_message_cost', 1000))} whole. "
        "The fixture post-checks and output layouts differ. A lower SIMD ChaCha8 body is therefore **not an end-to-end win** for the checked secret32 update; "
        "the measured whole update is higher. Session preparation is outside these bodies, and secret32 includes stream construction, overwrite and per-query retirement. Bulk fills stage the stream.", "",
        "Qualification and accounting:", "",
        "- The new primary images pass 79 complete populations each; the SIMD image passes its 24 selected PRG populations. Every body and separate empty harness has two fresh samples. "
        "The previous qualified optimized image has 46 populations.",
        "- All new images pass 65,536 native equality pairs, 1024 actual-Wasm equality pairs, 64 BLAKE3 byte cases, 44 game-PRG cases and 32 AES cases. "
        "Native game/AES outputs additionally match maintained RustCrypto oracles; the byte probes cover profile domains, nonzero-buffer overwrite, chunks, canaries, positions and atomic counter-limit rejection.",
        "- Bodies include typed loops, black-box barriers, output writes, helper retirement and faults between Counter 0 probes. Retained-output verification, checksums, wrappers/replies and cleanup remain in whole updates. "
        "A garbling fixture's whole update also evaluates its output after timing, so it is not pure Alice protocol cost.",
        "- OT and full private-protocol IC rows remain 52 explicit BLOCKED rows with null costs, not measured zeroes. No network payload/framing/round counts were measured. "
        "Required wall-clock median/p95 and peak-live-heap fields remain null. The standalone OT fuel evidence uses a different meter.", "",
        "Evidence and exact identities:", ""]
    labels = {"prior": "Prior optimized", "gc": "New GC64", "aes32": "New AES32 candidate", "simd": "Game PRG SIMD"}
    for key, data in datasets.items():
        lines += [f"- [{labels[key]} results]({links[key]}/results.json), [correctness]({links[key]}/correctness.json), "
            f"[artifact receipt]({links[key]}/artifact.json): features `{','.join(data.artifact['features'])}`; "
            f"Wasm SHA256 `{data.artifact['wasmSha256']}`; canonical manifest SHA256 `{data.artifact['manifestSha256']}`."]
    sdk = gc.host["source"]["sdk_commit"]
    lines += ["", f"Prior source-receipt parent commit: `{prior.artifact['commit']}`. New artifacts' parent commit: `{gc.artifact['commit']}`. "
        f"SDK: `{sdk}`. Exact dirty inputs and debug/source identities are pinned by each canonical manifest; parent commits alone are not the full artifact identity. "
        f"PocketIC executable SHA256: `{PIC}`. All images use prepared wasm64 typed-root release builds with primary instrumentation disabled.", "",
        "Curated [round-2 IC evidence](" + relative(evidence / "round2/ic/manifest.json") + ") preserves the full 79-population JSON/CSV and counter image. "
        "The [SIMD evidence](" + links["simd"] + "/results.json) is under `round2/game-simd`; complete original artifact/source/trace paths remain historical receipts:", ""]
    lines += [f"- {labels[key]}: `{path}`." for key, path in HISTORICAL.items()]
    script = relative(Path(__file__).resolve())
    lines += ["", "Regenerate from the curated JSON without Cargo or a server:", "", "```sh",
        f"python3 benches/crypto/garbled-circuit/report_round2.py --output {args.output.relative_to(ROOT) if args.output.is_relative_to(ROOT) else args.output}",
        "```", "", f"The [report generator]({script}) accepts explicit `--prior`, `--gc`, `--aes32`, `--game-simd`, `--evidence-root` and optional `--json` paths. "
        "It rejects incomplete populations, mismatched runtime/features, wrong profiles and changed matched PRG checksums.", ""]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text("\n".join(lines))
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps({"current_costs": exact, "inputs": {key: {"artifact": data.artifact,
            "results_sha256": hashlib.sha256((data.directory / 'results.json').read_bytes()).hexdigest()}
            for key, data in datasets.items()}}, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence-root", type=Path, default=EVIDENCE)
    parser.add_argument("--prior", type=Path)
    parser.add_argument("--gc", type=Path)
    parser.add_argument("--aes32", type=Path)
    parser.add_argument("--game-simd", type=Path)
    parser.add_argument("--output", type=Path, default=OUTPUT)
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    for name, suffix in (("prior", "ic-optimized/optimized-results"), ("gc", "round2/ic/optimized-results"),
                         ("aes32", "round2/ic/aes32-results"), ("game_simd", "round2/game-simd/results")):
        if getattr(args, name) is None:
            setattr(args, name, args.evidence_root / suffix)
    args.output = args.output.resolve()
    if args.json:
        args.json = args.json.resolve()
    try:
        generate(args)
    except (KeyError, ValueError, OSError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
