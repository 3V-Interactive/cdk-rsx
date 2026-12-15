# Crypto research

These investigations and measurements retain their original source identities
and scope. Use the [current crypto crates](../../cdk-rsx/crates/crypto/README.md)
for supported APIs, invariants and development guidance.

| Recorded subject | Read |
| --- | --- |
| Dated experiments, rejected candidates and qualification notes | [Experiment catalog](experiments/README.md) |
| Benchmark reports | [Recorded benchmarks](benchmarks/README.md) |
| Post-quantum round five proposal | [Faster native proof generation, CPU profiles and acceptance tests](post-quantum-round5.md) |
| Post-quantum round four | [Worker capacity](experiments/2026-12-13-pq-worker4/README.md), [IC crossover](experiments/2026-12-13-pq-ic4/README.md), [proof scratch](experiments/2026-12-13-pq-proof4/README.md), [XMSS signing](experiments/2026-12-13-pq-xmss4/README.md), [ML-DSA](experiments/2026-12-13-pq-mldsa4/README.md), [browser](experiments/2026-12-13-pq-browser4/README.md), [packaging](experiments/2026-12-13-pq-packages4/README.md) |
| Post-quantum work after round three | [Priorities, owners and acceptance tests](post-quantum-round4.md) |
| Post-quantum round three | [Off-chain proving](experiments/2026-12-13-pq-prover3/README.md), [IC verification](experiments/2026-12-13-pq-verify3/README.md), [direct signatures, heap delta and crossover](experiments/2026-12-13-pq-ic3/README.md) |
| Wasm scratch and checkpoint pressure | [Direct signature batches](experiments/2026-12-13-scratch-direct/README.md), [proof verification](experiments/2026-12-13-scratch-proof/README.md), [memory controls](experiments/2026-12-13-scratch-controls/README.md), [scheduler accounting](experiments/2026-12-13-scratch-delta/README.md) |
| Post-quantum round two | [Direct verification, proof crossover and X-Wing](benchmarks/2026-12-13-pq-round2.md), [IC qualification and profiles](experiments/2026-12-13-pq-ic2/README.md) |
| Post-quantum signatures | [Direct and proof verification](benchmarks/2026-12-13-post-quantum.md), [SIMD128 profiles](experiments/2026-12-13-pq-ic/README.md) |
| Algorithm inventory and source assessment | [Inventory](inventory.md) |
| Hash and symmetric primitives | [Hash and symmetric research](hash-symmetric.md) |
| Curves and HPKE | [Curves and HPKE](curves-hpke.md) |
| Secp256k1 and batch verification | [Secp256k1](secp256k1.md), [batch verification](batch-verification.md) |
| Alternative designs and security assumptions | [Alternatives](alternatives.md), [HSS randomness](hss-rand-2026.md) |
| Historical selected configurations and costs | [Benchmark selections](BENCHMARKS.md), [best recorded paths](best.md) |
| X25519 SIMD source and qualification | [X25519 research](x25519-simd128/research.md) |
| Measurement method | [Measurement](measurement.md) |

Titles and words such as “current” or “best” apply to the recorded revision.
They do not qualify a relocated library or a newly built artifact. Source
snapshots already retained with an investigation remain historical material;
new run output belongs in ignored temporary directories.
