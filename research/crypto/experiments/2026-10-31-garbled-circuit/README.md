# Garbled-circuit function foundation

Reusable code lives in the [core](../../../../cdk-rsx/ver1/crates/crypto/garbled-circuit/README.md),
with a [dedicated IC benchmark](../../../../benches/crypto/garbled-circuit/README.md) and
[portable OT reference probes](../../../../benches/crypto/garbled-circuit/ot-reference/README.md).
This experiment contains evidence, not a game or application protocol.

The [generated baseline table](../../benchmarks/2026-10-31-garbled-circuit-baseline.md)
records 34 actual IC populations, two body/control samples each. The
[independent audit](review/concise.md) verifies the artifacts, native outputs,
whole-execution/page/cycle ledgers and separate instrumented Wasm counts.
Its 550 primary traces cover both runs 003 and 004; the archived successful
one-command run 004 contains 275 primary traces and one instrumented probe.
The sole whole-update sample difference is a 45-instruction Wire varint change;
body counters and outputs agree. Integer medians round down half-instructions,
and every original authoritative sample remains available.

The baseline evidence manifest hashes exact copied
JSON/CSV, build/runtime receipts, native reference, selected source snapshots,
compressed modules and traces. Original absolute paths inside frozen receipts
are historical local paths. The selected archive retains the algorithm,
fixture, BLAKE3 vendor and workspace lock inputs; full exact source/debug
archives remain at the recorded local artifact paths. Clean SDK source is
pinned by the recorded SDK commit. Failed/interrupted first attempts are kept
alongside the successful run, including the initial codec-name and CSV fixes.

[OT results](ot-reference/RESULTS.md) use **Wasmtime fuel** for standalone
Wasm32-WASI. They include real base OT, revised malicious extension checks and
chosen-message conversion; they are not IC instruction costs. The
[crypto profile](../../../../cdk-rsx/ver1/crates/crypto/garbled-circuit/crypto-profile.json) records the
Wasm64 IC bridge, revised-paper retrieval and other qualification gaps. Full
private-protocol IC rows remain explicitly blocked rather than estimated.

[Randomness research](randomness.md) separates cryptographic unpredictability
from seed confidentiality. All measured fixtures use explicitly public fixed
seeds. An application must supply its own private entropy under its deployment's
trust assumptions; the portable core acquires no ambient randomness.

The [PRG optimization review](review/prg-optimization.md) tracks cached private
seed/session state, SIMD feature wiring and four-block XOF scheduling. That
round requires its own fresh scalar control and bytewise Wasm qualification;
the earlier baseline is not reinterpreted as a matched image.

The [final optimized table](../../benchmarks/2026-10-31-garbled-circuit-optimized.md)
uses a fresh 46-case scalar control and optimized image. The
final audit checks the complete cost ledgers,
64 bytewise XOF cases per image and separate optimized structural counts.
The compact prefix replaces the unsuccessful general-purpose hasher cache;
no compatibility branch remains. The vendor optimizations are opt-in and the
SDK runtime, allocators and RRT crates are unchanged.

The [second-round table](../../benchmarks/2026-10-31-garbled-circuit-round2.md)
adds two-word GF doubling, a general-key AES32 comparison and independent
scalar/SIMD ChaCha profiles. [Round 2](round2/README.md) links the selected
source snapshots, measured results and independent audits. The new randomness
profiles are separate contracts; the frozen GC suite retains BLAKE3 and the
recommended four-lane AES64 path.

[Round 3](round3/README.md) contains the current selected AES/PRG batching
results, actual source profiles, rejected candidate and exact independent audits.
