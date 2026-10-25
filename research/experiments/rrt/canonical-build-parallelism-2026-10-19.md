# Canonical native/Wasm build overlap

**Follow-up:** the [implemented experiment](../../ver1/research/experiments/build-parallel/README.md)
passed its failure/cancellation checks and six tiny canonical builds. Its matched
fresh application compilations reduced mean wall time from 10.43 to 7.35 seconds
with identical Wasm and DID. The normal CLI remains sequential; RRT experiment
launchers use the reviewed parallel driver with separate, exclusively owned
targets.

The [saved-completion qualification](reactor-saved-completion-2026-10-19.md)
subsequently built the real Fourcans application this way: fresh native Candid
generation took 97.211 seconds, raw Wasm compilation 152.353 seconds, and the
overlapping canonical pipeline 153.103 seconds. Both workers were reaped and all
566 guarded inputs stayed unchanged. These are observed stage and pipeline
times, not a matched heavy sequential/parallel speedup measurement. The pinned
const-SHA improvement is a separate build optimization; do not attribute its
savings to stage overlap.

The feasibility analysis below predates implementation and qualification.

## Original feasibility analysis

The current canonical CLI serializes two expensive application compilations.
The fresh phase-four diagnostic's native/interface stage took 4m26s; its Wasm
compilation is separate. Running these stages concurrently in two exclusively
owned warm targets may reduce wall time. No implementation, timing win, active
build restart or live-target clone is proposed for the current run.

The dependency boundary is verified in
[build-app.py](/srv/shared/code/icrustmem/ver1/tools/build-app.py:230).
`native_interface` builds the host rlib and runs a temporary `root::candid()`
driver. Raw Wasm compilation uses its independently prepared environment and
does not consume that DID. Native/Wasm features are compared, then `prepare`
embeds the fresh DID, followed by inspection, Candid checks and atomic output
publication. Thus the possible order is:

`tool → (native interface || raw Wasm) → feature equality → prepare → checks → publish`

Any later bounded prototype must preserve these obligations:

- Own both target directories exclusively. Keep native/Wasm target flags and
  environments separate, retain both content-freshness controls and physical
  compiler paths, and hold output/application/tool locks until both workers are
  reaped. Do not run concurrent Cargo writes in one target or clone live caches.
- Freeze the complete source, lockfile, feature, configuration and generated-JSON
  closure before either stage. Check it after both finish. Preserve source and
  dependency provenance for each worker; matching source hashes alone does not
  prove a cached dependency's origin.
- On failure or cancellation, coordinate both process trees and wait for them
  before releasing locks or deleting temporary output. Preserve successful-stage
  evidence and identify the failing stage. Never publish a canonical hash marker
  from partial success. Do not orphan compilers or silently abandon their futures.
- Retain fresh native descriptor generation, native/Wasm feature equality,
  canonical transformation, memory inspection, Candid checks and atomic outputs.
  Record per-stage/process wall time, package/target lock waits, target paths and
  cache transitions separately. Compare a tiny sequential/parallel pair before
  applying this to heavy apps; account for path-dependent bytes if hashes differ.

This is distinct from the reviewed provisional interface screen, which already
avoids the native compile while selecting runtime candidates. Final qualification
still requires the complete canonical checks. Source details are pinned in the
[Cell/IndirectMap review receipt](qualification/cell-and-indirect-map-ic-review-2026-10-19.json).
