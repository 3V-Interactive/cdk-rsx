# LZ4 SIMD128 and compression workspace

Extract the currently selected LZ4 implementation into `compression/algo/lz4`,
then test SIMD128 encoder and decoder experiments against the upstream reference
and actual IC instruction accounting. The baseline is harness `cb158ead` / SDK
`d0e53afc`; fresh extraction builds must distinguish relocation from algorithm
improvement. Match complete RRT work, latency, cycles, page charges and Wasm size.

Root owns workspace/dependency integration and build leases. Separate encoder,
decoder and benchmark lanes share a read-only IC/source reviewer. SIMD bounds
and overlapping backreferences require native/reference and actual Wasm checks.
Preserve rejected attempts. Selection and complete cost results are pending.
