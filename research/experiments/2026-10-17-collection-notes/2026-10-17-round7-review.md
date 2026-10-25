# Independent review: round seven

Baseline: `cf3cede10a7d253714afdfe66b6c6769ceaaffb4`, qualified by the
[055802 comparison](../../archive/benchmarks/reports/bench-2026-10-17-055802-comparison.md). Reviewers do not
change production or run builds. Source approval releases measurement;
**ACCEPT**: the selected composition, repeated full suite, native/static checks
and all 27 actual IC qualification Wasms pass independent review. Existing
helpers and compressed authoritative evidence are reused; measured tradeoffs
remain explicit below.

## Reporting and evidence boundary

The [baseline pin](../../archive/artifacts/2026-10-17-round7/baseline.json), `c7ccb5a7…50e13e`,
and reporter `2ad2f638…acb726` pass review. Only round labels and the pin change;
the strict reader is unchanged. Independent checks cover fourteen durable inputs,
195 benchmark inputs, 26 archived/current Wasms and the runner. Comparing all
421 measured inputs with `cf3cede` finds only the previously reviewed native-test
expectation successor, with no product or timed-workload change. Fifteen offline
checks and the actual archived 8,820-sample load pass.

Every completed screen below passes independent raw numerical, memory, source,
artifact/compiler, unchanged harness/runtime, native and cleanup review. Ordinary
screens use one candidate trial against three baseline trials; that does not
establish candidate repeatability. Body/inner intervals are distinct and neither
is whole billed-call work. Committed snapshots do not establish transient peaks.

| Screen | Body and inner: improve / tie / regress | Disposition and material limits |
| --- | --- | --- |
| [RTree array return, 111349](../../archive/benchmarks/reports/bench-2026-10-17-111349-comparison.md) | 0 / 12 / 120 | Rejected. Retained 100k scan adds 83.81M body instructions, about 70%; population adds 1.723B across 196 calls. Memory ties; native 25. |
| [Sequence windows, 111948](../../archive/benchmarks/reports/bench-2026-10-17-111948-comparison.md) | 198 / 264 / 126 | Selected for combination. Worst relative loss is empty-page +200, +0.2075% body / +1.7429% inner; largest absolute loss +202. All 35,280 operation and 360 population memory comparisons tie; native 57. |
| [Hash16, 112421](../../archive/benchmarks/reports/bench-2026-10-17-112421-comparison.md) | 416 / 39 / 67 | Measured alternative. Worst miss32 +4,990, +2.791% body / +5.335% inner. Operation memory: 17,358 ties / 13,962 decreases; population: 132 / 108; no increases or unavailable metrics. Native 55. |
| [Hash64, 112609](../../archive/benchmarks/reports/bench-2026-10-17-112609-comparison.md) | 353 / 36 / 133 | Measured alternative. Small retained take-miss adds 80,078, +81.67% body; stable 100k Set population adds 143.53M across 196 calls. Memory increases in 2,056 operation and sixteen population rows. Native 55. |
| [NodeStore edit, 112829](../../archive/benchmarks/reports/bench-2026-10-17-112829-comparison.md) | 39 / 102 / 45 | Rejected. Retained 100-entry edit32 adds 667,816, +100.545% body. Memory ties; native 20. |
| [RTree caller buffer, 112950](../../archive/benchmarks/reports/bench-2026-10-17-112950-comparison.md) | 88 / 12 / 32 | Selected for combination. Retained 100-entry remove32 adds 66,010, +5.997% body / +6.504% inner; largest absolute increase is stable 100k remove32 +225,899. Memory ties; native 25. |

Eight Hash64 unordered-prefix outputs differ legitimately under the unchanged
membership/cardinality/value oracles. Hash16's failed test-import attempt is
preserved; the import-only successor did not change product source. The Hash32 and object32 screens also pass complete review: 358 improvements,
37 ties and 127 regressions. Their 522 scalar samples and six comparison CSVs
are byte-identical. Operation memory has 20,972 ties, 7,786 decreases and 2,562
increases; population has 160/60/20. The worst absolute/body loss is stable 10k
Set insert32, +550,606 (+12.7621%); the worst inner percentage is stable 100-entry
Map miss32, +14.8615%. Exact source/artifact/runtime/cleanup and native 55/60
receipts agree. The [wire32 report](../../archive/benchmarks/reports/bench-2026-10-17-113113-comparison.md)
and [object32 report](../../archive/benchmarks/reports/bench-2026-10-17-113340-comparison.md) retain all 127
residuals. Object-ABI scalar equality is not a derived-record performance claim.

The [sequence prefix companion](../../archive/artifacts/2026-10-17-round7/sequences-prefix/summary.json)
passes independent review of 144 calls, 24 pairs and three exact repeats.
All eighteen one-item cases cost another 1,015–1,716 instructions
(+0.572–1.513% body, up to 12.585% inner); six crossing-32 cases save 7,604–11,126
(2.782–4.013% body). Committed memory ties. This closes the nonempty-prefix-one
gap in the ordinary scalar catalog; it does not establish wide/variable-profile
performance. Source/protocol/archived artifacts match. Owned processes and all twelve scoped temporary directories are gone; the
cleanup successor `ff1527b9…` preserves the original evidence hashes.

## Source and invariant review

**Hash.** Exact inline16/32/64 patches reconstruct from `cf3cede`. Count and mask
distinguish zero-width/all-zero entries from absence. Splits, group movement,
removal and clear rebuild mask positions. Full-hash collisions preserve encoded
old bytes without decoding old values; equal-key replacement preserves the stored
representative. Cursors retain owned data and current revision/Store admission.
A promoted singleton may remain an external chain; this is a valid current
representation, not a compatibility path. Reference ledgers preserve occurrence
multiplicity and release ordering.

Final object-ABI patches pass independent reconstruction: 16-group
`d0afddec…7ac002`, 32-group `158ba36b…df3b7a`, 64-group `22cb0267…f583c4`.
Shared eleven-test source is `32eaccbf…fc35f1d`. Eligible object widths and codecs
are used consistently by singleton entries, promoted chains, header bounds,
fused reads and decoders. Object width is independent of wire `MAX_SIZE`.
Canonical external fallback retains its wire representation; only the selected
profile adds object schemas and full recursive object contracts. Tests cover
derived records, padding beyond wire bounds, decoder-free promotion, object
identity mismatch and built-in bounded bytes/text shrinking and regrowing.
Only one selected geometry belongs in production. The direct-u32-mask cleanup
`cbc88ac6…5b2bfc` passes review and yields `58bb3a9f…982102`; both callers
establish the compiled count bound, making alternate mask-width branches and
the old count-below-64 guard unnecessary. Format 3 intentionally rejects
superseded prototype bytes. Both V1/V2 conversion artifacts must be freshly built
with that format, including the derived Value8-to-Value16 inline-to-external case.

**Sequence.** Source `010b3621…bae78`, tests `1ac2d280…0c8ba` and
`9f5472b8…08e361` pass lifetime/error review. A cursor owns copied live-slot bytes;
revision admission precedes cached decoding, external values retain checked exact
reads, and consumers run after the Store loan ends. Pages invalidate a window
before progress can diverge on failure. Zero-width decoding retains slot bounds
after a failed next-link read. The final successor adds only that bound check
and a comment. The logical window is at most 32 slots/2,304 bytes;
`reserve_exact` does not promise a universal allocator-capacity bound.

**RTree.** Initial patch `92f2dee5…5521a0` and caller-owned successor source
`fb4efc24…08c5` pass review. The safe array has eight persistent entries plus one
split-workspace entry. Active-prefix encoding, ordering, tie selection, removal
and condensation preserve the algorithm. Decode errors exit before partial/stale
output is consumed. Admission, serialized cursor proof and load budgets stay
unchanged. The transient Node is 448 bytes on the supported target; 64 resident
nodes alone account for 28 KiB, not an emitted stack bound. Recursive mutations
still carry owned nodes.

The [native corpus receipt](../../archive/artifacts/2026-10-17-round7/rtree-corpus/execution.json),
`f1a85bf0…96672`, passes independent review: exact 42-file sets and bytes on each
side, two unchanged seed files and two passing native runs. The 532-entry corpus
covers extreme/duplicate rectangles, split, condensation, empty collapse, reuse,
reopen and serialized cursor pages in both placements. Source swaps were
sequential and final 421-input restoration was checked; separate full per-run
inventories were not emitted. This proves the finite persistent-image/cursor
corpus, not transient heap identity or IC performance.

**Compact immutable admission.** Source `f90fd23d…96a1212` and test
`4e8a8a75…10e503` pass review. Read retains only meta, placement, inbound count
and reference depth after unchanged full descriptor admission. Complete ResourceId
keys and immutable Store/owner scope make the prelookup namespace check redundant
on a hit; misses still check it. Current-root facts remain exact. Write, format,
API and cache policy/lifetime are unchanged. The 70-resource test covers spill,
eviction, foreign Store identities, forged serials, wrong owner, retirement,
same-slot reuse and reopen. The [113939 screen](../../archive/benchmarks/reports/bench-2026-10-17-113939-comparison.md)
passes full independent review: body 1,841/1,080/19 and inner 1,833/1,080/27,
with all 27 body-or-inner residuals retained. Worst body/absolute loss is stable
100k Node pages256, +398,544 (+0.262404%); worst inner relative loss is Map
reverse-range +515 (+0.485451%) while body improves 266. All 177,696 available
operation and 1,584 population memory metrics tie; 324/6 unavailable metrics
remain unavailable. Exact source, 26 Wasms, native 115 and runtime/cleanup match.

**Radix object ABI.** Patch `277b00bc…370b4` and manifest `0d5e36bc…924ac` pass
exact three-file reconstruction. Five focused tests cover padded object bounds,
derived/object-only/zero values, reference and wide fallbacks, encoding failure
before writes, decoder avoidance, schema identity and rooted conversion.
Separate terminal presence and conditional full object contracts preserve
zero-width identity. External wire payload/reference handling is unchanged.
The [113736 screen](../../archive/benchmarks/reports/bench-2026-10-17-113736-comparison.md) passes independent
review: all 306 scalar samples equal all three accepted trials after excluding
the trial number; all 18,360 operation and 120 population memory rows tie.
Exact source, two Wasms, native 57, unchanged runtime/harness and cleanup match.
This does not measure derived-record performance. Fresh actual conversions
pass in the final lifecycle campaign below.

**NodeStore.** Patch `a18e4ebf…068b3f` is semantically sound: namespace checking
precedes Map edit, missing keys do not call the callback, callback errors precede
writes and existing leaf rewrite owns reference publication/trapping. Its source
tradeoff is concrete but is not phase attribution: `NodeStore<u64>` replaces two
packed get/put paths with generic materialized-leaf edit. The screen rejects it.

## Actual-IC fixture release

Dedicated two-Wasm readiness `bbd78934…7f314f`, patch `b4619c7a…c8e99`, passes
source review of 32 inputs, seventeen fixture files and thirty historical pins.
The root is unchanged. It exercises zero singleton, unequal-key full-hash
promotion, 65th group, post-scope trap/retry, populated KEEP, collapse/refill and
exact reference-clear survivors. Independent geometry confirms eight survivors
and 79 reference occurrences. The selected-32 successor readiness
`49c7dc59…8c7a0e`, patch `26270f98…885f92`, corrects the trap boundary: commit
32 groups, promote a same-hash collision, then add group 33 inside the trapped
call (34 total entries). Exact rollback, retry, KEEP, collapse and refill oracles
remain; the separate reference-clear trace is unchanged. Its six-file delta and
all source hashes pass independent review. Final execution passes below.

## Final composition release

The [composition](../../archive/artifacts/2026-10-17-round7/combined/composition.json),
`98e5ffda…23bde`, passes exact in-memory reconstruction of seven approved patches
from `cf3cede`. All eleven outputs match; the only overlap is Hash plus its
selected-mask cleanup. The [qualification source](../../archive/artifacts/2026-10-17-round7/qualification/source.json),
`c9f0bf37…39afb`, has 344 matching live/archive inputs. Every other frozen input
is baseline-identical except the explicit freeze helper. Rejected Node/geometry
variants and optional diagnostics are absent. The sole source archive is
`75586363…64bf9`. The committed baseline already includes native-test
`tree_access.rs` hash `952449f0…`; its difference from the older measured archive
is the explicit round-6 successor in the baseline pin, not an unlisted round-7
edit. The post-qualification wording patch `1f5d8735…0b29` changes only a sequence
comment and the emitted historical partition-probe description. Exact before/after
hashes and both replacements pass review; frozen measured inputs remain unchanged.


## Final measured acceptance

The [full comparison](../../archive/artifacts/2026-10-17-round7/combined/comparison/summary.json),
`01ba00cb…ee7c4`, passes independent recomputation of all 8,820 samples and 2,940
cases. Three trials repeat exactly. Body counts are 2,011 improvements, 793 ties
and 136 regressions; inner counts are 1,993/793/154. All 154 body-or-inner
residuals, including eighteen inner-only losses, are retained. Checks cover 424
frozen inputs, 26 Wasms/compiler closures, 153 evidence paths, 78 compressed
shards, unchanged requests/harness/runtime and completed owned cleanup. Eight
unordered Hash prefix outputs validly differ under the unchanged membership,
cardinality and value oracles.

Operation memory has 167,348 ties, 7,786 decreases, 2,562 increases and 324
unavailable rows; population has 1,504/60/20/6. All changes concern HashMap/HashSet.
At 100k entries, Hash allocated bytes fall from 28,651,264 to 6,316,032 per
placement; at 10k they rise from 2,326,272 to 2,871,296. The largest body loss is
stable 10k HashSet insert32, +550,606 instructions (+12.7621%). Small stable Hash
miss batches and small RTree removals also regress. Sequence one-item overhead
comes from the separate companion above. Committed memory is not temporary
allocation traffic or peak capacity; standalone gains are not additive. These
are accepted workload tradeoffs, not a universal speed claim or matched Map-versus-
Hash algorithm ranking.

## Final correctness and provenance

The [existing lifecycle qualification](../../archive/artifacts/2026-10-17-round7/qualification/qualification.md)
passes independent verification of 344 live/archive inputs, 333 build-guard inputs,
51 live/archive artifacts and thirteen newly built Wasms. Twelve build steps and
both actual host runners exit zero; report hashes, 68 read-only runtime inputs,
server shutdown and removed temporary directories agree. Execution `a071fd55…46fc71`
and provenance `ee453fe9…17851` remain frozen. Native counts are 1,234 overlapping
executions (769 + 4 + 167 + 294), with three existing ignored documentation tests;
format and all static/source/Wasm contracts pass. The reported 4,103,450,701-
instruction install spans three rounds and restores both complete backing images
on late failure. Same-geometry lookup is 947,991 instructions with and without
8,192 retirements.

The [new twelve-Wasm campaign](../../archive/artifacts/2026-10-17-round7/new-collection-qualification/qualification.md)
and [two-Wasm boundary campaign](../../archive/artifacts/2026-10-17-round7/clear-qualification/qualification.md)
pass separate independent source, compiler, archive, runtime and cleanup review.
All twelve execution cases pass. Fresh current-format Hash and Radix V1/V2
conversions exercise derived object widths 8→16, including Hash inline→external.
The corrected 32-group late split, collision promotion, exact partial clear,
reference multiplicities, rollback/retry and populated KEEP all pass. Final
active private slots/bytes and retired resources are zero; 84 KiB remains reserved
for reuse. Evidence distinguishes full stable-image equality from logical retained
checks and does not claim migration from abandoned prototype formats.

No correctness, authority, provenance or qualification blocker remains.
