# Private leanVM PCS experiment

Apply [candidate.patch](candidate.patch) at the root of
[leanEthereum/leanVM 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f).
Both patches contain context from that revision under the
[upstream MIT license](../../LICENSE-leanVM-MIT), copyright 2026 leanEthereum.
Keep that notice and the original source headers, including the credits to
[flock-core](https://github.com/succinctlabs/flock), copyright 2026 Bain
Capital Crypto, LP and Ron Rothblum, with modifications copyright 2026
Succinct Labs, Benedikt Bunz and William Wang. These private experiments
change only the native experimental prover's PCS crate.

The first patch retains a whole, aligned base codeword on the measured
AVX2 path below the original retention limit. It groups butterflies by
contiguous slab and uses smaller reusable projection tiles. It leaves
the protocol, field operations, padding, Merkle bytes and proof checks
unchanged. The extra space before the first codeword row is outside the
transform and excluded when reading openings.

[diagnostic.patch](diagnostic.patch) applies to either arm separately.
Use it only for single-request-at-a-time Linux x86-64 diagnostics with
the System allocator. It emits process CPU, allocation totals and
per-thread timings to stderr. Keep it out of throughput builds.
