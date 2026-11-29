# Pinned ed25519-dalek prepared signing helper

This is the complete published `ed25519-dalek` 2.2.0 crate, including its original
BSD-3-Clause license. `upstream-source.json` records the published archive hash,
upstream revision, all original file hashes, changed file hashes and the exact
patch hash. Apply `exact.patch` with `patch -p1` from the original crate archive.

The original prepared-signing patch changed two upstream files:

- `Cargo.toml` adds an empty workspace and points normal/development curve25519
  dependencies at the adjacent pinned `../curve25519-dalek` source. Versions,
  dependency features and package identity are unchanged.
- `src/signing.rs` factors the existing `raw_sign_byupdate` body into
  `raw_sign_byupdate_bytes`, whose public-key input is the compressed bytes it
  already hashed. Existing signing calls pass `verifying_key.as_bytes()`.
  `ExpandedSecretKey::sign_prepared` calls the same implementation using the
  immutable compressed public key bound to a prepared secret. No point
  decompression is needed for this already checked association. All nonce
  generation, hashing, scalar multiplication and signing arithmetic retain the
  original code. This helper does not add cryptographic formulas.

The plugin must create the expanded secret and compressed public key together
from the same seed and protect the association from modification or forgery.
Permitting an attacker to choose the public key for an existing expanded secret
can reveal the secret scalar. The helper's Rust documentation states this
requirement. Ordinary Ed25519 requires the SHA-512 digest type.

A prepared secret contains the canonical **already reduced** scalar (32 bytes),
nonce prefix (32 bytes), and compressed public key (32 bytes). Restore the scalar
with `Scalar::from_bytes_mod_order` (which leaves canonical bytes unchanged),
or with `Scalar::from_canonical_bytes`, and initialize `ExpandedSecretKey` from
its public scalar/prefix fields. Do not pass the stored scalar through
`ExpandedSecretKey::from_bytes`, which would clamp it again. The `zeroize` feature
continues to clear the temporary `ExpandedSecretKey` on drop. It does not erase
immutable Motoko heap payloads, caller-owned seeds, or all compiler/hash
intermediates.

The standalone `audit/prepared-comparator` resolves untouched registry crates
and these path crates as separate Cargo package identities. It checks 6,380
prepared/restored table results against the original algorithm, including all
torsion classes and mixed-order points; checks 4,640 canonical field encodings;
and compares 576 exact direct/prepared signatures over 32 seeds and 9 message
lengths, with 576 cross-verifications. Seven explicit regressions reject the
incorrect `(-k mod L)A` substitution. The prepared secret roundtrip restores the
stored scalar without clamping.

Run both configurations from this directory:

```sh
python3 audit/prepared-comparator/run.py --bits 32
python3 audit/prepared-comparator/run.py --bits 64
```

The runner pins the serial backend, keeps Cargo build output outside this
source tree, and records source/lock/configuration hashes with the results.
Build products must remain outside `runtime/`, which the plugin builder hashes.
Native comparison costs are not PocketIC instruction measurements. This patch
has regression tests and independent source review, but no external
cryptographic audit.

## Test fixtures in the Cargo archive

The SDK package includes both complete test corpora from the upstream 2.2.0
source revision recorded in `upstream-source.json`. The integration tests
embed the corpora at compile time and run from the packaged archive.

| Fixture | Rows | SHA-256 |
| --- | ---: | --- |
| [`TESTVECTORS`](https://github.com/dalek-cryptography/curve25519-dalek/blob/8016d6d9b9cdbaa681f24147e0b9377cc8cef934/ed25519-dalek/TESTVECTORS) | 128 | `8d1798de73fe5b7fbd5c4965a5557898fffaa58ac79d1a1296ac917ccaaa9273` |
| [`VALIDATIONVECTORS`](https://github.com/dalek-cryptography/curve25519-dalek/blob/8016d6d9b9cdbaa681f24147e0b9377cc8cef934/ed25519-dalek/VALIDATIONVECTORS) | 914 | `1cd3a723d7f0076e88b9ffbb0c81a3832f3684968aab6167caf19d0abd201071` |

Dalek's signing tests credit `sign.input.gz` and the original Ed25519 corpus.
The validation fixture originates in the C2SP CCTV project. The published
package carries its source license as `LICENSE-CCTV`.
[Ed25519 corpus](https://ed25519.cr.yp.to/python/sign.input) ·
[CCTV source and license](https://github.com/C2SP/CCTV/tree/5ea85644bd035c555900a2f707f7e4c31ea65ced/ed25519vectors)
