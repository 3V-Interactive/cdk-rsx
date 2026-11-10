# Crypto building blocks

Some ignored raw SIMD run receipts from 25–26 October are unavailable after a
29 October checkout mistake. Committed summaries remain; do not treat their
missing raw links as independently reproducible evidence. The
[recovery record](../../../../research/experiments/2026-10-29-tripwire-reuse/recovery/RECOVERY-NOTES.txt)
lists the exact files restored and the remaining gaps.

Start with the [preferred choices](../../../../research/crypto/best.md) and [current cost tables](../../../../research/crypto/BENCHMARKS.md).
The [security checks](SECURITY.md) describe adversarial tests, reproducible
commands and the certificate's remaining cryptographic assumptions.
The [latest query/off-chain certificate round](../../../../research/crypto/benchmarks/2026-10-27-schnorr-radix-r4.md)
reduces fresh replicated Schnorr batch work with byte recoding, in-place SIMD
updates and four-way challenge hashing. Its measured comparisons retain query
preparation, proof sizes, page fees and experimental security assumptions.
The [SHA-256 SIMD round](../../../../research/crypto/benchmarks/2026-10-26-sha256-simd.md)
qualifies independent-message and long-message APIs while preserving the default
streaming kernel and the selected Schnorr costs.
The [independent Schnorr round](../../../../research/crypto/benchmarks/2026-10-26-schnorr-independent-r13.md)
records the current exact single-verification and independent SIMD improvements.
The [preceding crypto round](../../../../research/crypto/benchmarks/2026-10-26-crypto-r11.md)
also covers aggregate batches and X25519, with live
[bidirectional interoperability](../../../../benches/crypto/interop-README.md).
The [earlier best-pick round](../../../../research/crypto/benchmarks/2026-10-26-best-picks.md)
compares the selected signature, KEM, HPKE and hash paths with matched controls.
The [SIMD128 batch report](../../../../research/crypto/benchmarks/2026-10-26-simd128-batches.md)
compares matched curve-verification controls, including preparation and page fees.
The [Schnorr optimization report](../../../../research/crypto/benchmarks/2026-10-26-schnorr-optimization.md)
tracks the selected SIMD arithmetic and scheduling changes against their controls.
For deterministic user secrets, use [BLAKE3 derive-key](hash/USER-KDF.md).
This derives keys from existing secret material; X25519 remains the separate
public-key agreement step.
For standard SHA-256, the [API guide](hash/docs/sha256.md) distinguishes short streams,
independent four-message SIMD and long-message block scheduling.
For private-computation experiments, the
[garbled-circuit core](garbled-circuit/README.md) provides portable
Free-XOR/Half-Gates functions and a fixed equality fixture. Its
[dedicated benchmark](../../../../benches/crypto/garbled-circuit/README.md) separates measured IC
gate work from the pinned OT backend's qualification and remaining integration
gaps. This is a function library and benchmark foundation, not a game protocol.
The current [narrow-AES and BLAKE3 batch results](../../../../research/crypto/benchmarks/2026-10-31-garbled-circuit-round5.md)
qualify actual gates/equality and the measured small-batch cutoff, with the
supported-engine swizzle assumption explicit. The earlier
[bulk PRG tables](../../../../research/crypto/benchmarks/2026-10-31-garbled-circuit-round3.md)
retain long-expansion costs. Complete checked-update/page costs remain separate
from kernel counters.
For coordinate-only private-computation experiments, start with the
[private 2D proximity benchmark](../../../../benches/crypto/private-proximity/README.md): R1/R2/R4
predicates and generic Equality8 use actual N1/N100 stage populations. Its
[report tool](../../../../benches/crypto/private-proximity/report.py) keeps body/query, complete
checked updates, included page charges and constructed frame bytes separate.
The [dated qualification](../../../../research/crypto/benchmarks/2026-10-31-private-proximity.md)
records the independent circuit/byte checks and installed-image measurements.
Actual IC OT and a full private protocol remain blocked.
The [static private LOS crate](private-los/README.md) also compiles public maps
with 0/4/16/64 walls and reuses the same GC kernels. Its
[dedicated stage measurements](../../../../research/crypto/benchmarks/2026-10-31-private-los.md)
retain randomness, garbling, evaluation, serialization, postchecks and complete
IC/page costs, with declared/live OT counts and actual IC OT still blocked.
Frozen LOS and synthetic-selector costs are separate-function references for
proximity; selector visibility-mask preprocessing is unmeasured.

Reusable Rust algorithms are [grouped here](docs/algorithms.md) as CDK workspace members. The
[benchmark](../../../../benches/crypto/README.md) measures their IC instruction and page costs using
the pinned SDK. [TODO](TODO.md) tracks implementation and qualification;
[source research](../../../../research/crypto/inventory.md) explains reuse and specifications.

Algorithm crates do not depend on an application, persistence engine, Candid or
IC random calls. Separate [seeded PRGs](prg/README.md) and
[borrowed-buffer AES](aes/README.md) follow the same portable boundary.
Callers supply keys, randomness, nonces and buffers. Keep
secret-key operations constant-time, validate external inputs, and distinguish
standard formats from explicitly named research experiments.

Use the harness's installed compiler environment, then run
`cargo test --manifest-path cdk-rsx/ver1/Cargo.toml -p cdk-rsx-crypto-hash --locked --offline`
to test one crate; choose the package for another algorithm family.
Benchmark setup is separate from measured execution; a warm Rust context does
not make a later IC message's pages free. No historical result is a fresh
qualification of these crates.

The primary signature workload verifies **100 records from different signers in
one call**, with public keys, signatures and client-provided inverse hints
arriving together. Parsing, validation and temporary tables belong inside that
call. Reuse within the call is allowed; a key prepared in an earlier update is
a separately labeled diagnostic, not the main result. See the
[measurement contract](../../../../research/crypto/measurement.md) and
[initial batch results](../../../../research/crypto/benchmarks/2026-10-25-initial-batches.md).
