#!/usr/bin/env python3
"""Assemble the dated report from the accepted tables, preserving raw evidence."""
import argparse
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ACCEPTED = HERE / "accepted-affinity"
PREFIX = "research/artifacts/2026-10-16-store-sessions-pools"
FINAL = PREFIX + "/accepted-affinity"


def section(text, title):
    start = text.index("## " + title)
    end = text.find("\n## ", start + 4)
    return text[start:] if end == -1 else text[start:end]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    assert not args.out.exists(), args.out
    tables = (ACCEPTED / "tables.md").read_text()
    gates = (ACCEPTED / "gate-and-rank-tables.md").read_text()
    comparison = json.loads((ACCEPTED / "comparison.json").read_text())
    collections = comparison["collections"]["rows"]
    improved = sum(row["body_after"] < row["body_before"] for row in collections)
    regressed = sum(row["body_after"] > row["body_before"] for row in collections)
    material = sum(row["body_change_percent"] > .5 for row in collections)
    assert (improved, regressed, material) == (89, 193, 46)

    parts = [f"""# Store windows, private pools and mixed records — 16 October 2026

This pass cuts the instruction count of a full 100,000-entry Map predicate scan by **58–59%**, seeking and consuming 128 entries by **16–17%**, and **2,048 scalar writes sharing one scope beside an 8 KiB payload by 94–95%**. Deque/Queue construction uses **6.1% fewer instructions** and its 100,000-entry physical allocation falls **42.27%**. Exact-key Map hits and single inserts remain almost unchanged.

The results also expose substantial unfinished work. Queue still uses **9.49× mo:fast's construction instructions** and **95–201× for the measured single push/pop**. Reusing an emptied queue costs **80.57% more retained / 44.39% more stable** than the frozen baseline, despite allocating less physical space. Individual indexed reads can regress sharply even when their distribution mean improves. These cases remain in the tables.

The ordinary root-bound module API is unchanged. The implementation adds immutable-scope admission reuse, bounded read windows, reusable private sequence slabs, and compiled fixed-field prefixes for mixed records. Map's B+ tree algorithm is unchanged. Sequence index slots share a chunk allocation class only for compiled chunk sizes of 256–512 bytes; other profiles retain compact index slots. This bounded policy follows a rejected broad-affinity experiment that harmed wider values. Store format 8/object ABI 2 is a prototype format change: baseline and final are installed separately, without a compatibility reader or migration.

## Measurement scope

The baseline is a fresh build of source captured before implementation, not a historical substitute. Ordinary cases have three trials and verified outputs; mutations restore their prepared snapshots. The final accepted collection and matched mo:fast cohorts were executed afresh. Map and mixed-record measurements reuse previously executed results only after newly built final Wasms proved byte-identical; their original provenance remains unchanged in the [reuse proof]({FINAL}/reuse-proof.json).

| Cohort | Baseline observations | Accepted observations | Scope |
| --- | ---: | ---: | --- |
| Populated Map | 552 | 552 | 100,000 existing records: sampled hits/misses/inserts, seeking and predicate find |
| Other collections | 846 | 846 | Eight structures, retained/stable, sizes 100/10,000/100,000 |
| Matched mo:fast | 432 | 432 | Rooted Map/Queue, same-server controls |
| Mixed records | 36 | 36 | 100/2,048 operations; six additional lifecycle checks per side |
| Expanded mutation gates | 60 | 60 | Ten shared logical cases, both placements |

These are **3,852 baseline/accepted observations**, including comparators. The expanded gate artifact also preserves 60 intermediate pre-affinity observations, making 3,912 if that phase is included. Build observations sum several update messages, so neither total is an IC-message count. A separate fresh 192-observation read-position diagnostic has one trial per position across three phases; 128 compare baseline with accepted production. Native diagnostics are a separate measurement domain.

Instruction figures use source-level `performance_counter(0)` intervals. Body includes scoped root access and finalization; request/reply encoding, verification and runtime work outside the counters are excluded. Inner-loop counters have separate boundaries. Neither interval measures complete charged message cost, elapsed time or cold host pages. Build rows sum message counters; point calls restore the same populated snapshot without per-index warmup.

The [complete tables]({FINAL}/tables.md), [622-case CSV]({FINAL}/all-cases.csv) and [comparison JSON]({FINAL}/comparison.json) retain body/inner medians, ranges, memory and every measured regression. Negative percentages mean fewer instructions. Source archives, installed Wasms, runners and server hashes are in the [evidence index]({PREFIX}/EVIDENCE.md).
""", section(tables, "Map: 100,000 existing entries"), """
The full missing-predicate scan still uses **2.66–2.69× mo:fast's instructions**. Seeking and consuming 128 entries at the three-quarter position uses about **one fifth** of mo:fast's matched interval. Median exact hits change by +0.05%; new-key inserts change by +0.15–0.25%. The upstream point controls remain lower than RSX in these medians. Their archived benchmark interface supplies point controls only; that is not a claim about the upstream library's range capabilities.
""", section(tables, "Mixed records with an 8 KiB dynamic neighbor"), """
The 2,048-write batch uses 17.79× fewer retained and 21.01× fewer stable instructions. Scalar reads improve 1.72× and 6.83×; duplicate child-handle assignment improves 1.29× and 1.36×. These operations share one scope: **the fixture does not measure a single ordinary setter call**. All 8,192 payload bytes and neighboring fields are verified. Initial allocated space remains 36,352 bytes, with 16 physical allocations and five live resources. Variable-field replacement still repacks the full object.
""", section(tables, "All collection builds"), section(tables, "Committed memory after construction"), """
At 100,000 values the three sequence structures use **965,888 versus 1,673,216 physical allocated bytes (−42.27%)**. At 100 values they use **23,808 versus 22,016 bytes (+8.14%)**: the first slab still costs space. At 10,000 values they use 118,016 versus 185,856 bytes. The sequence's logical u64 payload is 800,000 bytes at the largest size; this is distinct from allocator and runtime reservations.
""", section(tables, "Fresh matched mo:fast Map and Queue"), """
Queue construction improves 6.15% retained and 6.11% stable. Its 32-value push batch improves 20.27% and 19.90%, while single push/pop remains nearly flat. The substantial mo:fast gap therefore remains, especially when one operation pays an entire Store scope. These ratios compare actual public APIs and their different ownership guarantees, not isolated collection algorithms. Historical Set/Ring comparisons are not substituted for fresh matched measurements in this report.
""", section(gates, "Same logical mutation gates on both Stores"), """
Expanded discovery now measures fresh sequence-slab allocation: accepted push 400→401 grows physical allocation by 4,096 bytes. The same logical union also includes the earlier pool's growth point at 432→433. Comparing each implementation's different growth position would not be a matched-workload speedup. The original eight-case/128-probe gate artifact remains historical evidence; this expanded ten-case cohort supersedes its coverage limitation.

The drained-reuse push regresses **198,228→357,941 retained (+80.57%)** and **359,643→519,278 stable (+44.39%)**, although net physical allocation changes from +512 bytes to zero. Specific single pops regress about **42.12%**. Allocator reuse and lower committed allocation therefore do not establish lower instruction cost. No measured gate increases committed Wasm or stable capacity, so an IC `memory.grow` worst case remains unmeasured.
""", section(gates, "Single indexed reads across 16 positions"), f"""
Across the sampled positions, accepted mean instructions change by **−12.38% retained / +0.21% stable at 10,000 values**, and **−1.97% / −9.48% at 100,000**. Individual positions still regress: stable index 9,000 at size 10,000 rises 100,210→180,497 (+80.12%); retained index 99,000 at size 100,000 rises 339,788→420,071 (+23.63%). Affinity also redistributes cost relative to the intermediate implementation: retained 100k index 10,000 is +44.43% and stable 100k index 99,968 is +79.39%. Distribution means must not hide those individual costs.

Separate ordered native backing traces support address-region locality as an explanation, rather than measuring physical page faults. See the [pool-region diagnostic](research/2026-10-16-pool-region-diagnostic.md). This single-trial diagnostic qualifies locations, not variance or every possible access order.

## Regressions, profile limits and next work

Of the 282 standard collection body cases, **{improved} improve and {regressed} regress; {material} regress by more than 0.5%**. The largest standard-matrix regressions are RTree's 100,000-entry 32-read batch (**+3.32% retained / +3.25% stable**) and retained Cell replacement at 100 bytes (**+2.80%**). Ring's 100,000-value overwrite is now nearly flat (+0.10%/+0.04%), removing the intermediate candidate's 24.83%/22.36% regression. Small Ring construction still costs +1.79% retained. All 100,000-size operations and all >0.5% regression rows are in the complete tables; the mutation/rank diagnostics above deliberately expose larger cases outside that standard matrix.

The bounded allocation policy is not universally more local. Native six-profile checks cover 7/8/15/16-byte objects and fixed/variable-inline 64-byte values. Excluded 7/16/wide profiles preserve compact-policy allocation and ordered requests exactly. Eligible 8-byte objects save 4,352 bytes at 32,000 values; 15-byte objects cost 7,936 extra bytes (+1.28%). Their index-only 4 KiB region spread grows 3→30, while combined index/data 64 KiB unions stay unchanged. Those native tradeoffs remain explicit; u64 IC results do not establish performance for every value shape or wider/external payload.

Next work should reduce single-operation scope/publication and allocator metadata costs, including empty-queue reuse, while preserving the measured space reduction. Map full traversal remains a separate gap against mo:fast. Smaller/adaptive first slabs and actual memory-capacity growth need matched qualification before adopting another policy. The new mechanisms should remain shared Store/sequence machinery, with app composition unchanged.

## Native diagnostics and qualification

These native counts measure logical backing requests and host allocation requests, **not IC instructions, physical faults, peak live memory or bytes actually copied**. Both placements use `VecMemory`; the native System allocator is not the Wasm allocator. Store remains open between samples. The same ordinary root-bound fixture produced 40 verified matched rows.

| Native workload | Metric | Before | Accepted |
| --- | --- | ---: | ---: |
| Map consume 100,000 entries | Read requests | 122,418 | 26,898 |
| Map consume 100,000 entries | Allocation requests | 5,264 | 786 |
| Map consume 100,000 entries | Requested allocation bytes | 11,191,800 | 1,592,760 |
| Queue page across 128 values | Read requests | 142 | 19 |
| Queue push within an existing chunk | Reads / writes | 11 / 3 | 11 / 3 |
| Queue pop within an existing chunk | Reads / writes | 12 / 2 | 12 / 2 |
| First Queue chunk rollover | Read / write requests | 43 / 52 | 27 / 20 |
| First Queue chunk rollover | Written bytes | 1,464 | 776 |
| First Queue chunk rollover | Net physical allocated bytes | +1,024 | 0 |
| Log prune remaining 128 values | Written bytes | 2,531 | 440 |

The [accepted native evidence]({PREFIX}/diagnostics/accepted-affinity/README.md) pins sources and explains sequencing. Zero physical net change can still allocate/reuse logical slots. Native access reductions do not erase the measured IC regressions.

All required qualification passed: **832 native test executions** across overlapping workspace/feature configurations (550 workspace, 278 no-derive, four Shop V1); 75 invalid static programs rejected and four valid controls accepted; three invalid Wasm programs rejected and one valid scoped program accepted. Three doctests remain intentionally ignored. Thirteen freshly built application/probe Wasms passed actual PocketIC installation, explicit root conversion, unchanged-contract upgrades, async/callback recovery, allocator reuse, large graphs/backlogs and sparse addresses above 4 GiB. The tested conversion completed with IC deterministic time slicing over three rounds, preserving queued-call isolation.

The new rollback probe covers mixed fixed/dynamic fields, duplicate child attachments and pooled sequences in both placements. Its byte comparison covers the entire exposed retained Store extent and full stable image, **not the complete Wasm runtime/capacity**. See [accepted qualification]({FINAL}/qualification.md), [independent review]({PREFIX}/review.md) and [source review](research/2026-10-16-store-next-optimization-review.md).

The accepted source archive pins 359 source/config/compiler inputs, including embedded README files; per-cohort source guards and installed-Wasm identities passed. Frozen baseline, intermediate candidates and rejected experiments remain separate immutable evidence. Mixed-record and mutation-gate applications are cohort-specific optimization qualification fixtures, not additional canonical benchmark products. Reproduction is documented in their [mixed-record]({PREFIX}/mixed-record/README.md) and [accepted mutation-gate]({FINAL}/mutation-gates/README.md) READMEs and the evidence index.
"""]
    args.out.write_text("\n\n".join(part.strip() for part in parts) + "\n")
    print(args.out)


if __name__ == "__main__":
    main()
