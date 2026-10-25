# Source and licensing

The local API wrappers, unsigned/signed bucket MSM and binary Straus control were
independently authored in the isolated native experiment and integrated here
under Apache-2.0; see [LICENSE-APACHE](LICENSE-APACHE). No author HSS, GP/PARI,
libsecp256k1 MSM, or other upstream implementation was ported into this crate.

The implementation calls the existing locally pinned k256 0.13.4 arithmetic.
The GLV candidate's narrow public-input helpers reuse that dependency's existing
scalar decomposition and endomorphism; no external MSM implementation was copied.
Its original MIT/Apache-2.0 license texts and all local integration changes stay
in [the existing vendor](../secp256k1/vendor/k256), whose source hashes are
recorded in [that family's provenance](../secp256k1/PROVENANCE.json). ChaCha20
and rand_core retain their MIT OR Apache-2.0 registry licenses and exact pins.

The BIP340 specification is BSD-2-Clause. Its code and test vectors are offered
as BSD-2-Clause OR MIT OR CC0-1.0, as recorded by the
[pinned official BIP](https://github.com/bitcoin/bips/blob/2885f13d3f37890e328683166dbcbc60b488d13a/bip-0340.mediawiki#test-vectors-and-reference-code).
The copied nineteen-row vector file uses the CC0-1.0 option. The specification
is referenced, not redistributed here. Independent ECDSA fixtures retain the
Apache-2.0 provenance of the main secp family and original Showtime experiment.

The test-only HSS precursor script is a local algebraic review reproducer under
Apache-2.0. It does not copy the author's C code. Primary 2025 author code remains
at the separately pinned MIT-licensed upstream link; no security conclusion
about the inaccessible 2026 paper is inferred from that script.
