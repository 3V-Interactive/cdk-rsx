# Independent combined qualification review

Read-only main/artifact review; no SDK edits, builds or delegation. The selected
Hash fallback is `1c4f90a`, integrated as `4b76095`, with full SDK inventory
`08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215`
(361 shared inputs). Earlier source `53ddf74f…` contained the subsequently
rejected private Hash grouping writer. Evidence for these pins is kept separate.

Status: **pass within the explicit scopes below**. The selected-source behavior,
interfaces, old 11-family preservation and disjoint current API packet verify.
The prior full suites retain their historical source boundaries. This review
does not turn the evidence selection into a new canonical publication.

## Source and fallback

The [Hash review](hash-final-source-review.md) independently checks the four-file
fallback: the frozen source scan still returns located inline/external values,
while each target result now uses ordinary `put` immediately in original cursor
order. A no-op finish is correct because no target batch remains buffered.
Active-entry replay, publication-before-completed-cursor and completion
cardinality are preserved. The source is unique and the target fresh, so the
extra destination membership probe remains redundant. No specialized grouped
Hash loader remains; public arrays are sequential batch primitives. No source
correctness blocker was found. Its actual IC performance gate is separate.

## Selected old-catalog preservation

[audit_selected_old_scope.py](audit_selected_old_scope.py) directly compares the
22 non-Hash Wasms from the selected build with the **original** `003642` archive;
all bytes match. It independently checks the 445-file before/after source archive,
26 compiler dep-info records and selected SDK guard. This proof does not infer
identity across changed fixtures or from the earlier `53dd` rebuild.

The applicable selected scope is **11 families, 66 cohorts, 2,418 cases and 7,254
samples**, both placements, 100/10k/100k and three exact repeats. HashMap and
HashSet are excluded. The filtered raw comparison gives 34 lower / 2,220 equal /
164 higher body and inner cases. Its 8,832 message-step positions give 42 lower /
5,864 equal / 2,926 higher. Every positive aggregate and step CSV row is verified
from raw measurements. The maxima are the same as the historical full table
below because all positive rows are Map or Set.

All 97,584 available aggregate memory comparisons and 357,568 step-memory
comparisons are equal, with 216 and 1,072 unavailable respectively. No memory
increase is inferred away. The source/archive proof, filtered recount and 146
input hashes are in [selected-old-scope-independent-audit.json](evidence/selected-old-scope-independent-audit.json).
This is ordinary-operation preservation, not current-catalog completeness or
Hash performance qualification.

## Historical full old-catalog audit

The 26 final-old-catalog artifacts built on `53dd` are byte-for-byte identical
to the secured `003642` Wasms. This independent audit verifies actual bytes,
not just the lineage's booleans. It checks all 105 original artifact files,
445 frozen source archive entries and 26 compiler dep-info receipts. The 249
archived SDK inputs in the full guard match `53dd`; the additional frozen
`cdk-rsx/UPSTREAM.json` provenance file is checked separately. Before/after source
manifests match. The old benchmark fixture/runner/catalog inputs are unchanged.
The originals now reside in main's evidence directory, independently of the
disposable Map worktree.

The strict research-only comparison is complete for 2,940 cases / 8,820 samples:
13 families × two placements × three sizes (100, 10,000, 100,000) × three exact
trials. I rechecked all 78 worker hashes, exact cohort/key coverage, artifact
identities, metric/runtime controls, request contracts and repetitions. The only
request normalization is the existing documented opaque NodeStore ID handling.
Every raw positive aggregate and message-step row reproduces its published CSV.

| Scope | Lower | Equal | Higher | Largest percentage increase |
| --- | ---: | ---: | ---: | --- |
| Aggregate body | 34 | 2,742 | 164 | 0.00497944% |
| Aggregate inner | 34 | 2,742 | 164 | 0.00498896% |
| Message-step body | 42 | 7,666 | 2,926 | 0.00567371% |
| Message-step inner | 42 | 7,666 | 2,926 | 0.00571189% |

The largest absolute aggregate increase is 238,640 instructions; the largest
step increase is 6,252. These maxima need not occur in the same row as the
percentage maxima. The aggregate “below 0.005%” bound must not be extended to
every message step. No increase is normalized away.

All 118,464 available aggregate committed-memory comparisons are equal; 216
are unavailable. All 429,648 available step-memory comparisons are equal;
1,072 are unavailable. The audit also compares complete raw memory snapshots,
not only the flattened counted fields. These are committed message boundaries,
not transient heap, allocator traffic, peak allocation or replica tracking.

The old run's canonical publication remains **rejected** because its inventory
omitted the two new batch declarations. Research comparison and later byte
lineage do not turn it into a current canonical coverage pass. Its 78 recovery
journals are preserved failed-publication evidence. Separately, all worker
drivers were reaped and temporary directories removed; receipt servers were
stopped (11 gone, 67 briefly zombie). A later identity-aware `/proc` check found
all 78 server PIDs gone. No live server leak was observed.

[final-qualification-independent-audit.json](evidence/final-qualification-independent-audit.json)
records the independent recount and 354 exact input hashes. The auditer is
[audit_final_qualification.py](audit_final_qualification.py); it reads data and
artifact files only. It also confirms the recorded `53dd` native, memory, raw
and collection phases have exit zero, matching before/after source guards and
no remaining owned descendants. The native log recount is 1,388 executions in
262 suites, with three ignored tests. The earlier `7fc…` compilation failure
remains explicit and has zero test executions; it is superseded, not erased.
Those old-source phase passes do not automatically qualify the selected source.

## Expanded catalog and selected applicability

The properly published `005542` suite, measured on `53dd`, passes the frozen canonical readers:
3,072 cases / 9,216 samples, all 78 cohorts, 13 families, both placements,
all three sizes and three exactly repeated trials. The complete source archive,
compiler dep-info, actual artifacts, publication hashes, execution receipts and
worker cleanup checks pass. Its inventory contains **269 source declarations
and 283 catalog method classifications**; both new batch methods are covered.
These numbers are not a fractional “269 of 283 covered” statement.

The authoritative raw gzip SHA256 is
`34d727b11c86b7711577833028c1db1e5d8c15efa7205bd9ada0e59e0fc00fc9`.
The independent result and 153 checked input hashes are in
[expanded-canonical-independent-audit.json](evidence/expanded-canonical-independent-audit.json),
reproduced by [audit_expanded_canonical.py](audit_expanded_canonical.py).
Disposable frozen-reader source scans are redirected to this lane; main is
read-only. No worker recovery journal remains in the completed expanded run.

This is absolute current-catalog qualification. Its changed fixture/catalog and
runner are not a source-identical matched comparison with `225442`; intersecting
the operation labels would not fix that difference. Old-catalog preservation,
new API coverage, isolated migration performance and selected-source artifact
lineage therefore retain distinct scopes.

The selected expanded-build lineage reports **22 equal and four changed Wasms**.
The four changed artifacts are HashMap/HashSet in both placements; their old
`005542` measurements cannot qualify the selected source. The fresh selected
`011218` run passes the frozen readers: **654 cases / 1,962 samples / 12 cohorts**,
both placements, all three sizes and exact three-trial repetitions. Both new
batch methods are covered, and its four actual Wasms match the selected build.
There is no claim of a final 26/26 identity proof against the older full run.

[audit_selected_performance.py](audit_selected_performance.py) independently
reproduces all **3,072 rows** in the parent's selected summary from the disjoint
raw cohorts: 2,418 inherited non-Hash cases and 654 fresh Hash cases. Units,
method classifications, body/inner metrics, messages, min/max and trials match.
Every performance-packet reference hash and all 26 selected artifact identities
verify. Its result is [selected-performance-independent-audit.json](evidence/selected-performance-independent-audit.json).
The result is complete selected-source API coverage over 78 cohorts / 9,216
samples, not a new matched thirteen-family baseline comparison.

## Selected behavior and public interfaces

[audit_selected_phases.py](audit_selected_phases.py) verifies all 361 current
selected SDK inputs and all five completed phases: native, memory, raw lifecycle,
independent collections and apps. Receipts, scripts, complete logs, matching
before/after guards and process cleanup agree. Native recount is **1,388 Rust
executions in 262 suites**, zero failures and three ignored tests. All ten
independent collection workers completed with drivers reaped, servers stopped
and owned temporary state removed.

The canonical artifact inventory and all fourteen actual application Wasms match
their behavior reports. Every published `.did` is byte-identical to the frozen
same-app interface in `final-format10`: ten canonical and four standalone files.
The standalone report's different 399-file source guard is verified to contain
all 361 selected SDK inputs unchanged, with its additional fixture inputs. The
exact fourteen hashes and all audit inputs are in
[selected-phases-independent-audit.json](evidence/selected-phases-independent-audit.json).
The final qualification packet's thirty actual correctness Wasms and all phase
reference hashes also verify.
These are selected-source correctness/interface checks, not performance samples.

## Isolated Hash performance

The [Hash source/report review](hash-final-source-review.md#final-isolated-ic-report-cross-check)
and independent raw audit verify the selected isolated `1c4f90a` component's 480
rows. All 120 binding prefixes are lower, all 2,352 reads and 4,080 committed
memory comparisons equal. Numeric Set mutations retain a six-instruction cost;
public reference batches increase by at most 0.0390178%, and reference builds
by at most 0.0351979%. These residuals remain accepted measurements.

Complete management-install charges are **110 lower and ten higher**, including
a 125.451% increase. Cache/checkpoint telemetry is unavailable. Source-backed
full/reduced compilation charging is a possible contributor, not an attributed
per-sample cause or a normalization. Binding prefixes exclude compilation and
the lifecycle tail. Set migration is adoption, not a rebuilt HashSet speedup.
The component's matched baseline/fixture gate is separate from integrated old
11-family preservation and expanded current API coverage.

The separate cold control adds twelve fresh processes/servers for retained
Set10k and fixed100k, baseline/candidate and three trials. Its client addition
leaves the typed measurement helpers and original 480-row receipt unchanged.
It measures a first V2 installation without a prior target installation or
snapshot restore. The report preserves the scope: those profiles cost 0.76%
and 11.11% fewer complete cycles respectively, while internal cache/checkpoint
state remains unobserved and individual original outliers remain unattributed.
The original full-gate runner is preserved losslessly as
[hash-full-runner.rs.gz](evidence/hash-full-runner.rs.gz), decoded SHA256
`2cc59b7f381c62e8603cbe7c4a777a83c8304668ed31b2b2424e69d1caac7e83`.

## Cleanup and reproduction

The old raw-worker readers fall back to the committed deterministic shard
archive and verify both compressed and decoded hashes. The old recovery
journals remain failed-publication evidence, not a worker/server cleanup error.
The review adds research scripts and evidence only; SDK bytes are unchanged.
Ignored caches, reconstructed trace SDKs and duplicate uncompressed native logs
are disposable. The trace wrapper, exact source patches, compressed trace data,
native/IC receipts and selected audit outputs are versioned. No unique evidence
depends on keeping this lane's worktree or target directory.
