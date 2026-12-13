# X-Wing hybrid key establishment

This experimental, allocation-free crate implements the KEM in
[X-Wing draft 11, section 5](https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-11#section-5).
The Internet-Draft can change. This API has no independent audit or compiled
side-channel qualification. It provides no sender authentication, transport
binding or encryption protocol. Existing ML-KEM and X25519 APIs are unchanged.

## Usage

1. Call `keygen_from_seed` with 32 fresh uniform secret bytes. Keep the seed
   protected for reopening the recipient key. Send only `pair.public.to_bytes()`.
2. Authenticate the 1,216-byte recipient key and import it with
   `EncapsulationKey::from_bytes`. The import checks the ML-KEM modulus.
   Pass 64 fresh uniform random bytes to `encapsulate_from_seed` for every
   encapsulation. The result holds the ciphertext and a 32-byte shared secret.
3. Send the 1,120-byte `Ciphertext::to_bytes()` encoding. The recipient uses
   `Ciphertext::from_bytes` and `pair.secret.decapsulate(&ct)`. For several
   ciphertexts to one recipient, `pair.secret.prepare()` additionally expands
   the ML-KEM matrix. It borrows the original key and caches no verdicts.
4. Use a reviewed protocol that authenticates the transcript and confirms
   the shared secret. A successful decapsulation alone does neither.

The seed is the only secret key encoding. Never serialize expanded keys.
The caller owns entropy, seed and output copies. The expansion buffer,
ML-KEM secret key, prepared key, X25519 scalar and shared secrets erase on
drop. Compiler temporaries, spills and caller buffers may retain copies.
The crate does not acquire randomness or use IC APIs.

For Wasm with target feature `+simd128`, enable the optional Cargo feature
`simd128` to select [ML-KEM vector arithmetic](../mlkem/SIMD128.md).
X25519 and the combiner are unchanged. The default uses scalar ML-KEM unless
another dependency enables the same backend through Cargo feature unification.
The [browser test](../../../../benches/crypto/pq/browser/README.md) and
[IC benchmark](../../../../benches/crypto/README.md) forward `mlkem-simd128`.

## Byte contract and provenance

The ML-KEM component precedes the 32-byte X25519 component in both encodings.
SHAKE256 expands the seed to 96 bytes for d, z and the scalar. SHA3-256 binds
both shared secrets, the original X25519 ciphertext and public-key encodings
and the six-byte domain label. ML-KEM implicit rejection remains in force.
This combiner is specific to the pinned construction.

This local implementation uses the [ML-KEM-768 SDK](../mlkem/README.md),
the [vendored X25519 backend](../vendor/x25519-dalek/README.md) 2.0.1
(BSD-3-Clause) and RustCrypto sha3 0.10.9 (MIT or Apache-2.0). X-Wing uses
raw RFC 7748 multiplication including zero results. The standalone SDK
agreement API separately rejects non-contributory peers. The combiner
preserves the original coordinate bytes even when the ladder masks a bit.

The [tests](tests/kem.rs) cover all three Appendix C answers, exact lengths,
the public modulus boundary, coordinate encoding aliases and the full
implicit-rejection transcript. The [extractor](tests/vectors/extract.py)
requires the exact archived text. Each test record concatenates the key
seed, public key, encapsulation seed, ciphertext and shared secret.

```bash
source tools/env.sh
d=cdk-rsx/crates/crypto/xwing
curl -fsSL https://www.ietf.org/archive/id/draft-connolly-cfrg-xwing-kem-11.txt \
  -o "$TMPDIR/draft11.txt"
python3 "$d/tests/vectors/extract.py" "$TMPDIR/draft11.txt"
cargo test --manifest-path cdk-rsx/Cargo.toml --locked --offline -p cdk-rsx-crypto-xwing
```
