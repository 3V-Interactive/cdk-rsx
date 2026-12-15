# Algorithm families

Each family is an independent reusable crate. Its README owns API, source
provenance, variants, validation and vector coverage. Benchmark fixtures and
upstream comparison adapters belong in the root [crypto benchmark](../../../../benches/crypto/README.md),
separate from the default algorithm APIs. Borrow inputs and caller-provided output; avoid concatenation and large
temporary buffers when a streaming or in-place construction suffices.

| Folder | Algorithms |
| --- | --- |
| [hash](../hash/README.md) | SHA-2, [SHA-256 SIMD APIs](../hash/docs/sha256.md), Ethereum Keccak-256, streaming SHAKE128/256 and SIMD128 pairs, BLAKE3, BLAKE2s, HMAC and HKDF |
| [`ethereum`](../ethereum/README.md) | EIP-712 digest/word helpers, Ethereum addresses and standard ECDSA public-key-hint verification |
| [`aes`](../aes/README.md) | Borrowed AES-128 blocks: portable fixslice32, Boolean SIMD128 and optional narrow SIMD under its supported-engine assumption; explicit public-zero-key owner |
| [`prg`](../prg/README.md) | Caller-seeded ChaCha stream and independent-secret batches; separate 8/12-round game profiles and 20-round control |
| [symmetric](../symmetric/README.md) | ChaCha/HChaCha, Poly1305, AEADs, AES and Ascon |
| [secp256k1](../secp256k1/README.md) | ECDSA, Schnorr and explicit arithmetic experiments |
| [batch](../batch/README.md) | Exact independent signature verification and explicitly experimental weighted/radix batch certificates |
| [curves](../curves/README.md) | X25519 and Ed25519 |
| [hpke](../hpke/README.md) | DHKEM and HPKE compositions |
| [rsa](../rsa/README.md) | RSA-PSS-3072 fixed-exponent verification |
| [mldsa](../mldsa/README.md) | Pure ML-DSA-44, explicit hedged and deterministic signing, streamed and prepared verification |
| [slhdsa](../slhdsa/README.md) | Pure SLH-DSA-SHAKE-128s verification, fixed and paired WOTS+, optional key generation and signing |
| [lean-sphincs](../lean-sphincs/README.md) | Experimental leanVM signatures, bounded key usage and WOTS+C |
| [lean-xmss](../lean-xmss/README.md) | Experimental leanXMSS verification, including independent paired signatures |
| [xwing](../xwing/README.md) | Experimental X-Wing draft 11 using ML-KEM-768 and X25519 |
| [mlkem](../mlkem/README.md) | ML-KEM-512/768 |
| [`saber`](../saber/README.md) | LightSABER/SABER KEMs, scalar and SIMD128 polynomial backends |
| [fourq](../fourq/README.md) | Research-only FourQ ECDH |
| [`garbled-circuit`](../garbled-circuit/README.md) | Honest-execution Free-XOR/Half-Gates functions, private BLAKE3 XOF and a fixed equality correctness fixture; OT qualification is separate |
| [`private-los`](../private-los/README.md) | Build-time public-map LOS circuits and a staged generic garbler/evaluator; no OT or full private protocol |

The [TODO](../TODO.md) records unimplemented variants. Empty scaffolds are not
implementations and must not be reported as completed algorithms.
