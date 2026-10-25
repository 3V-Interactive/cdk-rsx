# Rejected HLL source unroll

The component candidate expanded histogram processing while retaining every
rank check and the exact estimator input. Native reference/corruption checks
passed. Some actual combined Wasm HLL calls nevertheless showed a computational
regression, so selected Main restores the baseline production HLL loop and tests
the public estimate path instead of keeping a rejected private helper.

The [analysis](loop-analysis.json) pins both raw Wasm inputs, extractor version,
function/loop coordinates and [baseline](before-loop.wat) / [rejected](rejected-loop.wat)
fragments. The generated candidate has more syntactic loop work per register.
These counts exclude structural markers/error exits as stated in the JSON;
they are not IC weighted charge totals or full endpoint attribution. The raw
modules remain local at the recorded paths and are not duplicated here.

The [restore patch](restore-scalar-loop-and-test-public-estimate.patch) preserves
the rejected implementation and the public-estimate test transition. Exact
before/after endpoint deltas remain in the root-owned candidate/final data;
this note does not report provisional Main numbers or claim final Main success.
