# Garbled-circuit functions

Portable cryptographic building blocks for honest-execution garbling, with no
IC imports, networking, game logic or ambient randomness. The fixed balanced
eight-bit equality circuit is a correctness and composition fixture, not an
application or a maliciously secure computation protocol.

The core provides 128-bit labels, Free-XOR/NOT, little-endian GF doubling,
cached public-zero-key AES-128 hashing, ZRE Half-Gates and BLAKE3 derive-key/XOF
private randomness. Each AND emits exactly `tg || te` (32 bytes), using four
garbler hashes and two evaluator hashes. AES uses RustCrypto's portable
constant-time software backend in Wasm; it is not a native crypto host call.

For IC workloads, enable `wasm-xof4` and `batched-aes`. They reuse the existing
BLAKE3 SIMD kernels, expand four XOF blocks together and fill the portable AES
backend's four lanes. The construction and output bytes stay unchanged. The
featureless implementation remains the readable portable benchmark control.
The separate `aes32` experiment saves evaluator work but makes garbling
substantially more expensive; it is not the general GC recommendation.

Prepare a private seed/session prefix once, then create per-query streams:

```rust
use cdk_rsx_crypto_garbled_circuit::{PrgSession, Purpose};

let session = PrgSession::new(secret_seed, &session_id);
let mut stream = session.stream(query_id, Purpose::Garbling);
let mut secret = [0u8; 32];
stream.fill(&mut secret)?;
```

Each `(session, query, purpose)` must be unique for new material under a seed.
The prepared owner retains only a secret chaining value and backend selector;
it has no allocator or persistence dependency. `prepare_equality8_with_session`
uses it for fresh garblings. Seed acquisition and durable query-ID management
belong to the caller; this library makes no IC randomness calls.

Alice's pairs, offset and output secret have no public cloning, debugging or
serialization. Bob receives only active labels and tables. Output recognition
compares both candidates in constant time and consumes Alice's state. The
caller supplies fresh secret seeds and query identities; fixed seeds belong
only to tests and explicitly identified benchmark fixtures. Secret wiping is
best effort and cannot erase copies a caller has made.

Use the low-level functions independently, or the equality helpers for tests.
The test harness may select labels directly to test gates; that is **not OT**.
The [OT profile](crypto-profile.json) owns backend pins, parameters, checks and
qualification status. No unqualified or simulated backend is exposed as a
working chosen-message OT implementation.

[suite.txt](suite.txt) fixes the baseline construction and byte conventions;
`suite::id()` hashes its exact UTF-8 bytes with BLAKE3. The allocation-free
`frame` helpers encode and check a bounded 84-byte public header. Framing is
not authentication, and callers remain responsible for authenticated peer
identities, phase transitions, freshness and one-time material consumption.

The [benchmark](../../bench/garbled-circuit/README.md) owns reproducible native
tests, actual IC measurements, JSON/CSV evidence and the list of blocked cases.
[Independent fixtures](fixtures/reference-vectors.json) come from Python
integer equations and OpenSSL AES, rather than the Rust implementation under
test. The instrumented build checks structural operation counts separately
from the primary cost artifact.
The [optimized cost table](../../research/benchmarks/2026-10-31-garbled-circuit-round2.md)
compares matched scalar/optimized calls and retains whole-call costs alongside
the crypto-body counters.

This fixed-key AES/128-bit-label baseline does not establish 128-bit security
for unlimited instances. Malicious OT alone would not provide malicious
garbling security, selective-failure protection or proof that a player's input
matches external state. See [R1](https://www.cs.virginia.edu/evans/pubs/ec2015/halfgates.pdf)
and [R6](https://eprint.iacr.org/2019/1168). Signatures and authenticated
envelopes remain separate reusable components and are excluded from gate costs.

`evaluate_and_two` fills one four-block AES batch with two independent gates.
The fixed equality evaluator pairs each independent tree level while retaining
all seven gates and 14 hashes. `free_xnor` and `evaluate_xnor` avoid temporary
XOR/NOT owners; their bytes and logical operation counts match the separate
operations. The readable featureless equations remain the reference control.
