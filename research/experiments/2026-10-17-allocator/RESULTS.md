# Allocator handoff: small shared cleanup

The candidate removes the intended backend operations while preserving recorded
memory state. Its instruction improvement is small. It is shortlisted for a
combined candidate; this screen is not final acceptance or full qualification.

## Native mechanism check

The unchanged diagnostic passed on baseline and candidate. Counts include the
complete write scope, excluding setup and verification. Totals sum both backing
memories and are identical for retained and stable placement:

| Allocation phase | Read calls | Bytes read | Write calls | Bytes written |
| --- | ---: | ---: | ---: | ---: |
| First refill, 64-byte payload | 46 → 36 | 644 → 563 | 28 → 25 | 464 → 384 |
| Existing fragment, 300-byte payload | 19 → 18 | 427 → 419 | 13 → 13 | 454 → 454 |
| Larger refill, 4,096-byte payload | 37 → 29 | 572 → 507 | 21 → 18 | 4,346 → 4,266 |

For stable allocations, the saved calls target stable backing; retained metadata
access remains unchanged. No measured phase grows memory or invokes byte lending.
The differences exactly match the removed repeated search and temporary free-list
insertion/removal. These native counts are not IC instructions or page faults.

The tests also pass coalesced reuse, zero initialization, stale identities, group
ownership, bounded trimming and refill on both placements. They assert these
properties but do not print final native `StoreStats`.

## IC state and instructions

The exploratory API screen has one candidate trial against three baseline trials:
80 of 548 cases improve, 462 are unchanged and six empty constructors increase
by 128 instructions (at most 0.0495%). The best reduction is 0.410%, for the
100-element retained Set difference case. This is a modest cleanup, not a large
performance improvement.

Exact committed memory snapshots match in every screened case: all 548
`memory_before` and `memory_after` pairs, plus both snapshots for all 1,254
recorded steps, equal each of the three baseline trials. This covers recorded
entry counts, allocation/group/pool counters and backing capacities. It does
not establish equal intra-call peaks or byte-for-byte images.

Reducing metadata operations without changing placement or the payload work
leaves most IC costs intact. The results support removing redundant work while
directing the next substantial optimization toward cold access paths and
collection work. They do not justify a larger allocator configuration layer.

## Reproduction and evidence

Run `python3 research/experiments/2026-10-17-allocator/analyze.py` from the
repository. It verifies the native deltas and exact IC memory comparisons,
writing [native-comparison.json](native-comparison.json) with input hashes.

- [Baseline native log](../../archive/artifacts/2026-10-17-performance-candidates/allocator-handoff/baseline-group-allocation.log)
- [Candidate native log](../../archive/artifacts/2026-10-17-performance-candidates/allocator-handoff/store-focused.log)
- [API instruction comparison](../../archive/benchmarks/results/2026-10-17-allocator-handoff/comparison/instructions.csv)
- [Screen scope and provenance](../../archive/benchmarks/results/2026-10-17-allocator-handoff/comparison/summary.json)
- [Frozen candidate and qualification manifest](../../archive/artifacts/2026-10-17-performance-candidates/allocator-handoff/candidate.json)
