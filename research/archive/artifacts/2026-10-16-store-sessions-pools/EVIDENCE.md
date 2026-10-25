# Accepted Store optimization evidence

**The final accepted implementation is in [accepted-affinity/](accepted-affinity/README.md).**
Its [359-file primary source manifest](accepted-affinity/final-source.json) includes
all three README compiler inputs directly. The source archive, exact Wasms,
runner identities and execution reports are preserved. The final
[comparison](accepted-affinity/comparison.json) contains **622 matching
three-trial groups**. Independent source, arithmetic, artifact and qualification
audits passed; see [review.md](review.md).

| Accepted cohort | Raw evidence | Observations | Provenance |
|---|---|---:|---|
| Eight collection families | [collections](accepted-affinity/collections.json) | 846 | Fresh accepted Wasms, three trials |
| Matched rooted mo:fast Map/Queue | [matched](accepted-affinity/matched-mofast/results.json) | 432 | Fresh accepted RSX Wasms, pinned comparators |
| Map operations on 100k records | [Map](map-search/results.json) | 552 | Original execution, exact rebuilt Wasm identity |
| Fixed fields beside an 8 KiB payload | [mixed record](mixed-record/final.json) | 36 + 6 lifecycle checks | Original execution, exact rebuilt Wasm identity |
| Cold sequence rank probes | [cold reads](accepted-affinity/cold-sequence-reads/results.json) | 192 | Fresh baseline/pre-affinity/accepted cohorts |
| Expanded mutation boundaries | [mutation gates](accepted-affinity/mutation-gates/results.json) | 180 | Fresh baseline/pre-affinity/accepted cohorts |

The [reuse proof](accepted-affinity/reuse-proof.json) binds fresh accepted
Map/mixed builds to the exact original executed artifact hashes. Original raw
results and embedded manifests remain unchanged; these are **not fresh execution
claims**. All other rows above were freshly measured. The source-level body and
inner counter intervals exclude Candid and runtime work outside their counters;
they are not whole-message charges or latency measurements.

The final sequence policy shares index/data classes only for compiled chunk sizes
256–512 bytes. Wide/external classes retain compact indexes. Actual pooled backing
growth is covered by the expanded 512-prefix discovery: accepted growth occurs
at length 400→401, and pre-affinity growth at 432→433. The union measures both
positions against every variant. No selected operation grew committed IC memory
capacity. Net live allocated bytes are not allocation traffic or proof of a tree
split. Pool reservation counters overlap physical allocated bytes and must not
be added to them; missing baseline counters are N/A.

Cold reads use one trial at each prescribed rank; distributions describe different
positions, not repeated-trial variation. Individual cold positions and drained
reuse still regress against the original baseline. Mixed-field gains are measured
in 100/2,048-operation batches. These limitations and all negative results remain
in the report and raw evidence.

[Accepted qualification](accepted-affinity/qualification.md) and
[execution provenance](accepted-affinity/execution-provenance.json) cover the
native/static checks and thirteen fresh application/low-level IC Wasms, including
upgrades, time slicing, async recovery and rollback. The
[compiler dependency audit](accepted-affinity/compiler-input-audit.json) archives
the exact compiler-emitted dep-info files and parser, and verifies that all 116
local benchmark compiler dependencies are in the primary 359-file manifest.

## Original frozen baseline

[baseline/source.tar.gz](baseline/source.tar.gz) was captured before production
changes; its [634-file manifest](baseline/source.json) is immutable. Baseline
measurements use fresh builds of those files with the same pinned compiler and
PocketIC 16. They are not inferred from historical results.

| Cohort | Baseline evidence | Observations |
|---|---|---:|
| Standard collections | [collections](baseline/collections.json) | 846 |
| Populated Map operations | [Map](baseline/map-search/results.json) | 552 |
| Matched mo:fast Map/Queue | [matched](baseline/matched-mofast/results.json) | 432 |
| Mixed-record fields | [mixed record](mixed-record/baseline.json) | 36 + 6 lifecycle checks |

`build-baseline.sh` reuses the existing toolchain and target directory; no target
cache was copied. Earlier qualified archives are retained in place and pinned by
[qualified-evidence.json](baseline/qualified-evidence.json).

## Earlier candidates and investigation history

The parent-directory `collections.json`, `matched-mofast/results.json` and
`comparison.json` qualify the earlier pooled implementation, before bounded
sequence affinity. Their negative Ring, cold-read and reuse results are retained.
They are not the final accepted collection/matched comparison. The parent Map and
mixed raw results remain applicable only through the exact-artifact reuse proof.

Earlier one-trial `map-search-pilot/`, `collections-pilot.json` and
`collections-active-pilot.json` exposed and tested the active-slab free-path fix.
The original `mutation-gates/results.json` has 96 observations: six union-selected
logical prefixes plus explicit rotate/reuse cases. Its 128-step discovery did not
reach a final pooled slab allocation; the accepted expanded gate cohort closes
that coverage gap. Earlier cold-read cohorts remain under `cold-sequence-reads/`.

The universal and bounded isolated experiments are preserved in
[sequence-affinity](../../experiments/sequence-affinity/README.md) and
[sequence-affinity-bounded](../../experiments/sequence-affinity-bounded/README.md).
Universal padding harmed wide-type index locality, so it was not adopted.

The earlier source replay needs both `final-source.tar.gz` (355 primary files)
and `final-source-docs.tar.gz` (three `include_str!` README inputs). Their hashes
are in `final-source-docs.json`; those README bytes match the original baseline.
The first isolated build failure that exposed the omission remains archived.
The earlier 357-to-355 correction, removing two generated qualification outputs
without any code change, remains in `final-source-output-inclusion/`. These are
historical provenance corrections; the accepted archive includes all 359 primary
inputs directly.
