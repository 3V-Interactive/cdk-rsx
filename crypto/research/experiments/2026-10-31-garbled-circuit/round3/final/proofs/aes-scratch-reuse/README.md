One bounded scratch-lifetime candidate

`scratch-reuse.patch` applies to the current main AES SIMD source whose baseline core SHA256 is `6782bf8e198fea5e421491bb7e9757c4aa8095817bce9274d4c608eeb606b46d`. `git apply --check` passes. The candidate core SHA256 is `fb3bfabfd38b88c82ccf030ec32a9544709fc1ae5c31ccfe0a2001e90a9a2f1f`. This packet contains no further algorithm or API changes.

The two `Zeroizing<State>` owners formerly constructed inside each MixColumns call now live inside `encrypt_state`. Their disjoint mutable borrows are passed through `encrypt_round` to `mix_columns`. Each invocation writes all eight `rotated` slots and all eight `sum` slots in the first loop before any second-loop use. The previous round's values cannot affect the next round. The owners remain within one synchronous kernel invocation, and their destructors wipe on return or unwind. Returning the separately guarded final AES state does not expose or extend either scratch owner's lifetime.

This removes repeated per-round construction/drop barriers from the source. It is a source-level optimization opportunity, not an IC instruction estimate. The compiler may materialize the reused arrays differently; root-owned matched measurement decides whether to adopt it.

`check_reuse.py` verifies exact source-body equivalence after the two constructors, helper signatures and scratch borrows are accounted for. Every MixColumns equation, the AES round order, generic secret-key expansion, output logic, S-box, transpose and static zero-key schedule remain identical. It then reruns the independent polynomial/OpenSSL source model while poisoning both scratch owners at each complete encryption call and tracking every per-round read/write. Results are in `research/reuse-proof.json` and `research/model-results.json`.

Validation passed:

- 19,431 modeled rounds without a scratch read before its current-round write.
- 7,680 general-key candidate AES blocks over 256 keys with widths 1/2/4/8 and reversed lanes; 512 public-zero-key blocks.
- 1,024 transpose basis bits, all 256 S-box values and 2,048 linear-layer blocks.
- All 12 frozen GC hash vectors, all 8 exact half-gate tables and 32 evaluator results.

This agent did not compile or execute the Rust candidate, run Cargo, touch main, change dependencies/lockfiles or invoke PocketIC. The supplied crate tests are unchanged. Root should rerun its existing native SIMD test corpus, actual-Wasm generic/public-zero key byte probes and matched complete updates.

Zeroize correction

The initial `vector.rs` comment and the original packet's `PROPOSAL.md` paragraph overstate the zeroize implementation by claiming an additional compiler fence. Pinned zeroize 1.9.1's blanket `Zeroize for DefaultIsZeroes` at source lines 270–277 calls `volatile_write`, and its helper at lines 734–738 directly calls `ptr::write_volatile`. The corrected statement is: it overwrites the value with a volatile whole-value zero write. The absence of an extra explicit fence does not remove that volatile write or change this candidate's erasure boundary. No complete register/compiler-copy wipe is claimed.

The full candidate includes this comment correction and refreshed provenance hashes. `comment-correction.patch` is a one-line fallback if the performance candidate is rejected; it can be applied independently. The original proposal/evidence packet was retained unchanged, and this paragraph records its correction.
