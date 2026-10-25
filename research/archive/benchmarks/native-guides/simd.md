# Compiler SIMD on the IC

Run `bash tools/wasm-retain/bench-simd.sh` from `ver1/`. It rebuilds the same
memory-demo source with `-simd128` and `+simd128`, for retained and stable Map
placement. The compiler, optimization flags, Store implementation and workload
stay fixed. Scalar compilation is an experimental control, not a second
supported application platform.

The harness installs each variant into three fresh PocketIC 16.0.0 canisters.
Each performs 256 inserts, then 1,000 hot reads, varied reads, hot replacements
and varied replacements. IC instruction counters cover the operation intervals;
return encoding, page-fault latency and complete replicated execution costs are
outside this measurement. Correctness checks run outside the measured intervals.
Repeated fresh installations must produce identical instruction counts.

The build records exact flags, compiler identity, source/artifact hashes and
validated instruction counts. The scalar artifact must contain zero SIMD
operators; the enabled artifact must contain some. Source and artifact manifests
are checked before execution and before writing
[the report](../native-results/ic-modern-simd.json).

This comparison includes compiler vectorization in the rebuilt standard library
and all linked code. It does not isolate a hand-written vectorized Map search,
prove gains for every collection or measure the uninitialized-copy change
separately. Default-profile correctness and upgrade qualification use the
separate application and memory suites.
