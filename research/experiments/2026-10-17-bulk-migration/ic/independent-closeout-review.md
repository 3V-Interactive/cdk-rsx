# Independent IC closeout review

The Map/allocator migration and ordered-authoring gates pass with the explicit
small costs in their reports. The material Hash private-grouped regression is
rejected. Selected SDK inventory08c42ef5 uses ordinary Hash target insertion;
its separate full gate removes the earlier read penalty. Its fresh four Map
upgrade/failure Wasms are byte-identical to measured53ddf74 artifacts, with
[explicit lineage](evidence/selected-map-artifact-lineage.json). The Map results
apply through those actual bytes, not a silent source-label replacement.

## Old normal-operation catalog: exact artifact lineage

The [independent audit](evidence/final-old-catalog-independent-audit.json) reads
all 26 actual Wasms in the prior measured archive and the parent's fresh serial
build. Each pair has exactly the same SHA-256 and size, matching the
[parent lineage](../../../archive/artifacts/2026-10-18-bulk-migration/final-old-catalog-build-serial/lineage.json).
The fresh serial build pins SDK inventory
`53ddf74fc172661a194002faec58abf423ea2a161273e4f61aaec06cbfa09e4f`.
This makes the old-catalog measurements applicable to those final-source
artifacts without inventing another measurement run.

The original 003642 canonical publication failed because its API coverage omitted
two new declarations. That failure remains a failure. The separately reviewed
old subset covers all 2,940 old cases / 8,820 samples; it does not cover the new
HashMap/HashSet extend_batch methods. The expanded canonical suite is separate.

Independent CSV arithmetic/hash checks confirm 2,742 equal, 34 lower and 164
higher whole-case body and inner counters. Every higher case is Map or Set.
The largest whole-case relative increase is 0.00497944% (22,384 instructions on
retained Set retain-even at 10k). Largest absolute increase is 238,640 on a
5,884,060,832-instruction retained Map retain-all at 100k (+0.00405570%).
Of the 2,926 individually listed higher message steps, maximum relative increase
is 0.00567371% body / 0.00571189% inner; maximum absolute is 6,252 instructions
in a single 100k Map construction step. The peer summary also records 7,666 equal
and 42 lower steps, totaling 10,634. Whole and inner deltas agree exactly in all
audited rows.

Those costs are negligible at the measured intervals, and explicitly nonzero.
They are not the 80k/160k footprint regressions seen in rejected policies.
No metering cost is subtracted. Hash-checked tables contain zero memory-change
rows; the peer reports all 118,464 whole-case and 429,648 step comparisons equal,
with unavailable values separately retained. This review independently verifies
the tabulated arithmetic and exact artifact lineage, rather than rerunning IC.

## Hash private grouped policy: material rejection witness

Read-only inspection of the Hash lane's running full-private CSV confirms three
identical fresh trials of retained reference-valued 100-entry miss costs:
query 179,915 → 259,915 (+80,000, +44.4654%), and update-executed read
179,821 → 259,821 (+44.4887%). Reference-valued 10k duplicate batch4 adds 79,930
instructions (+5.6821%) in all three trials. The Hash lane owns the complete
raw/source/artifact archive and final partial-run disposition.

The pinned replica's retained page accounting makes 80k-shaped differences
plausible tracking events. It does not make these calls equally fast, or provide
a complete footprint attribution. This policy should be rejected despite faster
migration prefixes. It is distinct from the negligible old-catalog costs above.

## Limits and current documentation

Read-only kernel Section11.4 correctly distinguishes committed query snapshots,
whole-install rollback, DTS continuation, finite 4 KiB stable accessed/dirty
budgets with writes also accessed, retained tracking regions, and 64 KiB Wasm
growth. It preserves source/target overlap and excludes consuming research from
the SDK. Explicit staged progress/recovery remains a separate contract.

The central report now limits the native persistent trace to a changed footprint
consistent with some metering-sized residuals. No full heap/stack or replica peak
is claimed. [Final combined measurements](final-combined-gate.md) distinguish
startup prefix, complete charged-cycle interval, committed extent and allocated
bytes; default configuration is tested separately. No production-boundary or
200 GB rewrite qualification is claimed. Current selection/complete-qualification
status must follow the selected source and its expanded canonical receipt. The
53ddf74 expanded canonical run and selected-byte inheritance are separate from
the original003642 API-coverage failure.


## Selected Hash full gate and raw charged-cycle limits

Read-only recounting of the complete Hash ordinary-target receipt confirms
480 variant/path rows (120 source cohorts), 2,352 equal query/update-read
comparisons, 4,080 equal available memory comparisons and 120 lower startup
prefixes. This is distinct from the rejected grouped-policy witnesses above.
Complete charged cycles are 110 lower and ten higher; the largest increase is
+125.451%. [Compilation-charge review](compilation-charge-review.md) records a
source-backed possible explanation involving full/reduced compilation handling
and checkpoint metadata. No per-outlier cache telemetry establishes causation,
so no charge is subtracted and no universal complete-cycle gain is claimed.
The Hash lane owns tiny batch/write residuals and their accepted disposition.

[Body-counter review](body-counter-metering-review.md) confirms that the pinned
tracker updates the live counter at faults in heap and native stable memory.
Those charges are visible inside our performance-counter scopes. Stable hard
limits still use their separate 4 KiB bytemaps; costs track 64 KiB fault regions.
This establishes metric visibility, not each native footprint's full attribution.

## Final selected current-API scope

The [final independent audit](evidence/selected-performance-independent-audit.json)
reproduces all 3,072 selected summary rows from their exact source rows: 2,418
non-Hash cases from `005542` and 654 Hash cases from `011218`. The selected case
keys are unique and disjoint; their 9,216 source samples provide three exact
instruction repeats per case across all 78 cohorts. No new combined execution
or canonical publication is implied.

The audit directly reads all 26 selected Wasms. The 22 non-Hash artifacts are
byte-identical to `005542`; the four changed Hash artifacts are byte-identical
to the fresh `011218` measurements. All six packet references match their
recorded hashes. The current 361 SDK inputs match selected inventory
`08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215`;
all 445 expanded-build source inputs also match their before/after guard.

Selected old-catalog preservation is limited to eleven families: 34 lower,
2,220 equal and 164 higher cases. The earlier 26-artifact audit above describes
the historical `53ddf74` build, while selected Hash qualification uses its actual
matched full/default/first-V2 controls. The final `kernel.md`, canonical paper
and central research report keep these scopes and the measurement limits
distinct. No blocking IC documentation or evidence issue remains.

All required lane evidence is versioned. Remaining ignored Wasms, native runners,
caches and materialized SDK snapshots are generated output with archived
sources, patches, inventories and artifact hashes. Remaining distinct build and
server logs are compressed under `evidence/cleanup-logs/`. No lane-owned builds
or servers remain running; no unique required qualification evidence depends
on retaining this temporary worktree.
