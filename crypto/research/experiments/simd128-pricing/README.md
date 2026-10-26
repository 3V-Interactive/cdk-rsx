# IC SIMD128 arithmetic costs

These arithmetic counts are deductions from the pinned PocketIC binary's
compiled IC metering catalog, checked against its exact IC source. They are
not standalone operation timings. No runtime or instruction support changes. See [cost evidence](costs.json) and the
[catalog hash recipe](catalog-hashes.json).

| Arithmetic work | SIMD instructions charged | Scalar arithmetic charged |
|---|---:|---:|
| Four 32-bit additions/subtractions | 1 | 4 |
| Four low-32-bit products | 2 | 4 |
| Four full 32-by-32-bit products, low/high widening pair | 2 | 4, before extension overhead |
| Two low-64-bit products | 4 | 2 |
| Two 64-bit additions/subtractions | 1 | 2 |

This favors bounded 25/26-bit limbs with widening multiplication rather than
blindly translating native 64-bit SIMD multiplication. Packing, carries,
reductions, loads, spills and page admissions still count. Actual full-call
benchmarks decide which complete implementation wins; native AVX throughput
or arithmetic dispatch counts do not establish an IC instruction saving.

SIMD4 means four lanes, not four-bit vectors: four 32-bit lanes occupy one
128-bit vector. The canister target remains wasm64 with the existing
`simd128` feature. Native AVX2/AVX-512 curve backends do not run automatically
on that target. SIMD verification prototypes retain their original equations,
validation and transcript policies. Secret X25519/KEM operations additionally
require fixed-schedule arithmetic and constant-time selection.
