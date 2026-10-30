# Local changes to LZ4 0.14.0

The original file hashes remain frozen in [UPSTREAM.json](UPSTREAM.json).

- Allow the `unused_features` lint in the vendored crate. The canonical SDK
  injects `feature(used_with_arg)` into local producers, including this crate,
  which has no linker-retained statics. Upstream's other denied warnings and
  missing-documentation checks remain enabled. This changes no algorithm code.

SIMD candidates are experiments until their actual Wasm and workload gates pass.
