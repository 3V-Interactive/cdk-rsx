# Batch-selected peer integer widths — 30 October 2026

Candidate source starts from factory `4287cf9c` and an independent SDK worktree
at `74b4e6c93212dd927525aeb70a293509b557fb8d`. SDK source is unchanged; only
`.rustup` and `.cargo-home` are linked caches. This is a fresh-install peer-byte
contract experiment, with no decoder for the replaced format.

The existing peer sizing pass ORs the sequence, reader and ID values across the
batch, then selects one little-endian width per field. Sequence and ID select
1/2/4/8 bytes and reader selects 1/2/4. A one-byte `integer_widths` field follows
`frame_count` in the generated BatchPacket header. Its low two bits encode
`log2(sequence width)`, the next two reader, and the next two ID. High bits and
the reader-width-eight code reject before row reads. There are 48 valid codes.

Each packed row starts with sequence, reader and kind, followed by ID except
for Notify. Generated typed variant fields follow that prefix. Their relative
layouts are request 23 bytes (expiry flag/time, principal lengths, three
cumulative ends), reply 8, expired 4, notify 14 and event 4. Exact principal
tails and the separate payload partition remain unchanged. Field widths are
batch choices rather than per-integer varints, so decode uses one bounded
1/2/4/8-byte integer read without a continuation loop. The complete u64/u32
domains remain representable. Arbitrary Nat application payloads are untouched.

No persistent types, request bodies, operation identities, reply matching,
expiry decisions, transport retries, frame count/size admission or business
handlers change. The receiver still validates every row's kind, fixed extent,
principal lengths, expiry flag and monotone cumulative payload ends before
admitting any frame. Accepted fields still enter the final retained chunk only
after ordinary authentication/admission. The packet-allocation lane's retained
owner logic is untouched.

Tests retain all malformed-row, exact principal-length, lazy-copy, retained
owner, segment and acknowledgement checks. Added coverage crosses every width
transition, zero and full integer maxima for all five row kinds, pins generated
variant-field positions and rejects every invalid width code before row reads.
A small independent request byte vector pins the new producer contract.

Static `rustfmt` and `git diff --check` pass. Native qualification and actual
Wasm/Heavy16 are pending the root-owned target lease. Intended gates:

```sh
source tools/env.sh
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-reactor --features tripwire --locked --offline --lib
cargo test --manifest-path rrt/Cargo.toml -p rrt-fourcans-canister --features tripwire-workload --locked --offline --lib
```

The Fourcans producer corpus is unchanged by this candidate; only the outer
peer batch/row contract changes. A performance claim requires matched Heavy16
instructions, charged cycles, exact work, latency, memory and artifact size.
The frozen selected baseline has 82,695,510,009 instructions, 350,570,464,018
charged cycles and a 3,644,159-byte Wasm. No measured result is claimed here.
