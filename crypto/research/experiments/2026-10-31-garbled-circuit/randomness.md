# IC randomness and private garbling seeds

Checked 31 October 2026. The current benchmark uses reproducible public seeds;
the reusable Rust core accepts a caller-supplied 32-byte seed. It does not call
the IC, and no IC entropy adapter has been wired into this benchmark. This note
does not change its seeds, golden outputs, or performance population.

The [IC interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-method-raw_rand)
defines `raw_rand : () -> (blob)`: canisters receive 32 pseudorandom bytes,
with a fresh result per invocation that is unknown when the call is submitted.
It is an asynchronous management-canister call, unavailable through external
ingress or ordinary queries. The [randomness documentation](https://docs.internetcomputer.org/concepts/verifiable-randomness/#the-random-tape-and-raw_rand)
explains that the request obtains randomness from the following execution round.
Threshold cryptography and the subnet's fault assumptions support unpredictability
and resistance to bias; these are not guarantees of secrecy after generation.
The API returns bytes, without a separate per-draw VRF proof in its result.

The local replica source distinguishes the random tape used by execution from
the beacon used for consensus purposes. A tape is a threshold-signed height and
replica version; its signatures are validated. Batch delivery hashes the tape
into round randomness. The scheduler derives a ChaCha20 CSPRNG with an
`ExecutionThread` domain, and `raw_rand` draws 32 bytes from it. This is a
round execution stream, **not a derivation using a private per-canister key**.
Every executing replica has the tape and computes the same result. Inference
from this deterministic path: knowing the tape, derivation and draw position
is sufficient to reconstruct a draw. Hashing public beacon or tape bytes,
session IDs and query counters cannot turn them into secret entropy.

The [official confidentiality guidance](https://docs.internetcomputer.org/guides/security/miscellaneous/#data-confidentiality-on-icp)
states that subnet nodes can read canister memory and messages, while ordinary
clients see only data exposed to them. Thus `raw_rand` can supply unpredictable
seed material kept private from peer canisters and ordinary clients **under
trust in the hosting replicas, authorized canister code/controllers, and their
non-disclosure of the value**. It does not satisfy a stronger requirement that
the seed remain secret from a hostile hosting node, or from an observer who
obtains the tape and execution details. Consensus integrity tolerating a faulty
minority does not imply confidentiality from that minority. The
[current security model](https://docs.internetcomputer.org/concepts/security/)
also distinguishes replica integrity from data confidentiality; this review
does not assume any particular subnet has qualified hardware confidentiality.

For this garbled-circuit requirement, “verified randomness” therefore needs both
questions answered: is the draw unpredictable and correctly generated, and from
whom must the seed remain secret? `raw_rand` addresses the first within the IC
security model. It is not an unconditional private seed source. The public-seed
benchmark measures kernels and supplies no input-privacy claim.

Local source evidence comes from read-only `/srv/shared/ic`, HEAD
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`, with working-tree modifications.
These file hashes identify the inspected code; they do not identify a measured
PocketIC binary or establish its randomness qualification.

| Source | Evidence | SHA-256 |
| --- | --- | --- |
| [random_tape_maker.rs](/srv/shared/ic/rs/consensus/src/consensus/random_tape_maker.rs:126) | Threshold-sign tape content; next-round scheduling rationale at file start. | `a4ea9f717db82d08e1e075aa8c2f537b3f3f2a8a86caae75f33e50bafb3f05f1` |
| [consensus.rs](/srv/shared/ic/rs/types/types/src/consensus.rs:734) | Tape content and threshold-signed carrier; low-threshold committee at line 231. | `ff4776e2081740954ef4d47e18167f1743056048a6a57a4d9f388e8145ecfe1e` |
| [validator.rs](/srv/shared/ic/rs/consensus/src/consensus/validator.rs:1643) | Validate tape signatures through `verify_artifact` at line 876. | `6ac8274902daf0692bae507ea13705dad0d594cd0fcf9e84b7aedb047255ed4d` |
| [batch_delivery.rs](/srv/shared/ic/rs/consensus/src/consensus/batch_delivery.rs:344) | Batch randomness is `randomness_from_crypto_hashable(&tape)`. | `c8f02fd7f9e1ee9f18352864fa314dc1f5c2c94a72bb736175cfb5c389227b80` |
| [hash.rs](/srv/shared/ic/rs/types/types/src/crypto/hash.rs:463) | Deterministic tape-to-32-byte conversion. | `871e27e95edab6c321fb24d93ef2da5648d5438aa31a93f72e08ce2cb00af90b` |
| [prng/lib.rs](/srv/shared/ic/rs/crypto/prng/src/lib.rs:43) | Domain-separated seed derivation and ChaCha20 stream. | `1654aed8b72678b410e7365d7186eb902950534cb0c7915794f516bc800c2ba0` |
| [scheduler.rs](/srv/shared/ic/rs/execution_environment/src/scheduler.rs:1390) | Round CSPRNG initialization; queued requests consume it at line 1542. | `f4d47cc8344940ab9759add6e7ba1ee5e47a35f397da1d9a51139e18ae59b69b` |
| [execution_environment.rs](/srv/shared/ic/rs/execution_environment/src/execution_environment.rs:1363) | `RawRand` handler fills and Candid-encodes a 32-byte buffer. | `2b447af8fa7f23ae5bff83388f33ef96a7a0523697a824fc9a2c1133ad4c6f72` |
