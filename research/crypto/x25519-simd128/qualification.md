# Qualification and integration receipt

Source base: `9e0481d2930381d9888da50e76264aa315b3ad21`. Local secret/SDK defaults are unchanged. Production feature `x25519-simd128` is opt-in, forwarding the vendor `experimental-montgomery-simd128` feature and shared `wasm-simd128-field` math. Native lanes emulate equations; they are not a native SIMD backend.

Reusable entry points are `x25519::simd128::{agree_independent, agree_one_local}` with exact raw 32-byte scalar/u inputs, borrowed output/validity arrays, `Inversion::{PerFour, Global}`, and opaque caller-owned `Scratch` rows. Call `scratch_len(N, mode)` to size workspace. PerFour uses no heap workspace; Global needs ceil(N/4) rows. Each row is 496 bytes on native and Wasm128 layout, giving 12,400 bytes for N=100 and 62,000 bytes for N=500, excluding allocator bookkeeping. The compiler determines additional stack/spill layout, which needs artifact profiling. The functions allocate nothing internally. Root can offer heap allocation, stack storage, or a reusable prepared workspace without changing arithmetic; fresh-call measurements allocate required heap workspace inside each run.

`bench/cases/src/curves_simd128.rs` is an independent leaf with 8 cases, intentionally not registered by this private change. Root integration requires enabling/forwarding the bench `x25519-simd128` feature, declaring the module, extending cases() and listing these grouped cases in the central registry tests. Its own integration test includes the leaf by path without changing the registry.

The IDs are the Cartesian product:

- Prefix `x25519.dh.independent.fresh-call.` or `x25519.dh.one-local-key.fresh-call.`
- Suffix `simd-control.scalar`, `simd-control.global-inverse`, `simd128.per-four-inverse`, or `simd128.global-inverse`.

All eight use the same raw private/peer/expected/output fixture layout within a topology. Raw seed/domain/counter framing matches the existing fresh scalar corpus. `distinct=true` supplies independent per-row private keys/peers in the independent topology; false intentionally repeats inputs. One-local always imports one raw local secret in that call. Every case reports operations_per_run=N and computes/checks all N outputs, including invalid/mixed patterns. No result cache or combined DH output is used. Private objects and required workspace are created and dropped in the timed run; raw input, expected-answer and caller-output fixture allocation is staged, like the existing driver. This is not a claim of actual 32×N-byte Wire ingress; whole-message metering still needs root's canonical harness.

Native commands use the pinned `tools/env.sh`, offline locked dependencies, j4 and the private `crypto/tmp/target-xsimd` cache:

```sh
cargo test --manifest-path crypto/Cargo.toml --locked --offline -j4 -p cdk-rsx-crypto-curves --features x25519-simd128,dalek-serial32 --tests
cargo test --manifest-path crypto/Cargo.toml --locked --offline -j4 -p cdk-rsx-crypto-curves --no-default-features --features x25519-simd128,dalek-serial64 --test x25519_simd128
cargo test --manifest-path crypto/Cargo.toml --locked --offline -j4 -p cdk-rsx-crypto-bench-cases --features x25519-simd128,dalek-serial32 --test x25519_simd128_leaf
```

The serial32 suite includes existing Ed25519 behavior/independent vectors plus 7 new X tests. New tests cover RFC7748 Alice/Bob and both scalar vectors; iteration 1/1000; random full outputs at N=0/1/2/3/4/5/8/32/100/128/500; all 19 noncanonical coordinate aliases and ignored high bits; low-order and twist coordinates; zero inputs in every lane; raw clamp aliases/allzero raw secret; one-local parity; atomic length errors. Both inversion modes are checked against the scalar implementation. The benchmark test runs both topologies, all 4 modes, all 3 patterns, repeated/distinct inputs and N=1/8/32/100/128/500, twice each, checking every output and equal checksums. All native tests keep overflow/debug assertions enabled.

Canonical Wasm preparation, genuine SIMD instruction inspection, compiled constant-time audit, installed execution and IC instruction/page comparisons remain root-owned qualification gates. No native wall time or historical scalar result is substituted for those measurements. See [source review](source-audit.md) and [primary design research](research.md).
