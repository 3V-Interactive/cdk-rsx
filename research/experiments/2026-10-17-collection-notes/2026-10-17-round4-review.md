# Independent review: round four

Baseline: commit `c2ae4faafac5f7b7628dd02a4d23709540953718` and the accepted
[032600 result](../../archive/benchmarks/reports/bench-2026-10-17-032600-summary.md). Production remains read-only
for reviewers; the measurement owner controls canonical changes and execution.
Source approval permits measurement, not selection or a performance claim.

**Final decision: ACCEPT** the three selected changes after independent source,
matched benchmark and actual lifecycle review. The complete workload tradeoffs
remain in the [final comparison](../../archive/benchmarks/reports/bench-2026-10-17-041451-comparison.md).

## Source decisions

| Candidate | Exact patch SHA-256 | Current decision |
| --- | --- | --- |
| Keyless Radix value traversal | `ec1ce5ab26b8e43154040217228aaf89778e81d37080be116769cf37059e2f7f` | Specialized successor ACCEPTED in final composition |
| Inline fixed Radix values | `c27112cf1e25b1ab4db6ad87f04b35be098edc957345605b50f6f474ad932ea4` | ACCEPTED in final composition |
| Grouped initialized allocation | `4198af39247c38ece681199aedf3782cd20861c0fe7af967f6dd9c2e41868f62` | Source/evidence PASS; rejected for insufficient benefit |
| Service-owned field cache | `189ebfb6b201b77cf12d24f0b75c145b544b3b897e1db26339a5e08c946032c5` | Source/evidence PASS; rejected after actual-query controls |
| Private-pool control identity reuse | `4673221b01b63d643b09c0e6756dee708920a6ec74cc8c0c4c9b1ec37027ca42` | ACCEPTED in final composition |

Keyless value traversal keeps its working key for bounds, pruning and ordering,
but clones it only when returning a key or pair. Value traversal returns the same
owned decoded values without cloning the unused key. Mutable cursor revision and
resource checks, immutable admission, error/exhaustion fusion and continuation
semantics remain. Tests cover binary/empty keys, long prefixes, ranges, mixed
continuation and stale aliases in both backings. It relies on the existing
decoded node's `Option<ValueRef>`, not raw terminal bits, so it can compose with
inline storage without duplicating representation logic.
The reviewed successor restores the original tuple/key-production shape for
key/pair callers with a compile-time selection; value callers receive an empty
key descriptor while traversal still maintains its working key. Binding and
tests are unchanged. This addresses the first measured regression without a
new runtime branch or changing cursor semantics; its measured result is recorded below.

Inline Radix storage applies only to compiled fixed widths through sixteen bytes
with no references, including width zero. The schema fingerprints that profile;
the new format has no old-format reader. An initialized terminal-present byte
distinguishes absence from zero-width and all-zero payloads. Decode sees exactly
the compiled width; encoding occurs before mutation. Variable, unknown-width,
larger and reference-bearing values keep the existing external ownership path.
Six focused tests cover width boundaries, bit patterns, fanout collapse/reopen,
decoder fusion, encoding failure, rollback and profile mismatch.

Grouped initialization adds one common Store author operation and forwards it
through migration, birth and tracing adapters. Prefix bounds and group ownership
are checked before allocation mutation; the existing initializer writes the
prefix and zeroes every remaining accessible byte before live-start authority
is published. The zeroed allocation method delegates with an empty prefix.
Map removes only the second write to fresh payload slabs; reused slabs still
receive payload writes, index/revision publication remains, and old slabs are
freed afterward. Exact immutable-base and six overlay hashes match. The separate
test patch `8a8683a908e062f682512840ca85d5ce34f8e25b2d2fac9bb78b1de35821d2b1`
covers reuse, stale identities, zero tails, reopening and rejected-operation
rollback in both placements. Native backing counts are not IC instruction fees.

The field cache keeps small copied bytes on the service, keyed by compiled field,
current revision and transient Store epoch. Every hit admits the active resource
and owner; no cache borrow crosses decoding. Raw Module/ModuleRef views have no
cache borrow, while service views borrow their binding. The epoch invalidates
native Store-only reopen/rollback even when a retry reaches an identical persisted
revision. Five focused tests cover separate aliases, independent fields, raw
publication, root replacement/free, retirement/reuse, wrong owner/Store and that
same-revision retry. All seven immutable-base and overlay hashes verify; the test
patch is `40af0cee3c4b541738238aa0cd4da8186aa60eb96780d079d1decfff18308acd`.
IC query/trap semantics restore transient caches with their backing state.
Raw code that reconstructs a Store-private retention-edge block and aliases it as
a typed Object payload violates the existing valid-writer representation
contract; additional root/incarnation checks would not repair that false contract.
No supported typed Object path aliases those internal records.

Private-pool release reuses only an exact full control BlockId already admitted
in the current Write cache. Active resource admission still precedes the hit;
supported live paths cannot free or replace a control. Cold admission checks its
live bit, incarnation, owner, flags, exact length and immutable class prefix in a
bounded eighty-byte read before inserting the identity or changing the slot
bitmap. No mutable list fields are cached. The minimum block geometry proves the
read stays within initialized backing. The separate test patch
`a6e80822541bfe735c0c19e72549449ba344557694cebabca24a1da9c2a562a8`
covers mismatch, class/incarnation, repeated free, retirement and reuse in both
backings. Independent source review found no blocker.
An in-memory replay of source then tests reproduces the measured `pool.rs` hash
`46846d5d45689649cca9e80e54f05735735464448d193a9a1b478780680e9935`.
The author test manifest describes the tests-only overlay, not that composition.

## Measurement contract

The [round-four pin](../../archive/artifacts/2026-10-17-round4/baseline.json) is
`edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359`.
The reporting successor changes only its pin and round/control labels; the suite
reader is byte-identical to the previously reviewed implementation. All pinned
inputs and the recorded fourteen offline checks/actual baseline load verify.
It retains strict fixture, harness, protocol, catalog and runtime parity,
complete selected cohorts, independent trial medians, nullable memory metrics
and complete body-or-inner residuals. Final acceptance requires the selected
composition's full 8,820-sample matrix plus relevant native and actual IC checks.

## Standalone evidence

The [first keyless Radix screen](../../archive/artifacts/2026-10-17-round4/radix-values/report.md)
passes independent evidence review, but was superseded by the specialized version. All
306 instruction/repetition rows, 102 residuals, 18,360 operation-memory rows and
120 population-memory rows recompute exactly. There are 36 improvements, 168
ties and 102 regressions in both instruction intervals. At 100,000 entries,
value scans improve 29.36% retained and 25.69% stable, while key/pair scans
regress about 1.17–2.60%. Memory is unchanged; single-trial repetition remains
unestablished. The immutable source has exactly the three approved differences;
runner/protocol pins, two actual Wasms and compiler closures, six gzip shards,
306-sample union, guards and owned cleanup verify. The 44 native executions,
fourteen displayed rows, twenty-two links and nine hash rows also verify. This
is an operation-specific gain, not an across-the-board result.

Its [const-specialized successor](../../archive/artifacts/2026-10-17-round4/radix-values-specialized/comparison/summary.json)
passes independent review: eighteen value-stream cases improve and the other
288 cases are exactly unchanged in both intervals, including all key/pair scans.
At 100,000 entries, value scans improve 29.4793% retained and 25.7982% stable.
All memory metrics are unchanged. Exact source, two Wasms/compiler closures,
six shards, 306-case union, guards, cleanup and 44 native executions verify.
The original screen's immutable report and summary are preserved; the successor,
not that original implementation, is selected in the accepted composition.

Grouped initialization's [034758 comparison](../../archive/artifacts/2026-10-17-round4/grouped-init/comparison/summary.json)
also passes independent evidence review. All 1,304 cases recompute to 42 wins,
1,232 ties and 30 losses in both intervals. Maximum body improvement is 0.052183%
and maximum regression 0.002178%; this does not justify the added public API and
adapter surface, so the candidate is rejected. All 79,104 available operation
memory metrics and 656 available population metrics are unchanged; 216 and four
Bloom cardinality metrics respectively remain unavailable. Exact source changes,
sixteen Wasms/compiler closures, thirty-two gzip shards and sample union, guards,
cleanup, 174 native executions and the locality adapter check verify. No wider
workload claim or new experiment follows from this selected screen.

The [bound-cache warm screen](../../archive/artifacts/2026-10-17-round4/bound-access/report.md)
passes evidence review, but the candidate is rejected after the separate
cold/single-field, dynamic-binding and actual-query controls. All 1,252 cases and 230 body-or-inner
residuals recompute. Body has 1,026 improvements and 226 regressions; inner has
1,026 improvements, 127 ties and 99 regressions. Stable 100,000-entry Map/HashMap
single hits improve 41.21%/45.27% in body instructions, while their batch32 gains
are only 0.95%/1.51%. Stable Map population regresses 196,474,387 instructions
(2.54244%); retained 100-entry Radix key scans regress 4.67917% body and 5.80971%
inner. Every NodeStore row adds 32 body instructions per call with unchanged
inner work. Four retained small-Map insert/put/swap/upsert cases regress only
inside the inner interval. These are not universal gains.

All 75,984 available operation-memory and 656 population metrics are unchanged;
216 and four Bloom cardinality metrics remain unavailable. Exact 414-input source,
sixteen Wasms/compiler closures, thirty-two shards/sample union, guards, cleanup,
158 native executions and the report's eighteen table rows verify. The population
endpoint calls the service's field projection for each insertion; ordinary API
batch operations bind the collection once. That source distinction is verified,
but does not by itself quantify the cause of the measured regression.
The separate actual-query companion passes source review: unique nonces prevent
query-result reuse; it includes genuine single-getter and handle controls,
fresh dynamic bindings, explicit update warming, invalidation, trap/different
retry and KEEP/rebind. Its [actual execution](../../archive/artifacts/2026-10-17-round4/access-control-retry/execution.json)
also passes independent review: all 120 observations, twenty summary rows, four
rollback/retry/KEEP cases, exact control/candidate compiler paths and artifacts,
source closures and owned cleanup verify. Cold scalar/handle costs rise
1.48–1.67%, dynamic scalar/handle 1.47–3.16%, and cold two-pass reads 2.53–5.32%;
update-warmed two-pass reads improve only 0.80–0.99%. This separate companion
supports rejecting the general cache despite selected warm stable lookup gains.

The [inline Radix screen](../../archive/artifacts/2026-10-17-round4/radix-inline/report.md)
passes independent review and supported provisional selection. All 306 cases
recompute to 268 improvements, 24 ties and fourteen regressions in both intervals.
Stable 100,000-entry get32 improves 79.7438% in body instructions. Three stable
corpus controls instead add 61,232, 65,753 and 69,274 instructions (11.51%, 13.20%
and 15.74%). Those controls traverse a separate thirty-two-key scratch map and
return 26, twenty and fifteen entries; they are not thirty-two point lookups in
the large tree. Retained 100,000-entry insert32 adds 12,215 instructions (0.32648%).
The other ten regressions are eight small key scans adding 397 instructions and
two small contains checks adding one.

At 100,000 entries, private slots fall by 100,000 and private requested bytes by
6,400,000. Allocated-block and pool-reserved bytes each fall by 6,606,848, and
combined backing capacity falls by 7 MiB in each placement. These counters overlap
and must not be added. All memory rows, source/archive identities, two Wasms and
compiler closures, six shards, guards, cleanup, 51 native executions (including
three compile-fail doctests), and the report tables verify. The one-trial screen
measures fixed eight-byte scalar values. The final combined suite and lifecycle
checks below qualify the selected composition; all fourteen residual controls remain.

The [private-pool release screen](../../archive/artifacts/2026-10-17-round4/private-release/report.md)
also passes independent review and supported provisional selection. All 1,140
cases recompute to 52 improvements, 968 ties and 120 regressions in both intervals.
Bounded 100,000-entry HashMap clearing improves about 1.17% retained and 0.56%
stable; Radix clearing improves about 1.00% and 0.74%. These totals cover 98 calls,
not one unbounded call. The worst residual adds 244 instructions to retained
100-entry Deque truncate32: 0.129492% body and 0.236992% inner. Unlike the rejected
grouped initializer, this reuses an existing internal cache without adding a
public API or cache fields.

All 69,264 available operation-memory and 496 population metrics are unchanged;
216 and four respectively remain unavailable. The exact 413-input source, twelve
Wasms/compiler closures, twenty-four shards/sample union, guards, 108 native
executions, report rows and cleanup verify. Three server receipts observed
already-exited zombies before reaping; no worker/server process or owned temporary
file remains. Its combined qualification is recorded below.

## Final composition release

The [selected composition](../../archive/artifacts/2026-10-17-round4/combined/composition.json),
SHA `869ca75667e824978ac13532f170b3693f6ab188f2234ecea4902295b1964e38`,
passes exact source review. Its six changed files equal the independently
reconstructed approved Radix and private-release compositions. All 334 live and
archived qualification inputs verify; every other production input equals the
immutable baseline. The rejected binding cache, tests, Store epoch, optional
atomic-method cleanup and grouped allocation API are absent. Fresh final-source
native logs independently verify 1,138 overlapping passing executions
(717 + 4 + 151 + 266), with three existing ignored doctests. Build-time contract,
source-policy and Wasm capability checks pass.

## Final acceptance

The [full matched evidence](../../archive/artifacts/2026-10-17-round4/final-comparison/summary.json)
passes independent review: 2,940 cases and 8,820 samples produce 310 improvements,
2,436 exact ties and 194 regressions in both instruction intervals. All three
instruction, committed-memory and measured-step trials repeat exactly. The
414-input source archive, 26 actual benchmark Wasms and compiler closures,
78 gzip shards, request/output equality, guards and owned cleanup verify.
All 552 ordered Map cases remain unchanged. No observed memory metric increases;
unavailable Bloom cardinalities remain null.

The three stable auxiliary Radix corpus traversals add 61,232–69,274 body
instructions (11.51–15.74%). They visit a separate 32-key diagnostic map, not
32 keys in the main 100,000-entry tree. Every other body increase is at most
0.3411% (0.3491% inner). These costs remain explicit alongside the large Radix
lookup/value-scan gains and 7 MiB capacity reduction at 100,000 entries. The
[complete residual table](../../archive/artifacts/2026-10-17-round4/final-comparison/regressions.csv)
preserves all 194 cases. This acceptance is not a claim of universal improvement.

All **27 actual correctness Wasms** independently pass receipt and output review:
the [existing 13-artifact lifecycle suite](../../archive/artifacts/2026-10-17-round4/qualification-final/qualification.md),
the [12-artifact collection/conversion suite](../../archive/artifacts/2026-10-17-round4/new-collection-qualification/qualification.md)
and the [two-artifact inline/pooling suite](../../archive/artifacts/2026-10-17-round4/collection-qualification/qualification.md).
Source archives, actual artifacts, compiler inputs, execution reports and owned
cleanup match the final selected source. Coverage includes query discard,
trap/rollback/retry, distinct V1/V2 nested conversions with saved long cursors,
inline terminal presence and external fallback, reference ownership, KEEP and
reclamation. The shared suite verifies time-sliced atomic conversion across three
rounds and restored state after a late failure. Retained collection evidence is
logical values and counters, not full memory images; same-format KEEP does not
demonstrate migration from an older internal Radix format. Final active private
slots/bytes and retired resources are zero in the dedicated boundary fixture,
with 48 KiB reserved for reuse.

The final report's tables, local links and evidence hashes pass review. Current
whitepaper, locality, status and verification wording matches the implementation
and these limits. No source, correctness, provenance or documentation blocker
remains; rejected experiments remain research only.
