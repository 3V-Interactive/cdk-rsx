# Independent review: round three

**Decision: ACCEPT the five-change composition with the 1,024-byte Radix cutoff.**

Source correctness, matched performance/provenance, all 27 correctness Wasms and
the separate width gate pass. The remaining workload tradeoffs are explicit below;
acceptance does not mean every operation became faster.

Baseline: commit `1f0076f4e40a2863da31446490a54646f12af445` and the
[022339 benchmark](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md). Reviewers did not build
or modify production code; the measurement owner controlled canonical source and
executable qualification. The [round record](2026-10-17-round3.md) retains the
candidate history and individual reports.

## Selected source

The [final composition](../../archive/artifacts/2026-10-17-round3/combined/composition.json)
contains five changes. Its [333-input freeze](../../archive/artifacts/2026-10-17-round3/qualification-final/source.json)
has SHA-256 `beecc5bfd7c9f5baa2508e86be39d435c34ec96556ef8db4be34cdc7abd2bbc2`.
The patch sequence was independently reconstructed from the immutable baseline,
including formatting and the final cutoff successor. All frozen live/archive
inputs and seven changed source/test files matched. No adaptive Hash layout,
compatibility reader or local rollback machinery is included.

| Change | Required invariant retained |
| --- | --- |
| Lean allocation release | Only descriptor revision/head and optional root change; narrow writes update the same cached fields. Neighbor checks, authority removal, access-cache invalidation and reuse ordering remain. |
| Paired allocator counters | Static adjacency permits one 16-byte read/write; both arithmetic operations remain checked before publication, and every accounting event remains. |
| Immutable Object reads | Cold stable header/field-prefix fusion retains descriptor, live-bit, incarnation, owner, kind, complete-capacity and field-range admission before the callback. Prefetched bytes stay private; no cache or scratch borrow crosses a nested callback. Retained, warm, distant-field and Write paths remain narrow. |
| Hash point reads | Routing borrows initialized encoded bytes and returns owned links. Fixed prefixes stay bounded, equality precedes value decoding, and membership remains key-only. Root admission, references, cursor revisions and fixed node geometry remain unchanged. |
| Radix pooled values | Alignment separates private value tags from ordinary allocation identities. Complete encodings through **1,024 bytes**, including header and reference ledger, use fully initialized private classes; larger values keep ordinary incarnations. Codecs see only the exact encoding. New references are retained before old ones are released; no payload borrow survives release. |

Focused source/test review covered both placements, stale/invalid admission,
nested reads, far-field fallback, reference multiplicity, temporary detachment,
reopen, bounded reclamation and exact 1,024/1,025-byte storage-class transitions.
The Radix writer and decoder share the same cutoff constant. Ordinary 2,048,
2,049 and larger encodings remain tested; there is no old-format fallback.
The documentation was checked against this source, including correcting an
ambiguous claim about the order of old-payload release and node publication.

## Candidate selection and measured width boundary

All standalone screens passed independent source/artifact, numerical, committed
memory and cleanup audits. They were one candidate trial against three baseline
trials, not final combined evidence. Their complete body-or-inner residuals remain
in the linked reports.

| Screen | Audited result and disposition |
| --- | --- |
| [Lean release](../../archive/artifacts/2026-10-17-round3/allocator-lean-release/report.md) | 1,960 cases; modest deletion savings, maximum body regression 0.07551%; shortlisted. |
| [Paired counters](../../archive/artifacts/2026-10-17-round3/allocator-paired-counters/report.md) | 1,056 cases; 210 improvements, 846 unchanged, no regression in either interval; shortlisted. |
| [Object reads](../../archive/artifacts/2026-10-17-round3/object-read-fusion/report.md) | 1,960 cases; 1,239 body improvements, with two body-or-inner stable Radix prefix residuals; shortlisted with combined controls. |
| [Hash reads](../../archive/artifacts/2026-10-17-round3/hash-reads/report.md) | 522 cases; 270 improvements, 186 unchanged, 66 small regressions in both intervals; shortlisted separately from layout changes. |
| [Radix scalar values](../../archive/artifacts/2026-10-17-round3/radix-pooled-values/report.md) | 306 cases; 284 improvements, 18 unchanged, four small retained replacement regressions. This measures scalar values, not variable-width boundaries. |
| [Adaptive Hash layout](../../archive/artifacts/2026-10-17-round3/hash-layout/report.md) | Rejected despite memory savings: ordinary single insertion at 100,000 entries rose 74.47% retained / 55.27% stable. |
| [Adaptive Hash leaf capacity 64](../../archive/artifacts/2026-10-17-round3/hash-geometry64/report.md) | Rejected: partition insertion rose 111.82% / 80.03%, with additional ordinary insertion regressions. |

The [2,048-byte width experiment](../../archive/artifacts/2026-10-17-round3/width-2048/timing.md)
exposed a class boundary: at 1,025 encoded bytes, committed allocation increased
by 69,888 bytes per backing and retained replacement instructions rose 47.81%
for one replacement and 11.91% for 32. This justified the simpler 1,024-byte limit.

The [final width gate](../../archive/artifacts/2026-10-17-round3/width-1024/timing.md) independently
passes all 144 observations, 24 three-trial medians, instruction/memory table
values, source/artifact lineage and owned cleanup. The archived control Wasms
were rerun; their 72 observations reproduced the earlier control exactly.
Canonical crate paths, compiler/transformer, runner, Candid and the complete
compiled fixture match. The final source restored after the control build
matches every frozen input.

At 1,025 bytes, final committed allocation equals control and replacement
instructions improve 0.48% retained / 0.33% stable for one, and 3.87% / 3.33% for
32. Every measured batch improves. Four single-replacement residuals remain:
retained 512 bytes +0.67%, retained 1,024 +1.28%, stable 64 +0.44%, and stable
1,024 +0.36%. These are whole-combination results on a separate 32-record fixture,
not isolated Radix attribution or a guarantee for every width and workload.
Memory values are committed snapshots, not peak allocation or traffic.

## Qualification boundary

The [native lineage](../../archive/artifacts/2026-10-17-round3/qualification-final/native-summary.json)
verifies 1,116 overlapping passing executions at the combined 2,048-byte checkpoint,
then 42 affected final-cutoff reruns: library, raw/scoped Radix, pooled reference
boundaries and collection upgrades. Formatting, static contracts and source policy
passed. Only the cutoff constant and its test changed between those checkpoints.
This is explicitly broad-checkpoint coverage plus affected reruns, not 1,116
unique tests or a complete broad rerun at the final cutoff.

The [existing IC suite](../../archive/artifacts/2026-10-17-round3/qualification-final/qualification.md)
passes independent audit of all 333 live/archive inputs, both 322-input build
guards, 51 actual/archive artifacts, 13 installed Wasms, runner/report identities
and owned cleanup. Actual reports confirm typed/nested upgrades, cached-Store
growth and query/trap rollback, sparse high addresses, and late install failure
restoring both complete backing images and the old binary. Installation consumed
4,103,642,197 instructions over three rounds; the same-geometry lookup remains
1,037,352 with and without 8,192 pending retirements. These are lifecycle probes,
not ordinary collection performance measurements.

The [new-collection campaign](../../archive/artifacts/2026-10-17-round3/new-collection-qualification/execution.json)
also passes: 434 frozen inputs, 437 archive members, 62 artifacts, 12 compiler
closures and all ten case/runner identities and cleanup verify. Eight cases test
query discard, trap/retry, KEEP and boundaries in both placements; two distinct
V1→V2 Hash/Radix conversions verify complete values, mutation and reopening.
All 217 overlapping production inputs match the final freeze. Together with the
two pooled-value artifacts below, 27 actual correctness Wasms have passed.

The first dedicated KEEP fixture failed because startup correctly reclaimed a
retired Cell: blocks 29→28, allocated bytes 38,912→38,656, retired resources 1→0.
Payload and reference assertions had passed. Its failed receipts remain archived.
The reviewed correction performs bounded reclamation after the preserved trap,
retry and reference checks, then takes the pre-KEEP baseline. Exact value,
reference, stable-image and counter assertions remain; the separate corrected
correctness artifacts do not replace the identical timed fixture.

The [corrected pooling lifecycle](../../archive/artifacts/2026-10-17-round3/pooling-qualification/qualification.md)
passes both placements. Its 246 archived inputs, 13 artifacts, two compiler
closures, installed identities and cleanup verify. Exact reference multiplicities
survive 1,024→1,025→256→2,048→2,049-byte replacements, post-finalization trap/retry
and KEEP. Private slots/bytes and retired resources return to zero; 16 KiB of pool
reservation remains, so this proves reclamation of slots/resources, not release
of every reserved byte. The ordinary Hash 191-key growth/clear/refill probe passes.

## Final matched result

The [032600 summary](../../archive/benchmarks/reports/bench-2026-10-17-032600-summary.md) and
[complete comparison](../../archive/artifacts/2026-10-17-round3/combined/comparison/summary.json)
pass independent numerical and provenance review. All 2,940 instruction/repetition
rows, 178,020 operation-memory rows, 1,590 population rows and their residual/change
subsets were recomputed from both 8,820-sample raw archives. All three final trials
repeat instructions, complete measured steps and committed memory exactly.
Both instruction intervals have **2,496 improvements, 428 unchanged and 16 losses**;
907 body improvements are at least 1%, while 1,589 are smaller.

The final 413-input source archive has only the seven approved source/test changes.
Fixtures, harness, protocol, catalog, measurement boundaries and toolchain match
the baseline. The actual runner, 26 Wasms/compiler closures, all 78 original-byte
and compressed shard hashes, exact merged union, source guards and owned cleanup
verify. The rendered summary's 13 family rows, 34 workload rows, all 16 residuals,
26 population rows and published hashes/links match that evidence.

Twelve HashSet existing-insert/miss-remove cases add 26 retained or 37 stable
instructions. Four retained Radix replacement/edit cases at 100 entries add
1,284–1,374 body instructions; maxima are **0.3641% body / 0.6029% inner**.
The separate width gate retains its four single-replacement residuals, at most
**1.2807%**, even though all its batch cases improve. All operation-memory increases
are Radix private-slot/count/reservation accounting; no capacity counter increases.
Those overlapping counters must not be added to total allocation or IC capacity.

This is matched scalar-workload evidence plus a separately bounded width probe.
Counters exclude Candid and post-return costs; read cases run within updates.
Message-boundary maxima are not intra-call peaks or dirty-page counts. Retained
logical rollback and full stable-image rollback remain distinct qualification
claims. No further source, evidence or correctness blocker remains for this commit.
