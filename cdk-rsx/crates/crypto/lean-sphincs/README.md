# Experimental leanSPHINCS

This crate targets [leanVM 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_sphincs).
It is a research implementation with WOTS+C and Keccak-256. It is incompatible
with standardized SLH-DSA. Keep each signing key below the pinned limit of
**340,000 distinct messages**. Callers must account for every use across
devices and rotate keys before exceeding that limit. The scheme is stateless.

## Verify

`verify_bytes(public_key, message, signature)` checks exact lengths of
36, 36 and 5,646 bytes and returns a boolean. No allocation, IC imports,
context selection or randomness are involved. `PublicKey::from_bytes` copies
the 18-byte seed and 18-byte root. `Signature::from_bytes` borrows the entire
encoding. With these types, `VerifyScratch::verify` reuses 648 bytes for
intermediate nodes even after a failure. Stack frames for hashing and path
folding are additional. `verify_bytes_fixed` and `VerifyScratch::verify_fixed`
are comparison paths with specialized single-block Keccak padding for
58-byte and 76-byte inputs. None of these functions caches a verdict.

`verify_bytes_paired` and `VerifyScratch::verify_paired` check one signature
at a time. They pair the 16 independent FORS openings and use two Keccak
lanes for WOTS+C. A valid digit sum leaves exactly 200 hash steps per layer.
Two cursors pair positions 100 steps apart, advancing both chains until
one reaches the end of its run. A run has length at most 15, so the lanes
always advance different chains. When a chain crosses the midpoint, the
second lane starts it and the first lane later completes it.

The paired path reuses the same 648-byte scratch. Its additional local
storage includes 36 step counters and two hash inputs of 58 or 76 bytes,
plus hash state, output and compiler temporaries. Enable the `wasm-simd`
feature and target `+simd128` to use Wasm SIMD128. Native builds emulate
the two lanes. The fixed and paired verifiers use the SDK's fixed-size
Keccak for single chain or parent hashes. The ordinary `verify_bytes`
path keeps RustCrypto as an independent comparison.

For a batch, `with_workspace` borrows the first `WORKSPACE_BYTES` (648)
initialized bytes of a mutable slice. Any starting address works
(`WORKSPACE_ALIGN` is 1). A short slice returns `None` without writing or
entering the closure. The initial bytes may have any values. The nodes can
be reused after any verdict. The caller owns cleanup once the synchronous
borrow ends. Extra bytes remain untouched.

```rust
use cdk_rsx_crypto_lean_sphincs::with_workspace;

fn check_batch(
    bytes: &mut [u8],
    records: &[(&[u8], &[u8], &[u8])],
    results: &mut [bool],
) -> Option<()> {
    assert_eq!(records.len(), results.len());
    with_workspace(bytes, |work| {
        for (&(key, message, signature), verdict) in records.iter().zip(results) {
            *verdict = work.verify_bytes_paired(key, message, signature);
        }
    })
}
```

The framed digest selects 16 ten-bit FORS leaves and a 28-bit tree index.
The signature begins with an 18-byte randomizer and 16 openings, each with a
secret and ten path nodes. Layers of heights 5, 5 and 18 follow in order.
Each contains a big-endian four-byte counter, 36 chain values and the path.
All 36 high-nibble-first digits must sum to 340 separately at every layer.
The verifier checks the supplied codewords and final root. As in leanVM it
does not repeat the signer's search for a first counter or kept leaf.
Verification uses variable time on public input.

## Provenance and reproduction

The algorithm and test material come from the pinned leanVM revision above
under its [MIT license](LICENSE-leanVM). The local implementation independently
parses borrowed bytes, reuses bounded buffers and uses the SDK hash family
and RustCrypto Keccak-f rather than the leanVM prover's hash code. The
verification tests retain the known answer, reconstruct the 15 bit-flip
cases and store only the changed counters and chains of six adversarial
signatures with digit sums 339 or 341. Those six reach the expected root
if a verifier omits the corresponding sum check.

From the repository root with a clean clone of the pinned revision in
`$LEANVM`, regenerate and test with

```sh
source tools/env.sh
python3 cdk-rsx/crates/crypto/lean-sphincs/tests/vectors/extract.py "$LEANVM"
cargo test --manifest-path cdk-rsx/Cargo.toml -p cdk-rsx-crypto-lean-sphincs --locked --offline
```

## Derive and sign

`SecretKey::from_seed` requires 32 bytes from the caller's cryptographic RNG.
The caller owns and must wipe its input copy. `SecretKey::public_key` and
`SecretKey::sign` each take a mutable `SigningScratch` and reconstruct
the top tree. To share that work, call `SecretKey::prepare` once and use
`PreparedKey::public_key` and `PreparedKey::sign` while the borrow lives.
Both signing paths take a fixed 5,646-byte output buffer. They try randomizers
and WOTS+C counters in deterministic order and return an error with wiped
output on exhaustion. Never skip candidates or resume a search elsewhere.

With `wasm-simd` and `+simd128`, top and lower tree generation takes two
adjacent chain starts at a time from the original SHAKE stream. Each pair
advances the full 15 steps with the [hash crate's paired Keccak](../hash/README.md#keccak-and-shake).
The two 58-byte inputs and both 32-byte digests use zeroizing storage. Other
builds keep the scalar tree path. Opening a selected chain to its message
digit still uses the scalar path on every target.

The 37,008-byte signing buffer holds a complete height-ten subtree and eight
surrogate nodes. FORS and the two lower trees stream leaves with one pending
child per level. Scratch excludes input, output, key objects, hash state and
compiler frames. Prepared keys exclusively borrow their scratch and clear it
when dropped. The secret key, expanded PRF, derived secrets, private absorb
blocks and permutation state use zeroizing storage. This cannot guarantee
erasure of compiler-generated copies, registers, aborted executions or storage
retained by the caller.

Signing has variable-time searches, including the search from the PRF-derived
randomizer. Rejected-candidate counts may leak via timing. The fixed block
operations use RustCrypto Keccak-f or the SDK paired permutation and have
no secret-indexed lookups. This implementation has not undergone
independent side-channel review and must
remain experimental.
