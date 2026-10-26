# Bulk-crypto R10 experiments

Baseline is `6d612fce`, qualified Wasm `f998b049…`. The selected `74569223…`
combines bounded public squaring, X carry/constant-product/mask changes and
bucket-local SIMD accumulation with targeted inlining. SDK, protocols and
acceptance/erasure contracts remain fixed.

Read the [final comparison](../../benchmarks/2026-10-26-schnorr-x25519-r10.md),
[source/emitted review](review.md), [source/native evidence map](evidence.json)
and [selected qualification](qualification/handoff.json). Exact patches are
under `source/`; native logs/receipts are under `native/`; initial profiling
and pinned IC pricing are under `profile/`. Logs preserve original bytes. The
[initial source note](native/initial-source-review.md) is a frozen pre-measurement
record; the completed target review is linked above.

The first bucket-chain version passed correctness checks but regressed actual
Schnorr instructions. Its outlined 496-byte return copies were the reason to
try the single inlining correction; combined qualification selected that version.
Static copy sites and frame sizes are not dynamic page populations. Kernel
frame size increased while complete endpoint/page costs improved or stayed fixed.

No candidate protocol, prior-call cache, compiler/runtime change or reduced
verification coverage was used. The old queue is compiled only as a native oracle. Frozen receipts and patches remain separate
from current navigation. [Generated measurements](../../../BENCHMARKS.md) retain
explicit input files and reproduction commands.
