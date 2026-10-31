#!/usr/bin/env python3
"""Render measured function costs; never extrapolate blocked OT rows."""
import argparse
import json
from decimal import Decimal
from pathlib import Path


def cost(value, divisor=1):
    if value is None:
        return "—"
    return f"{Decimal(str(value)) / Decimal(divisor):,.1f}"


def render(result, control=None):
    measured = [r for r in result["rows"] if r["status"] == "MEASURED"
                and not r["benchmark"].endswith(".empty-harness")]
    assert len(measured) > 0
    first = measured[0]
    lines = ["# Portable garbled-circuit function costs", "",
             "Generated from actual IC Wasm64 measurements. Instructions include page fees;",
             "body, diagnostic harness subtraction and complete checked update are distinct.", "",
             f"- Suite: `{first['suite_id']}`.",
             f"- Source receipt commit: `{first['source_commit']}`; exact dirty inputs are archived by the canonical builder.",
             f"- Artifact SHA-256: `{first['artifact_hash']}`.",
             f"- Runtime: {first['runtime']}.",
             f"- Variant: `{first.get('variant', 'portable-scalar')}`.", ""]
    if control is not None:
        controls = {(r['benchmark'], r.get('batch'), r.get('prg_bytes')): r
                    for r in control['rows'] if r['status'] == 'MEASURED'}
        lines += ["Matched scalar and optimized runs use the same inputs and complete work.",
                  "Both preserve raw counters and post-timer checks.", "",
                  "| Operation | Batch | Scalar body / operation | Optimized body / operation | Reduction |",
                  "| --- | ---: | ---: | ---: | ---: |"]
        interesting = {'and-garble', 'and-evaluate', 'eq8-garble-gate-only',
                       'eq8-evaluate-gate-only', 'prg-secret32'}
        for row in measured:
            if not ((row['benchmark'] in interesting and row['batch'] == 1000)
                    or (row['benchmark'] == 'prg-fill' and row['prg_bytes'] in (65536, 1048576))):
                continue
            before = controls[(row['benchmark'], row['batch'], row['prg_bytes'])]
            old, new = Decimal(before['raw_cost']), Decimal(row['raw_cost'])
            label = row['benchmark'] + (f" {row['prg_bytes']:,} B" if row['prg_bytes'] else '')
            lines.append(f"| {label} | {row['batch']:,} | {cost(old, row['batch'])} | "
                         f"{cost(new, row['batch'])} | {(1-new/old)*100:.1f}% |")
        lines += [""]
    lines += [
             "| Function | Actual operations | Fill bytes | Raw body / operation | Harness-adjusted body / operation | Whole checked update / operation | Whole page fees / operation |",
             "| --- | ---: | ---: | ---: | ---: | ---: | ---: |"]
    for row in measured:
        n = row["batch"]
        lines.append(f"| {row['benchmark']} | {n:,} | {row['prg_bytes']:,} | "
                     f"{cost(row['raw_cost'], n)} | {cost(row['adjusted_cost'], n)} | "
                     f"{cost(row['whole_message_cost'], n)} | {cost(row['page_fee_cost'], n)} |")
    lines += ["", "All raw samples and controls remain in JSON/CSV. A whole garbling update also",
              "evaluates/checks its outputs after the body counter; its total is not a pure",
              "Alice execution cost. Equality rows are local gate-only fixtures, with fresh",
              "garbling and selected labels supplied by the test harness. They do not include",
              "OT, authenticated messaging, network rounds or an application protocol.", "",
              "PRG fill uses a previously constructed reader. Cached AES/hash/AND rows exclude",
              "AES schedule initialization; `aes-setup` measures that constructor separately.",
              "Outputs and operands are staged outside microbench bodies. Equality garbling",
              "includes fresh per-query BLAKE3 PRG construction. Measured body costs include",
              "the typed loop, black-box barriers, output writes and page admissions.", "",
              "The signed harness subtraction is diagnostic; it is not an authoritative",
              "instruction-limit figure. Page fees are already included in whole updates.",
              "Even-sample integer medians round down half-instructions; all raw samples remain authoritative.", "",
              "Required wall-clock statistics and peak-live-heap values are null because they",
              "were not measured. Page capacity and traced host durations are separate fields.", "",
              "Full private-protocol IC rows remain explicitly BLOCKED. Portable OT reference",
              "qualification uses Wasmtime fuel, a different meter, and is reported separately.", ""]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--control", type=Path)
    args = parser.parse_args()
    result = json.loads(args.results.read_text())
    if result["status"] != "PASS":
        raise SystemExit("Refusing to publish a partial run as completed results")
    control = json.loads(args.control.read_text()) if args.control else None
    if control is not None and control['status'] != 'PASS':
        raise SystemExit('Control is incomplete')
    args.output.write_text(render(result, control))


if __name__ == "__main__":
    main()
