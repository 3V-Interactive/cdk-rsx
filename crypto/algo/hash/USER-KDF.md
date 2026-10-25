# Fixed user-key derivation protocols

These are proposed new protocols for deriving a 32-byte user key from already
available secret material. They do not produce RFC 5869 HKDF outputs or implement
the RFC 9180 HPKE key schedule. Existing protocol consumers must keep their
specified KDF. No password stretching or low-entropy-secret protection is added.

The primary construction is exactly standard
`BLAKE3.derive_key("rsx.user-key.v1", secret_material32 || user_id32)`.
The context is the 15 literal UTF-8 bytes shown, without a terminator. Both input
fields are exactly 32 bytes, secret first; output is exactly 32 bytes. Caller
code supplies an already canonical binary user identifier. No variable-width
text, principal encoding, length guessing or ambiguous concatenation is used.
Changing the domain, field widths or order defines a different protocol.

`user_kdf::Blake3UserKey::prepare_public_domain()` computes only the public
derive-context hash. `fixed_public_domain()` instead uses its checked constant:
`689195c7a6e31f2226263310d8e6c5bbf85e5c6c204c9467255bcd2b3468ef50`.
This is `hash_derive_key_context(domain)`, never ordinary `hash(domain)` and never
a secret key. The official [BLAKE3 API](https://github.com/BLAKE3-team/BLAKE3/blob/1.8.7/src/hazmat.rs)
explicitly permits retaining this public context hash, including hardcoding it.
The native example reproduces the bytes and tests independently verify them.

Each `.derive()` constructs one exact 64-byte stack input and uses the selected
upstream compression backend with standard material/start/end/root flags and
counter zero. `.derive4()` constructs four independent 64-byte stack inputs and
calls the existing four-lane kernel; it never hashes a concatenation of users.
Owned material buffers and scalar chaining state are explicitly wiped. Callers
own their input and output copies; compiler temporaries are not covered by a
complete-erasure promise. The object retains only the public domain context.

The secondary alternative is explicitly a uniform-master PRF:
`BLAKE3.keyed_hash(uniform_master32, "rsx.user-key.v1" || user_id32)`.
Its message has exactly 47 bytes. The master must already be a high-entropy,
uniform 32-byte key; raw encoded X25519 shared secrets are not assumed uniform.
`blake3_uniform_master_user_prf` and its four-user counterpart implement this
different keyed-hash protocol. They are not interchangeable with derive-key,
HKDF or HPKE. No master-derived context is prepared in an earlier call.

The [official specification](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.tex)
defines the two-stage derive-key mode, single-chunk root flags, keyed mode and
KDF usage. The [official README](https://github.com/BLAKE3-team/BLAKE3/tree/1.8.7)
describes public application contexts and non-password key material. No new
compression algorithm, SDK behavior or allocator is introduced here.

## Measurement contract

`bench/cases/src/user_kdf_blake3.rs` stages only raw synthetic IKM/ID values and
independent expected answers. All scalar/four-way paths construct their material
inside `run`, retain every complete output and check all users after timing.
Case size must be 32, the canonical user-ID width shared with HKDF619. Actual
derive-key material remains 64 bytes (IKM32 || ID32), and actual batch is 1..500;
N100 is the primary population.
The driver sees one grouped invocation for exactly N logical user derivations.
Four-way tails execute the remaining users individually, without duplication.

Primary `distinct-secret` cases use independent synthetic preexisting 32-byte
material representative of X25519 outputs. No X25519 calculation is measured or
claimed. Secondary `shared-master` cases use one common raw master with varying
IDs. The PRF cases are a separate uniform-master protocol interpretation; public
deterministic fixture values do not constitute production entropy.

Fixture bytes exactly match the HKDF619 user-key cohort: xorshift13/7/17 emits
each low byte from seed `(seed ^ 0xc127893e568b23a9) + index` with wrapping u64
arithmetic for distinct secrets, or index zero for a shared master. ID bytes
0..8 contain the big-endian fixture seed, bytes 8..24 are zero, and bytes 24..32
contain big-endian `index+1` when `distinct=true`, otherwise one.

`fresh-context` hashes the public domain for every user. `domain-in-call` hashes
it once inside every measured call; the SIMD variant includes that same work.
Only `fixed-public-domain` variants exclude runtime domain hashing, by using the
validated public build-time constant. No user result, secret-dependent prefix,
master schedule or validated user context is cached across calls. Actual IC
instruction/page qualification remains separate from native correctness checks.
