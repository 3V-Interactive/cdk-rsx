# Keccak reduction experiment

Apply [candidate.patch](candidate.patch) with the native worker overlay, or with
`git apply -p1` from the root of a disposable copy of
[leanVM at 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/experimental_prover/keccak_gkr).
The delta modifies the experimental prover's product buckets and carry-less
skip kernel. It leaves the verifier, guest, proof format and GFNI kernel alone.
The upstream code in this patch is used under the [MIT license](LICENSE-MIT).
