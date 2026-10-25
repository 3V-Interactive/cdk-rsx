# Round 6 measurement queue

Control is commit `0ad1dd5d2ebc913f440fab974686982b75f28477` and the accepted
`045958` full thirteen-family suite. The [baseline pin](../../archive/artifacts/2026-10-17-round6/baseline.json)
references its existing compressed raw, source, compiler, artifact and execution
evidence. No baseline rebuild or copied source checkout is needed.

Each source-reviewed candidate runs alone after focused native qualification.
Screens retain every operation in each selected family at **100, 10,000 and
100,000 entries, both placements**, with one candidate trial against the three
frozen control trials. The 10k cases remain mandatory because earlier NodeStore
regressions were absent from the endpoint-size screen. All body-or-inner
regressions and committed-memory changes remain visible. One trial does not
establish repeatability. Selected changes are composed only after root's
selection, then run through the full 8,820-sample, three-trial suite and final
native/static/actual-Wasm qualification.

## Source and execution ownership

- Authors work only in isolated round-six patches or overlays, based on the exact
  baseline commit. Send source/test hashes, before/after file hashes, focused test
  commands and a specific source-supported cost hypothesis. Format Rust with the
  pinned workspace compiler before freezing the patch.
- The measurement owner alone applies canonical patches, restores baseline files
  and grants shared Cargo target or PocketIC work. No concurrent source mutation
  is allowed during a guarded build or execution. Reviewed patches may enter an
  experimental screen without another acceptance decision.
- Keep timed fixtures, requests, operation catalogs, runner, oracles, intervals
  and compiler profile unchanged. Native diagnostic counters must use identical
  source on control and candidate and must be described as native counts, not IC
  instructions or metered-region attribution.
- Use the existing `ver1/target` and `bench/target`; do not create another target
  or duplicate the full source tree. Keep baseline-plus-diff candidate identity
  and the existing launcher's compressed evidence. Archive one final qualification
  source closure after selection. Preserve failures and their exact command/source
  identity; never relabel an incomplete publication as a completed run.
- Start with 24 PocketIC workers. Immutable runtime work may overlap independent
  final qualification builds after the benchmark artifact guard closes, provided
  source and output paths remain disjoint. Do not rerun a full suite before
  selection merely to fill available cores.

The existing `bench/run.sh` remains the launcher. Example for a candidate that
affects the ordered collection family:

```sh
BENCH_KINDS=map,set,node-store BENCH_SIZES=100,10000,100000 \
BENCH_PLACEMENTS=retained,stable BENCH_TRIALS=1 BENCH_JOBS=24 bash bench/run.sh
```

Profile files are rectangular cohort selections for the unchanged strict
[comparison adapter](reporting/README.md). Their family scope is chosen from the
actual candidate source before execution; whole catalogs are never reduced to
only the intended winning operations. Shared pool changes also need ordinary
allocation controls; shared admission changes need unchanged immutable/mutating
controls. Final selection never adds standalone percentage improvements together.

Read operations in this suite execute updates with immutable Store scopes. Body
includes scope entry/finalization, inner measures the module operation; neither
includes Candid/host verification or represents the complete billed IC call.
Memory snapshots are committed boundaries, not allocation traffic, dirty pages
or transient peaks. Existing actual-query, rollback, conversion, KEEP and bounded
clear qualifications remain distinct evidence.

Startup inspection found a clean baseline, no active Cargo/PocketIC workers and
8.2 GiB free. No cache deletion or product mutation was needed to prepare this
queue. Only owned inactive build outputs may be removed if later disk pressure
requires it; authoritative compressed evidence and effective shared caches stay.
