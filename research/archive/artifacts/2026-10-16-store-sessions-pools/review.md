# Independent benchmark review: shared access and allocation work

16 October 2026. This audit is read-only apart from this document. It does not
build artifacts or alter benchmark inputs, production sources or prior evidence.

## Status

**Accepted-affinity final evidence, tables and published report pass independent
review.** The [published report](../../../bench-2026-10-16-193017.md) is byte-for-byte
identical to the reviewed final draft, SHA-256
`f94a13c6f07e9a8574af373cac2c479c2996b2d1ba58f93d97a2119a66d9ace8`.
All 12 report links and the benchmark README pointer resolve, and all 359 final
source hashes still match after publication. Unless
identified as accepted-affinity, the older measurements
below describe the frozen pre-affinity candidate in this artifact directory.
The candidate's
focused Map, collections, matched Map/Queue, mixed-record and mutation-gate
cohorts pass, as does actual IC qualification. Material performance regressions
remain and must accompany the improvements. Exploratory distributions do not
substitute for repeated final cohort measurements.

The pre-affinity narrative draft's headline ratios, observation totals, collection
regression counts, memory interpretation and qualification claims were checked
against its evidence. The coordinator subsequently selected the bounded
sequence-affinity refinement. Its independent source freeze, qualification and
measurements belong in `accepted-affinity/` and now pass the final audit. Earlier
raw evidence remains immutable. Map and mixed-record measurements are reused
only after the rebuilt final artifacts were verified byte-identical.

### Accepted-affinity source preflight

The new `accepted-affinity/final-source.json` freezes 359 inputs, including all
three embedded README files. Every archive member and live input matches its
recorded hash. Relative to the pre-affinity primary snapshot, it adds those
READMEs and a boundary-profile test; changes are confined to production
`sequence.rs`, five existing tests and the source-manifest generator. Timed
application, service and runner code is unchanged. The new manifest SHA-256 is
`8e22a70205375fd43f1bd5d0882d2cd04ad05f4892bf57519f0bb260e55d0ab1`;
the archive SHA-256 is
`fc78da439bcbe45a74b54ca8273325c8167c3218f0c35d9384021e3e580cb8fb`.
The actual compiler dependency archive contains ten pinned dep-info files; its
reviewed parser verifies that all 116 local compiler dependencies are covered by
the primary snapshot. Final source hashes still match after build and execution.

### Accepted-affinity final evidence

| Evidence | Independently verified result | SHA-256 |
|---|---|---|
| Collections | 846 observations, 282 complete three-trial groups; 16 installed Wasms and exact runner. | `26e36ad209c5581a674228a8784391dc76c63d5f74765299de1969821f1a0070` |
| Matched Map/Queue | 432 observations, 144 complete groups; all 144 mo:fast control observations exactly match the fresh baseline. | `0ab4bbb6b14e95f6f27f4a0e9ef7d599b988162c70db960fc16dd6ae7aa9cee7` |
| Expanded mutation gates | 180 calls: six variants, ten shared logical cases and three trials; all 60 summaries and 18 discovery traces. | `c818b8eb66a356d708f32e451dcb3072f9c06d63e32b82f5307a20e2de7f85f6` |
| Read positions | Fresh 192 calls across three phases, 12 installations and 21 matching source/artifact guards. | `ee8cb2da14cbadd01e4eaaef96751354fba0cdc9ca51d3ca9373f5940e95253c` |
| Qualification provenance | 253 source/tool/harness inputs, 243 build inputs, all 13 freshly built Wasms, exact archived runners and pinned PocketIC. | `daf86d993087400c98eaa013a391b6c7c8f9fa280b9a9cdca883d32cf959ca14` |

The two rebuilt Map binaries and two rebuilt mixed-record binaries are exactly
identical to the previously executed artifacts. `accepted-affinity/reuse-proof.json`
binds the unchanged original 552-call Map and 36-call/six-lifecycle mixed-record
evidence to the new build guards. Original embedded provenance is preserved;
reuse is not described as fresh execution. All 71 main build input hashes and
23 mixed-record input hashes verify, along with identical staged app sources.

All 622 core comparison/CSV rows are independently covered. All 20 expanded
baseline/accepted gate comparisons, 64 paired read positions and four
distributions recompute exactly. The report's tables reproduce those data,
including the six same-cohort mo:fast/RSX empty-to-populated capacity rows.
Capacity includes reservation and runtime; zero growth does not mean zero
stored data. The report correctly counts 3,852 baseline/accepted observations,
with 60 intermediate gate controls and the 192-call diagnostic stated separately.

Qualification passes 550 workspace, 278 no-derive and four Shop V1 native
executions: 832 overlapping executions, zero failures and three ignored
doctests. The 75/4 static negative/positive and 3/1 Wasm controls pass. Actual
PocketIC qualification covers app upgrades, 64 callback-trap cycles, pooled and
mixed-record rollback, large graphs/backlogs and sparse addresses. The tested
conversion uses 4,104,926,853 instructions over three DTS rounds with queued-call
and late-failure rollback checks. Eight app Wasms happen to match the preceding
phase; Workflow's two versions and all three memory-demo Wasms changed. Every
one of the 13 final artifacts was built and executed.

The expanded gates observe accepted fresh slab backing at offset 144, length
400 to 401, adding 4,096 physical allocated bytes in both placements. Discovery
uses 512 Map inserts, 512 sequence pushes and 128 pops per binary; the 2,048-push
ceiling is not reached. Every variant runs the same ten-case union. All measured
IC capacity deltas remain zero, so actual IC memory growth is still unmeasured.

The accepted native 40-row cohort and bounded six-profile experiment also pass
source, executable and arithmetic review. Ordered diagnostics cover exactly
7/8/15/16-byte objects and fixed/variable-inline 64-byte values. Excluded
7/16/wide profiles restore compact allocation and ordered requests exactly.
Eligible 8/15 profiles increase index-only 4 KiB region spread from 3 to 30;
complete-body 4 KiB unions rise from 37 to 61/64. External 1024-byte values are
covered by source/native sequence tests, not these ordered diagnostics.

Final performance claims preserve the tradeoffs. There are 89 improved and 193
regressed standard collection cases; 46 exceed +0.5%. Large sequence allocation
falls 42.27%, but small sequence allocation grows 8.14%. Drained queue reuse
regresses 80.57% retained and 44.39% stable; selected single pops regress about
42%. Positional read regressions remain visible even where mean instructions
improve. Actual u64 IC measurements motivate the bounded policy; neither native
region counts nor this workload establish universally better locality.

### Earlier candidate and baseline

The frozen baseline contains 634 source/configuration/documentation files. Every
archived and extracted file matches its manifest, with exactly the same member
set. All 818 previously qualified
evidence files referenced by `baseline/qualified-evidence.json` matched their
recorded hashes at preflight. Those existing artifacts must remain immutable.

Source preflight confirms that the corrected Map service, endpoint, search
protocol and Motoko comparator are byte-identical to the captured baseline.
The focused runner changes only evidence-directory selection and overwrite
protection. Checksum work remains before both end counters, and the independent
expected-result checks remain intact. The ordinary cursor API and measured
application trace do not change when admission reuse and bounded payload fetch
are implemented underneath them. Final compiled-artifact inspection confirms
that the observable checksum work remains inside both counter intervals.

The mixed-record source preflight also passes workload equivalence: the record
contains an 8192-byte payload beside scalar fields and duplicated opaque child
handles. Scalar reads contribute to the timed returned checksum; writes use the
ordinary generated setters. Child replacement alternates existing pinned
children, with construction outside timing. The runner checks every payload
byte, all visible child markers, scalar/sentinel state and resource counts after
each restored call. Separate untimed checks remove duplicate attachment edges
and verify that only the final detach retires the old child.

The mutation-gate source uses the union of observed baseline/final gate prefixes,
replayed on every variant. Map insertion starts from 100,000 sequential entries
plus the explicitly recorded prefix; it must not be described as exactly 100,000
for nonzero prefixes or substituted for the focused shuffled-key fixture.
Sequence checks compare every value with a host `VecDeque`. Net live allocation
and logical high-water observations select cases without claiming structural
split detection or allocator traffic. Final measured deltas must confirm the
selected observations. Provenance/overwrite guard additions were requested for
both new runners before their source freeze.

## Completed baseline checks

The new mixed-record baseline passed independent evidence checks: 36 measured
calls in 12 complete three-trial groups, six separate duplicate-edge lifecycle
checks, all recorded visible fields/payload hashes/checksums/resource counts,
and the staged app, runner and Wasm hashes. All repeated body and inner counters
are identical. Its raw result SHA-256 is
`f775f84a695ed04e7ee735d8bd1ae48955683e28332768c63ea5a264ac6b3887`.
The candidate cohort and before/after comparison remain pending.

Fresh baseline runs also pass the following independent checks. These are new
executions of the captured baseline, not substituted historical numbers; their
rebuilt RSX Wasms differ in identity from the earlier qualified archives.

| Cohort | Verified evidence | Raw SHA-256 |
|---|---|---|
| Focused Map | 552 calls, 184 complete groups, 15 installs; reconstructed key trace, all 252 search payloads/checksums, summary/distribution arithmetic, source/input/Wasm/runner hashes. | `c2ef5b23898f204d782d854822ea7a005717d0f75dca6f5ae675839b07ed1759` |
| Collections | 846 observations, 282 complete groups; source/Wasm/runner hashes, cardinalities, operation units and counter ordering. | `59e24d9d55b609f912e0dfdf0a498b563ed855e487dd014072f6a0a0b65c15aa` |
| Matched Map/Queue | 432 observations, 144 complete groups; six Wasms, runner/build/source hashes, construction chunk sums and operation denominators. | `244c509f0a4ef9c7f51b820de6cb7be7477d2729893051eb9c54d8438d36c5b7` |

Every baseline group has exactly trials 1, 2 and 3 with identical body and inner
instruction counts. Collection and matched-runner query checks validate full
payloads during execution, but their raw JSON generally records the verification
outcome rather than every returned payload; this audit also reviews that exact
executed runner code. Focused Map search payloads are serialized and were
independently reconstructed from the deterministic trace.

## Exploratory diagnostics

The candidate Map pilot has 184 one-trial observations and is not the accepted
final repeated cohort. Independent compiled-Wasm inspection confirms actual
checksum arithmetic before both end counters in its two RSX artifacts and the
Motoko comparator. This inspection applies only to byte-identical final Wasms.

The additional sequence point-read diagnostic passed all 128 single-call
observations across eight installs, 17 unchanged input guards, matched per-index
Candid request hashes, expected outputs/state and eight distribution summaries.
Its raw SHA-256 is
`1b2ca7d4a2df6275871f7f75c88560d40895fcec616f698fa2eda81d93dd4215`.
It uses archived baseline/pilot Wasms with one trial per selected index, so its
across-position medians are exploratory distributions, not repeat-trial noise
estimates or final release qualification. Significant regressions at individual
positions remain material even when an aggregate median changes little. Roughly
80,000-instruction steps suggest placement sensitivity; attributing those steps
to specific IC page charging requires additional evidence. Snapshot restoration
does not establish physical coldness.

The same 128-call read diagnostic was rerun with the active-slab-fix Wasms. All
128 body and inner counts, per-index requests and outputs remain identical;
17 input guards and the changed candidate Wasm identities were checked. The
active result SHA-256 is
`07607aa5f5f4cd90559e1a01402ee74fe590c7ac36dee1431e1097b6bdb15f0c`.
The mutation-locality fix therefore does not remove these read-placement
tradeoffs.

An independent native diagnostic reader recomputed all 40 before/after rows and
60 region traces (20 cases across baseline, pre-active and final). All 50 final
source hashes match before/after and the region probe. All eight exact final
Deque/Log remove32 cases touch no additional 64 KiB write regions beyond scope
entry. All 12 pre-active/final single-read traces remain byte-identical. These
results qualify native requested traffic and address-region unions, not actual
IC page faults or charged-page counts. The diagnostic README now correctly
identifies the refreshed final evidence and the 1,500-byte rollover result;
its earlier intermediate 1,516-byte value is explicitly historical. No
source/evidence blocker was found.

## Pre-affinity qualification evidence

The final focused Map cohort passes: 552 calls, 184 complete three-trial groups
and 15 installs. All 257 source entries match the before-build, after-build,
after-run and embedded manifests and their source archive; all 76 frozen inputs,
five Wasms and executed runner match. Every baseline/final case has the same
request, key/rank, returned payload, checksum and examined/returned counts. All
case summaries, 15 point distributions and memory deltas recompute exactly, with
identical repeated counters. Raw result SHA-256:
`dde23dc7aa0ba2f88a8d6d954d2c0b420a0dba6f0ab1dcece5e8d5a4bf2af801`.
Its RSX/Motoko Wasms are byte-identical to those inspected for compiled checksum
ordering, so that inspection applies to the final run.

The final mixed-record cohort also passes all 36 calls, 12 complete three-trial
groups and six separate lifecycle checks. Its application source and executed
runner are identical to the baseline; staged source, manifest, Wasm and runner
hashes agree. Every logical state, payload digest, child marker and checksum
matches the expected baseline workload, with identical repeated counters. Raw
result SHA-256:
`e5814e3d0434fb1a6754b28a506ac1884c76c71483939f789627bc8537dd3605`.

Actual IC qualification independently passes for the accepted source:

- All 249 qualification inputs match their archive, live code and the matching
  entries in the corrected 355-file final snapshot. Both artifact build manifests
  match before/after, including all 239 build inputs.
- All 13 Wasms match executed reports and archived artifacts. Logged executable
  paths, archived app/IC runner hashes and frozen harness hashes agree.
- Native logs contain 830 passing executions, zero failures and three ignored
  documentation tests. Static contracts cover 75 negative/four positive cases;
  Wasm contracts cover three negative/one positive case.
- The app report supports four application upgrades and the async report covers
  64 callback-trap cleanup cycles plus lifetime/upgrade rejection paths. The
  strengthened memory fixture asserts complete logical results, retained/stable
  exposed backing restoration after the late trap and post-upgrade mutations.
- DTS records 4,104,926,853 instructions over three rounds, a queued update using
  V2, old-snapshot query behavior and late-failure restoration of saved backing
  images and the old executable. This does not establish full-message benchmark
  accounting or a fully populated multi-GiB heap.

The execution-provenance SHA-256 is
`1a692d08631485341fad2bf480e542684de760397edf1145fae7098f512aa3d2`.
Two **generated outputs** in the broader 357-file snapshot are subsequently
overwritten by the successful qualification: `ver1/tests/apps/report.json` and
`ver1/tests/ic/measurements.json`. Their new hashes match the accepted reports;
they are outside the 249 frozen inputs. This is output replacement, not code
drift, and does not support saying every one of the 357 live files is unchanged.
The coordinator preserved that original snapshot, archive and discrepancy record
under `final-source-output-inclusion/`, then excluded exactly those two outputs
from the source-only manifest. Independent verification confirms the resulting
355-file manifest is exactly the old manifest minus those paths, with every
remaining digest unchanged and matching both archive and live input. All 249
qualification inputs remain covered. No production source or Wasm changed to
make this bookkeeping correction.

Source replay also needs `final-source-docs.tar.gz`: the primary extension-based
filter omitted three crate README files referenced by `#![doc = include_str!]`.
The supplement contains exactly those three files. Independent checks match
each file to the frozen baseline manifest and archive, and to live final source;
its manifest pins the unchanged primary manifest. The supplemental manifest's
SHA-256 is `003af2909ba403fc036c2271acb131adca08f745273afdc854d50b58a85fff7d`;
its archive hash is
`8a2eae7a62b0d45c43131c80839c486d62dc2c2e75a07687d9c1d5ed744d065e`.
The evidence index now instructs replaying both archives. This closes a source
packaging omission; the 355-file primary manifest alone was not a complete
compilable SDK source tree.

The final broad collection and matched cohorts also pass an independent reader:

| Final cohort | Verified evidence | Raw SHA-256 |
|---|---|---|
| Collections | 846 observations, 282 complete three-trial groups; 16 Wasms and exact runner in the 60-file artifact archive; source/units/memory checks. | `69668e5e76a41da0e69c1a970c51a92e21d15bce573f41357c4cd2090cb0bc90` |
| Matched Map/Queue | 432 observations, 144 complete three-trial groups; six Wasms/runner/source pins; all 144 mo:fast observations exactly equal their fresh baseline. | `e75dc351c0b56f313ca107dc8d0539e84a9325edd626385615df761358c6132e` |
| Mutation gates | 96 individual calls, 32 complete groups, eight shared logical cases; four Wasms, 243 baseline/251 final source guards and 19 artifact guards per phase. | `4eb09119135a29a8d690d230d3eba77163d66191d614f14d1cf29bf36fb79d2f` |

All 622 core comparison rows and CSV entries match independent calculations of
body/inner medians, ranges, percentages, operation units and recorded memory.
The generated tables match the reviewed renderer. All 16 mutation comparison
rows and four position distributions were recomputed, including each of the 64
paired index changes. The diagnostic Deque Wasms match the accepted final
collection binaries. Build observations aggregate multiple update calls; these
counts must not be presented as a total number of IC messages.

Mutation fixtures have identical Rust source on both sides. All 12 discovery
walks contain 128 contiguous verified logical transitions; every measured case
has the correct starting/ending cardinality, returned values and actual net
allocation changes. Six cases come from the union of discovered prefixes; two
are explicit drained-reuse and 32-rotation cases. The Map growth case adds 1,280
net allocated bytes. The bounded final sequence discovery finds only unchanged
net allocation, so this run does **not** time replenishment of an exhausted pool
slab or an IC memory-capacity growth worst case.

## Earlier performance qualifications

### Separate sequence-affinity experiment

The isolated experiment under `research/experiments/sequence-affinity/` does not
replace the accepted cohorts. Its 120 single-trial collection groups pass
source/artifact, denominator and arithmetic review against the qualified
candidate's three-trial medians. The 248 benchmark source inputs match before
and after execution; the only production difference is index allocation sizing
in `sequence.rs`, accompanied by five test changes. Its raw collection SHA-256
is `0567d288731baf9410402e14abd4203454c2064cdd45fe92c120a7debb63bb82`.
Ring's 100,000-entry overwrite regression largely disappears, but stable
100-entry single reads regress about 79.8% and stable 100,000-entry 32-read
batches about 10.65% relative to the qualified candidate. This is a placement
tradeoff, not a universal speedup.

The separate 192-call, three-phase read-position diagnostic also passes all 21
source/artifact guards, exact matched requests, returned-value checks and
independent summaries. Its raw SHA-256 is
`733e078120df116d2e9d116dc08bb2edfd67e2bb1dc5a2e14d56b36a05f4eee6`.
Across 16 sampled indices, affinity changes the qualified candidate's mean
body counts by 0% retained/10k, -2.08% retained/100k, -12.47% stable/10k and
-3.43% stable/100k. At 100k, each placement has two sampled reads saving 80,000
instructions and one costing 80,000 more. One trial per position establishes
these observations, not repeated-trial variability or universal locality gains.

The expanded mutation experiment passes 180 calls: six variants execute the
same ten-case union, with three identical-counter trials per case. Eighteen
discovery walks verify 512 insert/push transitions and 128 pop transitions per
variant. Its raw SHA-256 is
`8bc9d0216a8b26140b9e4ee79f6114b5a11d48d92135c171dbf97818cf50e067`.
The qualified current implementation now has a measured fresh 4,096-byte slab
allocation at sequence offset 176, changing length 432 to 433, in both
placements. Affinity reaches its own growth event at offset 144, length 400 to
401. Comparisons must use the same logical offset from the union; comparing
each implementation's different growth position is not a matched-workload
speedup. All 180 measured Wasm/stable capacity deltas are zero. This supplement
closes the earlier missing timed slab-backing allocation, while leaving actual
IC memory-capacity growth unmeasured. Canonical app/protocol sources are
identical and all runner, input, source and executed-Wasm guards pass.

### Qualified implementation

The evidence supports faster Map traversal, mixed-record access and some
sequence operations, with lower large-sequence backing space. It does not
support a universal performance improvement:

- Some stable sequence single reads at 10k cost about 80% more, and retained
  sequence single reads at 100k about 31% more. The position diagnostic exposes
  both regressions and improvements; a favorable median cannot erase them.
- HistoryRing overwrite at 100k regresses 24.83% retained and 22.36% stable.
  RTree point-read batches at 100k regress 3.32% and 3.25% respectively.
- The selected drained-reuse operation regresses 82.24% retained and 45.26%
  stable; selected single pops regress about 42%. Net-zero backing allocation
  does not imply a cheaper operation.
- Queue construction at 100k improves only about 3.1–3.2%. Sequence allocated
  bytes fall from 1,673,216 to 966,144 at 100k, but rise from 22,016 to 28,160
  at 100 entries. Backing capacity and logical slot counts are different metrics.
- Sixty collection groups and 15 matched groups exceed the report's 0.5% body
  regression threshold. The complete CSV preserves smaller changes and inner
  intervals as well.

## Interpretation requirements

- Compare identical application traces against baseline and final Store sources.
  New targeted harnesses must have identical source and requests on both sides;
  only their intended Store dependency changes. Record any different fixture or
  workload separately instead of substituting historical absolute numbers.
- Preserve the corrected Map consumed-result workload: returned entry keys and
  values, or keys alone, contribute to an observable checksum before the inner
  and body end counters. Returning Motoko tuple references and checking them
  after the call is not equivalent timed payload consumption.
- Restore the same populated 100,000-entry snapshot before every focused Map
  point or search call. Keep construction, single insertion, replacement, exact
  lookup, bounded iteration and ascending predicate search distinct.
- Deliberately qualify split, allocation, reuse and growth cases instead of
  labeling an ordinary insertion as a structural worst case. State how the
  selected boundary was observed and how each resulting state was checked.
- Use actual examined or returned counts. Partial and empty stream pages cannot
  share a full-page denominator. Byte-sized Cell/Blob workloads cannot be called
  entry workloads. Net block/capacity changes are not cumulative allocator
  traffic, physical resident pages or transient allocation peaks.
- Counter results describe source-level method-body and inner-operation
  intervals. They do not include all Candid, entry, reply, GC or post-return work
  and are not whole-message IC instruction billing or latency. A restored
  snapshot without explicit warmup does not establish physical disk coldness.
- Fresh PocketIC 16 comparisons remain distinct from imported historical
  measurements. RSX and Motoko use wasm64; reused upstream stable-structures
  controls use wasm32. Missing comparator endpoints or metrics remain missing,
  not zero or a claim that the underlying library lacks that capability.
- Match final source manifests before/after build and execution, archive source
  inputs and exact executables, verify installed module hashes, pin PocketIC and
  compiler/plugin inputs, and reject stale runner paths or build manifests.
  Independently recompute trial completeness, summaries and published ratios.

The earlier consumed-result correction and its accepted evidence are documented
in [the consumed Map review](../2026-10-16-map-100k-consumed/review.md). This audit
qualifies the measurements for the frozen candidate identified above, with its
reported regressions and coverage limits; it does not qualify unmeasured
experimental replacements.
