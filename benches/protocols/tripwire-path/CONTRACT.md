# Wire and Tripwire input-path contract

This harness fixture compares two separately prepared wasm64 images with the
same ordinary SDK executor, guards and empty Store root. Select exactly one
`wire` or `tripwire` feature. No Candid, storage operations or persistence claims
belong to this compute experiment. The build owner records the exact SDK source
and canonical artifacts; this fixture makes no claim about another revision.

Both images expose three synchronous updates: `compute`, `reject`, `prefix16`.
All use a 2 MiB request cap. Their logical request is
`{user_id:u64, nonce:u64, body:bytes}` with a maximum 1 MiB body. Their reply is
`{accepted:bool, nonce:u64, len:u64, first:u8, middle:u8, last:u8}`. Empty selected
buffers return zero for all three sample bytes. Middle is at `len / 2`.
Tripwire request/reply bytes use actual generated message schemas and builders;
fixed replies encode into a stack array. Wire uses normal typed methods and a
Serde byte adapter for the body. The host verifies every reply field.

## Profiles

- `compute`: Wire copies the encoded IC argument into ordinary SDK input storage,
  then decodes an owned body Vec. Tripwire reads its fixed area and copies the
  complete body directly into one final transient Vec using
  `BytesView::read_in(std::alloc::Global)`. The IC source initializes reserved
  capacity directly; its exact initialized destination span is checked before
  publication. The earlier zero-initializing implementation is retained as a
  separately pinned baseline, without changing its historical receipts. Each
  passes its complete owned body to the same minimal consumer.
  The consumer returns length plus first/middle/last bytes. It does not scan,
  hash or algorithmically consume every byte. This isolates full-copy/input
  preparation followed by three selected accesses, not a full application
  algorithm. Native SourceSpy tests verify all copied bytes outside timed calls.
- `reject`: `user_id=0` returns `accepted=false` and zero length/sample bytes.
  Tripwire rejects from the fixed area without selecting or copying the body.
  Ordinary Wire still admits and decodes the complete typed request first.
- `prefix16`: accepted requests inspect only the first `min(body.len,16)` bytes.
  Wire operates on its decoded body; Tripwire reads this selected range into a
  fixed 16-byte workspace. Reply length/sample bytes describe only that prefix.
  This profile is supplementary selective access, not full-body consumption.

Each profile runs body sizes 0, 32, 128, 512, 4096, 32768, 262144 and 1048576.
Bytes at index i are `(i*17 + (i>>8)*29 + 3 + seed) mod 256`.
For recorded repetition r=0..7, seed=`(size_index*31 + profile_index*17+r) mod256`
and nonce cycles through 0,1,127,128,255,256,2^63,2^64-1. Accepted user_id is 42.
The single excluded warmup per codec uses compute, 32 bytes, nonce73, seed239.
No additional warmups or synthetic checks run on installed canisters.

## Proof and measurement

Native fixture tests compare the complete copied Tripwire body to independently
supplied source bytes for every size, verify SourceSpy ranges, and reject
truncated fixed areas, request limits and selected payload bounds. These are
outside the timed path. The single body uses the exact remaining message bytes,
without an offset/length pair or a format prefix.
Wire native tests check complete byte-adapter encode/decode and input truncation.
Timed responses deliberately contain only the minimal consumer's selected bytes.

For each profile/size cohort, submit eight physical updates per codec, rotating
codec order per repetition. Keep cases cohort-major to preserve between-call
reuse. Complete replicated instructions, recorded page access/dirty fees,
request/reply lengths and exact trace receipts are retained for every sample.
No body counter or subtraction stands in for whole-call cost. Host encoding and
validation happen outside the measured guest interval. Report mean/min/max and
exact totals for each cohort; first repetitions remain visible rather than being
silently discarded. Trace any discarded attempts explicitly and fail the run if
one submitted sample is not exactly one physical committed update.

Use the pinned 6a9a75 PocketIC helper with a short RAM temporary path. The runner
owns and closes its server. The root build/run owner alone starts Cargo, builders
and servers. The runner checks frozen canonical artifact/source receipts and
loads the official Wire runtime from the selected Wire artifact. Tripwire layout
metadata comes from the native generated schema helper, without a public schema
endpoint. Preserve payload hashes and recipe seeds, not megabyte JSON bodies.
