# Secret32 batch benchmark integration

Apply the library API patch first:
`/dev/shm/gc-prg-batch-r3-20261031/fill-secrets.patch`.
Then apply `bench-integration.patch` at `/srv/shared/code/newstack` after the
root build owner finishes its current source snapshot/build. This lane changed
only scratch files and did not use Cargo, build caches or servers.

The patch changes nine benchmark files:

- `canister/src/secret_batch.rs`: new explicitly named batch fixture, bounded
  full-byte probe, 51-case corpus and upstream-oracle checksum adapter.
- `canister/src/api.rs`: fresh SecretBatchCase/Record/Probe DTOs.
- `canister/src/lib.rs`: fresh probe_secret_batch update, same existing 32 KiB
  XOF_LIMITS, and request/maximum-response Wire roundtrip tests.
- `canister/src/fixture.rs`: append the private boxed batch work owner and route
  only the new case suffix to it. Existing kernel implementations stay intact.
- `canister/src/bin/reference.rs`: append nine native rows and derive the new
  probe expectation from existing independent upstream framing/core blocks.
- `matrix.mjs`: append g079..g087 and add byte/count cohort splitting.
- `matrix.test.mjs`: update expected total to 88 and check new rows/cohort bounds.
- `run.mjs`: require the new actor method, run and retain its full-byte probe,
  and label the distinct one-call batch cost contract explicitly.
- `run.sh`: include the three new suffixes in the existing game-simd selection.

No Cargo manifest, feature, package resolution, algorithm code, original stream
probe or existing oracle is changed. `game_prg.rs` is byte-identical. The old
50-case corpus, its request/response schema, output bytes and position checks
are untouched. The new endpoint is separate and statically typed.

## Cost and oracle contract

The new names are `<profile>.batch-secret32`, for the existing three profiles,
and actual batches 1/100/1000. They are appended after the prior 79 populations;
all prior matrix row fields and labels g000..g078 compare exactly. The 52
blocked OT/protocol definitions remain unchanged.

Each batch fixture prepares the same session seed/frame as the old stream loop.
Its expected outputs are staged through separate ordinary query streams. Its
output is one packed `Vec<[u8;32]>`, allocated/zeroed before the body counter.
The timed kernel makes exactly one call to Session::fill_secrets for all N
independent query identities 0..N-1, then exposes the complete output through
black_box. Session preparation, expected-output generation, post-counter
checksums and complete-output equality checks remain outside body timing.
The new name reports this batching contract separately from the old per-stream
construction/fill/drop cases; it is not a replacement measurement for them.

The native reference uses `game_prg::oracle_checksums` through the old
`.secret32` case name. That oracle builds BLAKE3 key material independently and
uses pinned upstream RustCrypto ChaCha core blocks, never the new batch API.
Every new report is also asserted equal to the already-created old stream row's
whole checksum and all per-secret checksums. The new rows are appended only
after every original native row has been produced.

For the new full-byte corpus, native reference expectations call that same
upstream block oracle independently for every legal query at counter zero.
Range-overflow expectations contain only the original 0xa5 output bytes. Native
probe execution must match every expected byte/verdict/canary before JSON is
emitted. `first_query` is serialized as a decimal string and converted to BigInt
by the host before Wire encoding. The host requires probe_secret_batch in its
method list, compares every byte, acceptance verdict and both canaries, and
retains the new trace/capture under correctness.json. Fresh references and
artifacts with this endpoint are required; no compatibility reader is added.

## Probe bounds and coverage

There are 17 cases for each profile, 51 total and 21,696 output bytes, fitting
one cohort below 64 cases and 24 KiB payload. The endpoint admits count<=128,
output_offset<=31, at most64 cases and at most24 KiB aggregate output. Both
request and response retain the existing 32 KiB Wire bounds and node/allocation
budgets. Oversized geometry rejects before constructing any output fixture.
The endpoint does not pre-reject query overflow: the actual library API must
reject it atomically, and the returned 0xa5 bytes prove that result.

Coverage includes 42 accepted cases, nine overflow cases retaining960 bytes,
27 partial final SIMD groups, three empty calls at u64::MAX, full four-query
groups, 128-secret calls, u32 query low/high carry, legal ranges ending exactly
at u64::MAX, varying purpose bytes, and unaligned output offsets. The probe
allocates prefix/suffix canaries and uses safe as_chunks_mut<32> to borrow its
inner output as exact typed secrets, without unsafe casts.

## Checks completed here

- Eight host matrix tests pass.
- Node syntax check passes for run.mjs; bash syntax check passes for run.sh.
- Pinned rustfmt successfully parses/formats changed Rust files.
- `preservation.mjs` deep-compares all 79 original matrix records and all52
  blocked definitions, and hashes untouched original Stream/AES/XOF sources.
- `verify_geometry.py` parses the exact Rust tuple corpus, proves its output
  bounds and active/inactive query ranges, and records all51 cases.

These checks do not compile or execute Rust. The new Rust Wire roundtrip test,
native reference's independent assertions and actual installed-Wasm probes
must run under the root build owner before any qualification or cost claim.

Suggested root checks use the existing pinned environment and private target:
`cargo test --manifest-path crypto/Cargo.toml -p cdk-rsx-crypto-prg --locked --offline`,
`cargo test --manifest-path crypto/Cargo.toml -p cdk-rsx-crypto-gc-bench --lib --locked --offline`,
then rebuild native reference and the canonical canister as usual. The nine-row
selection is the three comma-separated IDs ending `.batch-secret32`; every
selected N is an actual operation count and has its separate harness rows.
The host now adds one correctness trace per run. Full native/IC validation and
measurement remain unperformed by this lane.
