# Canonical native/Wasm stage overlap

This research driver overlaps fresh native interface generation and raw Wasm
compilation in separate, exclusively owned target directories. It calls the
canonical builder's existing native stage, Wasm stage, transformation,
inspection, Wire checks and publication. It does not reuse a saved interface or
remove persistence-contract evaluation. The normal `tools/build-app.py` CLI
remains sequential; this experiment adds no product CLI option.

The order is `tool → (native interface || raw Wasm) → feature equality → prepare
→ checks → publish`. Both library locks remain held until both workers have
finished or been stopped and reaped. The process registry covers spawn/cancel
races, sends TERM to both process groups, escalates to KILL after 0.5 seconds,
and joins the workers before the canonical builder releases its locks. Source
verification also runs after failure and cancellation. Successful-stage files
and Cargo diagnostics are retained when the peer fails. Canonical output
staging and completion-marker rules remain unchanged.

`--frozen-inputs` names a format-1 JSON manifest containing the selected package,
library, exact feature options and a map of source-root-relative paths to SHA-256
digests. The driver requires `--locked` and checks essential manifests, lockfiles,
configuration and builder sources. A reviewer must include the complete actual
source/configuration/generated-input closure; the file list is not automatic
dependency discovery. The manifest itself and every listed input are checked
before work, after worker join and before publication. Each target still needs
one exclusive Cargo owner; these application locks do not authorize an unrelated
package build in either target.

For an already reviewed manifest, invoke the driver with the normal canonical
arguments plus `--native-target`, `--frozen-inputs`, `--source-root` and
`--evidence`. `CARGO_TARGET_DIR` selects the distinct raw-Wasm target. Adding
`--sequential` runs the same two stages in the same two targets serially, as a
matched control. The driver records successful Wire-interface/raw-Wasm snapshots, Cargo
messages and the selected dependency artifact fingerprint JSONs. This is a
research entry point, not a second release pipeline.

RRT's subsequent [heavy application qualification](../../../../rrt/research/canonical-build-parallelism-2026-10-19.md)
uses this driver with fresh interfaces and separate targets. Its stage timings
are recorded separately from the matched tiny-build comparison below.

## Tiny actual canonical builds

The archived runner copies the existing standalone validation canister, selects
all features, and guards 314 inputs. SDK runtime sources match base
`a75020384f7b3bf7aef0a62d36cece0d3cd7b4da`. All six builds passed the ordinary
canonical checks and verified their published hash markers. Both the prepared
Wasm and freshly generated Candid were byte-identical to the ordinary canonical
CLI control. Receipt paths and timings were intentionally not compared as bytes.

After one ordinary control and one two-target warmup, an appended source comment
forced checksum-fresh application compilation in both stages. Every measured
native and Wasm Cargo artifact reports `fresh=false`. Sequential and parallel
measurements used the same physical targets, pinned compiler, profiles, features
and 16-job limit per Cargo stage, in the order below.

| Run | Complete pipeline (s) | Native stage (s) | Raw Wasm stage (s) |
| --- | ---: | ---: | ---: |
| Sequential 0 | 10.1884 | 2.9782 | 6.7907 |
| Parallel 0 | 7.3375 | 3.0193 | 6.9113 |
| Parallel 1 | 7.3654 | 3.0426 | 6.9389 |
| Sequential 1 | 10.6747 | 3.0924 | 7.1477 |

The mean complete pipeline fell from **10.4315 s to 7.3515 s (−29.53%)**.
The initial 24.5698 s ordinary CLI control and 15.3267 s two-target warmup are
excluded from this comparison. This is a tiny warmed compilation result, not a
Fourcans projection, runtime throughput result, or cold-build measurement. The
two concurrent Cargo stages may use up to twice the sequential CPU budget.

The final prepared Wasm is 966,248 bytes, SHA-256
`8f7f408512b2bf952895d5d64906519e627f010f0688558540cbfb533204d333`.
The DID hash is
`f4fd386fd1c6482874b3b7f1406f073973186402995a7fb1fdd8fa9738d2cc61`.
The raw Wasm hash is
`929c677eadf6d59e750cc213fe68a7c1b60134496eb27dfc4fe0f658dafcbbd7`.

Every measured native Cargo packet contains 125 messages and 102 selected
fingerprints; its Wasm packet contains 135 messages and 113 fingerprints. All
selected compiler fingerprints declare `CheckDepInfo.fingerprint=content`. The runner's before/after
source maps match in every build. Explicit builder advisory lock acquisition
took less than 0.2 ms per recorded event. Each parallel log also contains four
Cargo package-cache lock notices. Their internal wait durations were not
independently timed; stage and complete wall times include them.

## Qualification and evidence

- Existing canonical builder gate: 35 passing tests in 17.907 s, including its
  nine existing process-concurrency tests.
- Two new orchestration/publication tests pass; the failed-Cargo diagnostics
  test was repeated alongside them (three tests, 0.019 s).
- Nine new worker/source/process tests pass in 0.614 s, including real TERM/KILL
  escalation, reaping, peer failure, interrupt, late spawn, source change and
  distinct-target checks.
- Existing provisional-interface gate: 11 passing tests in 0.079 s.

No SDK runtime tests, PocketIC run or full application build was needed for
this tooling-only change. The archived actual builds exercise normal fresh
`root::wire_interface()` generation and canonical final-artifact validation.

[`evidence/receipt.json`](evidence/receipt.json) records the commands, exact
results, target paths, guards, source hashes, archive hash and caveats.
[`evidence/packet.tar.gz`](evidence/packet.tar.gz) preserves the executed runner,
all logs, all six canonical artifact sets, stage/provenance packets and the
guarded source snapshot. Duplicate bytes use ordinary tar hardlinks. The
archive's `MANIFEST.sha256` covers every regular file, and `verify-packet.py`
checks all six input maps against the shared source snapshot plus each case's
exact application source. No shared Cargo target is archived or modified.
