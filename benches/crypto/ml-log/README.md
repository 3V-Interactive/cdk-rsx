# ML-DSA update and log benchmark

This disposable wasm32 canister measures where temporary writes survive an
update. The [experiment](../../../research/crypto/experiments/2026-12-13-ml-log/README.md)
reports the measured results. All keys, nonces, orders and padding are public
synthetic inputs. Use only fresh local installs. The empty Nyxus root has no
stable provider. The log exclusively owns stable memory and its key table and
cursor last for one installation.

## Reproduce

From the repository root, install the [pinned compiler](../../../docs/building.md)
and Node 24, then use an exclusive Cargo home and target and a new result tree.
The [session helper](../../minima-graph/measurement.mjs) verifies the exact
delta profiler binary. Set `POCKET_IC_BIN` to its absolute path. Use a short
temporary root for Unix sockets. Keep source archives and raw data private.

```bash
set -euo pipefail
unset LD_LIBRARY_PATH
mkdir -p tmp
P=$(mktemp -d "$PWD/tmp/ml-log.XXXXXXXX")
export CARGO_HOME="$P/home" TMPDIR="$P/temp" CARGO_TARGET_DIR="$P/target"
export CDK_RSX_BENCH_TMPDIR="$PWD/tmp"
source tools/env.sh
B=benches/crypto/ml-log
npm ci --ignore-scripts --prefix tests/pocketic
cargo fetch --manifest-path cdk-rsx/Cargo.toml --locked
cargo fetch --manifest-path "$B/Cargo.toml" --locked
cargo fetch --manifest-path "$B/Cargo.toml" --locked --target wasm32-unknown-unknown -Zbuild-std=std,panic_abort
cargo test --manifest-path "$B/Cargo.toml" --locked --offline
node --test "$B/controls.test.mjs"
cargo run --manifest-path "$B/Cargo.toml" --profile test --locked --offline --bin fixtures -- "$P/corpora"
python3 cdk-rsx/tools/build-app.py --manifest-path "$B/Cargo.toml" --package ml-log \
  --name ml-log --out-dir "$P/app" --wasm-target wasm32-unknown-unknown \
  --debug-artifacts --archive-sources --offline --locked
export CDK_RSX_WIRE_RUNTIME="$P/app/ml-log.wire.runtime.mjs"
node --max-old-space-size=6144 "$B/run.mjs" --artifact "$P/app" --fixtures "$P/corpora" --out "$P/run"
node "$B/summary.mjs" "$P/run" > "$P/summary.json"
```

For separate stable-page fees, repeat the last two commands with a fresh
output path and add `--profiles` to the runner. This enables detailed instruction
profiles on calls 12 and 13 of each captured sequence. The summary checks the
ledger against each trace and reports those two calls in `details`. Stack
detail can be truncated independently of a complete instruction ledger.

## What is compared

The [generator](canister/src/bin/fixtures.rs) signs three sets per load and a
one-pack request. It checks every signature with the upstream verifier and
builds the expected ordered log digest directly from the original values.
Each call carries two bounded Wire byte columns. Each 350-byte envelope is
a key index, a one-byte length, a Wire intent with four actions and deterministic
padding. ML-DSA-44 signs the BLAKE3 hash of the whole envelope with context
`ml-log-v1`. The signature column uses 2,420 bytes per pack. The key table is
installed separately. No encryption, wallet admission, exchange, Rechain or
cross-call nonce tracking is modeled.

The [canister](canister/src/lib.rs) uses one prepared module and the generated
`owned` request and reply codecs throughout. `copied` and `scoped` use the
experimental synchronous Tripwire source hook with those exact Wire bytes.
No borrowed view escapes the call.

| Input | Copy and decode |
| --- | --- |
| `owned` | Generated typed method. Its first counter includes entry, copying, decoding two owned byte strings and dropping the encoded frame. |
| `copied` | Same owned data and lifetimes, with separate IC copy, decode and drop intervals and a recorded frame address. |
| `scoped` | One IC copy into a restoring SDK workspace. Decode two slices that borrow this frame. |

Envelope decoding and hashing build one ordered row vector. Verification sorts
indices, prepares each repeated key once, pairs singleton keys, and checks any
odd tail separately. Every path uses the same restoring 28,736-byte workspace
and checks every signature, including the sibling of a failed lane.

For each input route the [log](canister/src/history.rs) either uses a new
Wire Vec and a fresh zeroed LZ4 destination or encodes directly into two
caller-owned SDK workspace grants. The latter uses IC Wire's one-pass
projected encoder, so timing includes the change in encoding passes. Both
call the SDK's LZ4 block compressor, prepend two little-endian u32 lengths
and append only the used prefix. A separate query checks the physical digest,
decompresses, decodes and re-encodes the last log, then returns its canonical
digest, row count and cursor. Only key slot, envelope hash and intent survive.
The runner compares the entire sequence of physical and decoded digests with
the corresponding appends on every route.

## Reading the evidence

Each load and mode has a fresh installation for each of two passes. Both
rotate A/B/C four times, then send one short request, a truncated signature
column, an invalid slot, a bad signature and a valid recovery. No warmup
is omitted. The ordinary pass measures local submit-to-reply time with
profiling off. Replay queries, setup and snapshot transfers are outside the
timing interval. The summary gives medians for all twelve calls and separately
for the last eleven. Phase intervals include counter overhead and charges
where incurred. The residual covers uninstrumented work. The summary's
`whole` includes cleanup, reply and both heap and stable fees. The trace's
`turn.page_access_instructions` (stored as `pageInstructions` in the rows
and `heapPageFee` in the summary) counts **heap fees only** on this profiler.
Only the detailed ledger supplies `stablePageFee`. Do not add these fees to
the whole or infer them from the number of changed 4 KiB pages.

The [capture helper](../delta-capture.mjs) joins one ingress trace and the
scheduler window. The [page analysis](pages.mjs) starts the pinned profiler's
loopback snapshot API on that private server and compares the dirty 64 KiB
regions across committed boundaries. Its lossless RGB byte classes distinguish
cleared bytes, new nonzero bytes and unchanged zeros. It checks these against
the JSON counts and reconciles the distinct changed 4 KiB pages with both
trackers and the scheduler. Every granted workspace must end zero. A plus
sign joins overlapping byte spans and a vertical bar joins spans sharing a
page. These are observed addresses. Allocator reuse prevents attribution to
a unique last writer. Stack uses the pinned SDK stack boundary. Other includes
unlabeled data such as the generated method's dropped frame.

The [buffer ledger](workload.mjs) counts explicit payload allocations and
requested bytes, using reported lengths and first-use page-rounded workspace
reservations. Field copies are additional owned byte strings after the IC
copy. Wire writes, LZ4 output, stable copies and workspace clears are distinct.
The ledger excludes small runtime and reply allocations, allocator metadata,
compiler moves and algorithm-internal traffic. It is not a Wasm global allocator
trace. The summary rechecks trace hashes, instruction totals, split deltas,
completed work and ordered population before aggregation. Keep `rows.jsonl`
for per-call addresses, page IDs, byte counts, request hashes and outcomes.

The separate [native allocation test](canister/src/allocations.rs) counts
allocation requests and layout bytes on its own thread for the 85-key case.
It checks each Wire decoder, first and repeated input grants, row materialization,
verification, encoding and compression. A Vec clone stands in for the raw
argument copy. The native test excludes IC calls and does not instrument the
Wasm allocator. It cannot establish address placement or page charges.
