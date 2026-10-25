# Independent review: consumed Map results at 100k entries

16 October 2026. Read-only source and evidence audit. This review owns only this
document and does not run builds or change benchmark inputs.

## Status

| Evidence | Status |
|---|---|
| Timed payload consumption | Source review passed independently by three readers; compiled Wasm also confirms both end counters follow scalar checksum work. |
| Dataset, operations and snapshot boundaries | Source review passed; unchanged from the original focused fixture. |
| Frozen source, executable and raw observations | Passed: 552 calls, 184 complete three-trial groups, 15 installations and all frozen hashes checked. |
| Dated report numbers and claims | Passed: all 40 data rows and eight stated ratios independently recomputed from raw observations. |

Final report: [bench-2026-10-16-181253.md](../../../bench-2026-10-16-181253.md).
No blocking findings remain for this cohort's stated workload and intervals.

The [original cohort](../2026-10-16-map-100k/review.md) returned Motoko tuple
references without forcing their fields inside the Entries interval. That cohort
cannot support matched consumed-entry ratios. This cohort corrects the workload
and must supply the final report's results; old and new search counts are not
interchangeable.

## Consumption and timing

Both implementations start the checksum at zero and fold
`h = wrapping_u64(h * 1099511628211) XOR value`. Entries folds each yielded key,
then its value. Keys folds each yielded key. Find folds only its matching key and
value; an unsuccessful Find and empty stream return zero. Rust uses
`wrapping_mul`; Motoko uses `Nat64` wrapping multiplication (`*%`). The checksum is
part of the returned Candid result. The runner independently folds the expected
sorted payloads and checks exact equality, in addition to checking every result
pair/key and the examined count.

The fold occurs before both inner and body end counters. This forces actual
scalar consumption during the measured result construction even when Motoko can
retain the original tuple reference. Cursor creation, lazy first seek or eager
first-leaf load, advances, checksum arithmetic and result allocation all remain
timed. There is no subtraction of checksum cost: the measured workload is
consumed iteration, not a bare iterator instruction count.

A read-only inspection of the executed Wasms confirmed this is more than source
ordering: Motoko's compiled search performs checksum calls that unbox scalar
operands before both end counters. Both RSX Wasms likewise contain the digest
multiply/XOR and checksum stores before the end counters in the exported search
body. No checksum work was deferred to excluded reply encoding in those artifacts.

Predicate Find remains an ascending key-equality search. Its miss target is the
absent interior key `1`; last and miss inspect 100,000 entries and the middle
case inspects 50,001. Hashing only a found pair does not make failed predicate
search a full-value checksum scan. Motoko uses its native recursive Find; RSX
uses its existing entry cursor. Those are observable library implementation
choices, not proof of identical algorithms.

Body counters include scoped root acquisition/finalization; inner counters begin
inside the acquired capability. Request decoding, work before the first counter,
reply encoding and later runtime work are excluded. Neither counter is a
whole-message IC billing total. Restoring a snapshot without explicit warmup does
not establish physical disk coldness.

## Workload and statistical interpretation

Each canister starts with the same verified 100,000-entry spaced-key map. The
shared deterministic shuffle is transformed by doubling offsets within each
unsigned half; values are `ordinal(transformed_key)`. This differs from the older
bulk-population trace and cannot be compared by substituting historical absolute
counts.

Every point operation is a single operation in a single update: eight hit
positions, four misses and eight distinct new keys. Every call restores the
same populated snapshot; each insertion ends at 100,001. All 100,000 baseline
pairs are checked once per installation. Each insertion checks its new pair,
length and eight distinct original neighboring/distributed keys, without claiming
a full post-insert rescan.

Entries and Keys use inclusive lower bounds and limits 32/128. Six lower bounds
cover two interior positions, an interior gap, the gap between unsigned halves,
a 17-row tail and an empty past-end result. There are 24 such stream cases and
four predicate cases per implementation. Three implementations expose search;
two archived upstream controls expose only point methods. Completed execution is
552 measured calls, 184 case groups and 15 fresh installations.

Per-case min/median/max describe three trials of the same key or search request.
Point distributions separately take the min/median/max of per-key medians across
the selected positions; these are key-position differences, not batch costs or
trial variance. Stream per-item costs, if reported, must use actual returned
counts, including 17 at the tail and no denominator for zero rows.

## Memory and provenance gates

Wasm/stable capacities, allocated block bytes/counts and cumulative allocator
traffic are different metrics. Zero net allocation or capacity change does not
prove zero allocation calls or characterize split/growth worst cases. Missing
upstream/Motoko allocator metrics remain unavailable rather than zero. RSX and
Motoko use wasm64; the reused upstream point controls use wasm32. Their missing
search endpoint does not imply missing stable-structures range support.

Final review verified all three source manifests, archive members, pinned inputs,
installed Wasm hashes, runner and PocketIC executable, trial completeness,
payloads/checksums, summary arithmetic and memory deltas. Motoko's plugin manifest
reports a dirty source build; exact compiler/RTS/plugin hashes identify it instead
of an assumed clean release. Reused upstream controls require their original
report/archive provenance; the new source snapshot is not their exact historical
rebuild snapshot.

## Final verification

- All 249 source/config files match the before-build, after-build, after-run and
  embedded manifests. The source archive contains exactly those files with
  matching contents. All 76 frozen input files and five executed Wasms match.
- Motoko's 59 source/artifact inputs, compiler and both RTS files match their
  manifests. The reused upstream binaries match the original qualified report;
  the supplemental original report, source archive and manifest hashes match.
- The full key trace was independently reconstructed. Every result key/value,
  examined/returned count and all 252 returned search checksums match. Every case
  contains trials 1, 2 and 3 with identical body and inner counters.
- All 184 case summaries and 15 point distributions recompute exactly. All 40
  final-report table rows and eight comparison ratios match independent
  calculations from raw samples. Report links resolve.
- All 120 individual insertions have zero net Wasm/stable capacity growth. RSX
  additionally has zero net allocated-block/byte growth. Population capacity
  and allocator observations agree across all three trials of each stack.
  These are not allocation-call traces or split/growth worst-case tests.

Evidence identities:

| Artifact | SHA-256 |
|---|---|
| Corrected raw results | `5daaa7eb5e482051c6ed0aef9811123de584c1875247804d8f057e777961f3ea` |
| Executed runner | `0b19cee7be77d798c80b86685122f2f6750f6c320149b777ea85914d6cadff93` |
| PocketIC 16 executable | `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792` |

The findings support the report's scoped conclusions: RSX wins the selected
point and consumed-page cases against this mo:fast fixture, while absent
predicate traversal costs 6.37 times as many instructions for retained RSX and
6.64 times for stable RSX. Upstream raw stable remains cheaper on the selected
point operations. No conclusion here claims complete-message billing, identical
algorithms/guarantees, every key distribution, or a before/after production gain.
