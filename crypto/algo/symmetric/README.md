# Symmetric building blocks

This `no_std` crate offers allocation-free caller-buffer APIs for ChaCha20 and
HChaCha20, raw Poly1305, AES-128/256 blocks, GHASH/POLYVAL, ChaCha20-Poly1305,
XChaCha20-Poly1305, AES-128/256-GCM, AES-128/256-GCM-SIV, and final-standard
Ascon-AEAD128. Final Ascon Hash256, XOF128 and CXOF128 share its permutation.

AEAD wrappers own prepared keys. `seal(nonce, aad, body)` returns a detached
16-byte tag; `open(nonce, aad, body, tag)` returns `Ok(())` only after
authentication. Authentication errors clear the complete body, including
ciphers whose upstream APIs would otherwise preserve ciphertext. Length
preflight errors return `MessageTooLong` before touching the body. Callers parse
after success and supply nonces according to the selected algorithm's requirements.
No API obtains randomness or manages application replay.

Every pinned AEAD wrapper exposes `MAX_BODY_BYTES`, `MAX_AAD_BYTES` and a pure
`validate_lengths(body_bytes: u128, aad_bytes: u128)` admission check. Bounds
apply to the detached body, so the separate tag never increases body capacity.
Nonce sizes remain enforced by array types. AES-GCM accepts at most `2^36-32`
body bytes as required by SP 800-38D; its pinned backend supports only `2^36`
AAD bytes, below the standard's `2^61-1` byte limit. AES-GCM-SIV accepts `2^36`
body/AAD bytes per RFC 8452. ChaCha20-Poly1305 and XChaCha20-Poly1305 support
`2^38-128` body bytes with this pinned backend and `2^64-1` AAD bytes. The body
limit is 64 bytes below RFC 8439's `2^38-64` limit: `chacha20 0.9.1` excludes
its final counter block. This explicit backend restriction prevents the pinned
AEAD's infallible stream call from panicking in its formerly admitted last
63-byte range. The standalone scalar ChaCha primitive retains its full counter
range; this change does not redefine the RFC algorithm.

`ChaCha20Key` retains decoded key words; the standalone block and in-place XOR
APIs use the same standard scalar rounds. Counter exhaustion is rejected before
mutation. `chacha20_xor_reference` retains RustCrypto's independent control.
`Aes128Key`/`Aes256Key` retain round keys and borrow complete caller blocks into
the upstream parallel backend. Raw GHASH/POLYVAL accept whole 16-byte blocks
without adding AEAD framing or padding.

`Poly1305Key` is a key-equivalent prepared context, not permission to reuse a
one-time key. Independent messages require fresh derived Poly1305 keys. The
repeated-context benchmarks use public fixtures only. Tag checks use a full
constant-time comparison. Enabled upstream erasure features and owned-key
drop erasure do not promise erasure of all caller copies/compiler temporaries.

## Sources and variants

RustCrypto pins reproduce the existing qualified source family: ChaCha20
0.9.1, Poly1305 0.8.0, ChaCha20Poly1305 0.10.1, AES 0.8.4, AES-GCM 0.10.3,
AES-GCM-SIV 0.11.1, POLYVAL 0.6.2 and GHASH 0.5.1. All disable default features.
AES uses constant-time fixslicing on portable wasm64; no secret-indexed table
backend is introduced. Registry source identities, VCS pins and MIT/Apache
licenses are in `provenance/rustcrypto.json` and adjacent license files.
Scalar ChaCha code is adapted from its pinned upstream software/XChaCha sources,
with unchanged 20-round algorithm and explicit caller-buffer bounds.

Ascon is mechanically adapted from the CC0 official `ascon/ascon-c` reference,
commit `446347f21b209f3921c65ece70027c366cbe1693`, implementing NIST SP 800-232
(August 2025). This uses final IVs and little-endian bytes, without an old v1.2
adapter. `provenance/ascon.json` pins the source files and selected official
KATs; the original CC0 license/reference files are retained. The named
`seal_unrolled`/`open_unrolled` methods are an optimization candidate with the
same standard permutation and outputs. The compact round loop remains the
default until actual IC measurements select a winner.

## Validation and measurements

Tests contain RFC 8439 ChaCha/Poly1305/AEAD, the established HChaCha/XChaCha
draft vectors, FIPS AES block vectors, NIST GCM and RFC 8452 GCM-SIV vectors,
and official final Ascon AEAD/hash/XOF/CXOF KAT selections. Both Ascon
permutation variants run the same KATs. Boundary and tampering tests check
partial blocks, changed AAD/tags/ciphertext, complete failure wiping, counter
exhaustion and unchanged output after invalid customization.
Pure length tests exercise maximum/minimum/rejected huge lengths without large
allocations. Small-buffer seek probes verify the pinned ChaCha and XChaCha
stream backend's actual final usable block and non-writing overflow rejection.

`../../bench/cases/src/symmetric.rs` compares fresh/prepared keys and the Ascon
permutation candidate. All caller buffers are allocated at setup. In-place
timing includes restoring the buffer; `symmetric-buffer-copy` exposes that
control. Checks after timing compare every output byte and expected status.
Existing AEAD cases replay their fixed key/nonce/AAD/plaintext fixtures across
calls. With `distinct=false`, the cohort repeats that tuple too. Their
fresh/prepared names describe key-context construction, not fresh messages.
The additional `*-records` seal cases require `distinct=false` and use one
prepared key with record-specific input/AAD. Their 96-bit counter prefixes are
unique across records and successive driver cohorts, including warmups. All
nonce widths preserve that prefix. Matching expected ciphertexts and tags are
computed after timing for the current counter. Rolled and unrolled Ascon
record cases remain explicit candidates with the same inputs and counters.
Raw block cases require complete input blocks and report preparation errors for
other sizes. No historical measurement is a fresh qualification here.
