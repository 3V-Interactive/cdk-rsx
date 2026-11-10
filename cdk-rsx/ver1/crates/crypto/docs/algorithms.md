# Algorithm families

Each family is an independent reusable crate. Its README owns API, source
provenance, variants, validation and vector coverage. Benchmark fixtures and
upstream comparison adapters belong in `../bench`, not in default algorithm
APIs. Borrow inputs and caller-provided output; avoid concatenation and large
temporary buffers when a streaming or in-place construction suffices.

| Folder | Algorithms |
| --- | --- |
| `hash` | SHA-2, [SHA-256 SIMD APIs](../hash/docs/sha256.md), Ethereum Keccak-256, BLAKE3, BLAKE2s, HMAC and HKDF |
| [`ethereum`](../ethereum/README.md) | EIP-712 digest/word helpers, Ethereum addresses and standard ECDSA public-key-hint verification |
| [`aes`](../aes/README.md) | Borrowed AES-128 blocks: portable fixslice32, Boolean SIMD128 and optional narrow SIMD under its supported-engine assumption; explicit public-zero-key owner |
| [`prg`](../prg/README.md) | Caller-seeded ChaCha stream and independent-secret batches; separate 8/12-round game profiles and 20-round control |
| `symmetric` | ChaCha/HChaCha, Poly1305, AEADs, AES and Ascon |
| `secp256k1` | ECDSA, Schnorr and explicit arithmetic experiments |
| `curves` | X25519 and Ed25519 |
| `hpke` | DHKEM and HPKE compositions |
| `rsa` | RSA-PSS-3072 fixed-exponent verification |
| `mlkem` | ML-KEM-512/768 |
| [`saber`](../saber/README.md) | LightSABER/SABER KEMs, scalar and SIMD128 polynomial backends |
| `fourq` | Research-only FourQ ECDH |
| [`garbled-circuit`](../garbled-circuit/README.md) | Honest-execution Free-XOR/Half-Gates functions, private BLAKE3 XOF and a fixed equality correctness fixture; OT qualification is separate |
| [`private-los`](../private-los/README.md) | Build-time public-map LOS circuits and a staged generic garbler/evaluator; no OT or full private protocol |

The [TODO](../TODO.md) records unimplemented variants. Empty scaffolds are not
implementations and must not be reported as completed algorithms.
