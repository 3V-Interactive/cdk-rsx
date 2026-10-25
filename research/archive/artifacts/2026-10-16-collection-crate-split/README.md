# Collection crate split performance qualification

**Passed.** [Dated report](../../../bench-2026-10-16-201108.md) compares committed
`dac7bd2` with the extracted `cdk-rsx-collections`. No measured instruction
regression appeared; all recorded memory snapshots match. The change preserves
ordinary root/module/scoped access and uses the public collection boundary.

| Cohort | Fresh calls | Candidate artifacts | Baseline evidence |
|---|---:|---:|---|
| Eight collection families | 846 | 16 fresh Wasms | Accepted-affinity raw results |
| Populated Map100k and controls | 552 | Two fresh RSX Wasms | Accepted exact-artifact raw results; controls rerun |
| Mixed-field batches | 36 + six lifecycle checks | Two fresh Wasms | Accepted exact-artifact raw results |
| Discovered allocation/reuse gates | 84 | Two fresh Wasms | Fresh before/after, 42 calls each |

The **1,518** measured calls include Map comparator calls and fresh gate baseline
calls. All **22 candidate Wasms differ from their baselines and were executed**;
no new candidate result uses artifact-identity reuse. Main comparisons contain
478 three-trial groups, 390 of them RSX. Gates add 14 matched groups. Main trials
and gate trials have identical repeated counters. Search rows time one complete
invocation, with examined/returned counts retained; they have no per-call memory
snapshots. The other 394 main groups and every gate have identical memory data.

[comparison.json](comparison.json) and [all-cases.csv](all-cases.csv) retain every
main case; [mutation-gates/comparison.md](mutation-gates/comparison.md) covers
actual growth and reuse. Counters are source-level body/inner intervals, not
whole-message charging, latency or Candid costs. Mixed batches are 100 or 2,048
operations, not isolated setter calls. Net live-byte deltas are not allocation
traffic. Actual +4,096-byte slab growth is covered; no selected gate grows IC
memory capacity. Existing mo:fast gaps and earlier reuse costs remain.

## Source, build and execution provenance

- [baseline/provenance.json](baseline/provenance.json) proves all 359 prior
  accepted source/config inputs exactly match `dac7bd2`, hashes the copied
  compiled inputs and links the original immutable raw cohorts. Historical
  baseline results are not described as fresh executions.
- [source.json](source.json) freezes all 379 current source/config inputs,
  including the independent custom-collection example. Its local archive matches
  every entry. The pre-cleanup freeze is retained separately; its only subsequent
  change moved one fixture import, before any benchmark execution.
- [harness-parity.json](harness-parity.json) checks 96 benchmark inputs. Only
  collection crate paths, import order and local dependency wiring change;
  operation bodies, protocols, runners and build settings remain identical.
- [compiler-input-audit.json](compiler-input-audit.json) covers 118 actual local
  standard-benchmark dependencies. The gate fixture separately covers 72 inputs.
- [input-manifest.json](input-manifest.json),
  [mixed-input-manifest.json](mixed-input-manifest.json) and the Map/gate manifests
  identify the actual prepared Wasms, Candid metadata, compiler and fixtures.
- [artifact-build-comparison.json](artifact-build-comparison.json) records all 18
  standard binary changes; [mixed-artifact-comparison.json](mixed-artifact-comparison.json)
  records the other two standard fixtures. Gates have their own complete build
  and runner provenance. All use the pinned PocketIC 16 executable.
- [verification.json](verification.json) verifies sources, local source archive,
  compiler dependencies, archived/installed artifact identities, unchanged Candid,
  exact runners, server and completed raw reports after execution.

The Map suite began once its two finalized artifacts were ready, while the other
collection builds continued. [early-map-build.json](early-map-build.json) and
post-build verification prove those exact binaries equal the final archived
inputs. Collections/Map/mixed/gates use independent PocketIC instances; concurrency
affects wall time, not the reported instruction-counter metric.

Actual application/IC behavior is qualified separately in
[qualification/qualification.md](qualification/qualification.md). It passed 856
overlapping native executions and 13 newly built Wasms through upgrades, async
recovery, time slicing and rollback. The illustrative third-party Stack has
native/build-time coverage, not a separate IC performance cohort. The new private
upgrade alias index also has a separate temporary-memory cost; ordinary collection
parity is not upgrade peak-memory/performance parity.

## Reproduction

Preserve this completed directory. Stage the scripts and fixture sources into a
fresh sibling evidence directory when rerunning; reuse the existing shared
`bench/target`, never copy target/toolchain trees. The benchmark source lives in
`bench/`; mixed and mutation fixtures retain the exact timed source and migration
proofs here. Archived executables/Wasm/source archives are ignored local evidence;
a fresh checkout must rebuild them from the pinned source and Cargo lockfiles.

`source-inputs.py record` freezes the current tree. `build.sh` builds/prepares the
18 standard Wasms; `build-mixed.sh` builds the mixed fixture. `run.sh` executes
collections, Map and mixed sequentially; this run executed those independent
commands concurrently. The mutation directory's own build/run scripts rebuild
its fixture and execute the unchanged discovery runner. Each runner records its
exact executable and PocketIC hash. All builds keep the same external registry
versions/checksums and release profile as the baseline.

After the completed runs, `compare.py`, `verify.py` and
`mutation-gates/audit-results.py` recheck the raw evidence and calculations.
`render-report.py --check` verifies the published report. Baseline source/artifact
proofs remain separate from the new frozen build; earlier cohorts are untouched.
