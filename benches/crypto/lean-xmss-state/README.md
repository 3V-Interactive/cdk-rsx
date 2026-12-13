# Private leanXMSS reservation experiment

This isolated Cargo workspace contains only a benchmark binary, its tests and
a browser harness. All seeds are public test data. There is no library target
or general signing interface. Never use these keys or this store for real
authorizations. The [SDK](../../../cdk-rsx/crates/crypto/lean-xmss/README.md)
still provides verification only.

## Contract under test

For a fixed authenticated key, **each leaf can authorize at most one exact
36-byte message**, including across crashes, concurrent users and retries.
An application request ID binds that message for the lifetime of the key.
The upstream signer accepts a caller-selected leaf and knows nothing about
prior uses. The [protocol](src/protocol.rs) supplies the leaf only after a
durable reservation. None of the verifiers can enforce this rule.

1. Acquire exclusive access through the one trusted authority for that key.
   Authenticate the expected key and range independently of the local store.
   Require the SHA-256 of the entire log to match the authority's current
   witness. Deny signing and replay on missing data, lost access or mismatch.
2. Reject a changed message for a known request ID. Replay a completed request
   from its saved bytes, even after exhaustion. A reservation without a saved
   reply is permanently burned, including its request ID.
3. For a new request, check both leaf and log capacity. Append a reservation.
   Its ordinal determines the leaf, counting all previous reservations and
   using a wide counter through the last u32 index. Only the uninterrupted
   caller that committed this reservation may sign.
4. Sign once, append the exact 1,894 bytes, then read the result from storage.
   Verify every release with upstream, SDK scalar, SDK paired and a mixed
   good/bad SDK two-record check. Losing a reply requires no new write or
   signature. A release conveys no guarantee of delivery to the recipient.

Both appends first persist the witness for the intended new state, then
persist the local event. Both files are read back and checked against the
intended digest before proceeding. A failure between files can strand the
whole key. Never roll back the witness or regenerate a missing delivery.
Require a newly generated independent key unless the authority can establish
the exact latest state. Provisioning only runs for fresh fixtures.

The local log starts with the 36-byte public key and first and last leaf
indices as little-endian u32 values. Each reservation adds tag 0, a
little-endian u64 request ID and the raw message. Only its immediate successor
may contain tag 1 and the saved signature. The fixture scans and hashes this
bounded log on each call. It has no compaction or garbage collection.

## Trust boundary

The separate 32-byte witness file **models** a trusted independent service.
The [Linux host](src/native.rs) locks one stable witness inode across all
clients, including clients with cloned local logs. [Browser workers](browser.cjs)
use a per-key Web Lock and synchronous origin-private file handles. All
participants must honor the same authority, serialization and flush contract.
Both hosts use local files. Neither can prove freshness if the witness is
also cloned, reset or restored. A local counter, lock or valid signature
cannot detect that case. No hardware protection, remote authority, fencing
of disconnected writers, or resistance to secret extraction is implemented.

Actual use would require exclusive key custody, unique enrollment, independent
authenticated freshness and durable serialization even across failover.
A writer could otherwise bypass the protocol or reuse an old snapshot.
Use separate keys on offline devices. Treat possible rollback as key loss.
Pin the public key independently when restoring a cache. The test seed
wrapper wipes its input on normal drop. The upstream implementation retains
internal copies, uses variable-time randomizer search and lacks a reviewed
secret teardown or compiled side-channel argument.

## Reproduce

Run on Linux from the repository root with the pinned compiler and wasm32
standard library. Supply Chromium with working sandbox support and a Node
environment that resolves Playwright. The runner intercepts the synthetic
origin in process and uses a fresh browser profile. No web server is required.
Use a fresh private Cargo cache or seed it from a read-only cache copy before
the offline steps. Run the timed programs one at a time.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/xmss4.XXXXXXXX")
export CARGO_HOME="$D/cargo" TMPDIR="$D/temp" CARGO_TARGET_DIR="$D/target"
export CARGO_BUILD_JOBS=4
source tools/env.sh
B=benches/crypto/lean-xmss-state
M="$B/Cargo.toml"
cargo fetch --manifest-path "$M" --locked
cargo metadata --manifest-path "$M" --format-version 1 --offline --locked > "$D/meta.json"
cargo test --manifest-path "$M" --offline --locked -- --test-threads=1
cargo build --manifest-path "$M" --release --offline --locked
cargo build --manifest-path "$M" --release --target wasm32-unknown-unknown --offline --locked
F="$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-xmss-state"
W="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/lean-xmss-state.wasm"
sha256sum "$M" "$B/Cargo.lock" "$F" "$W"
"$F" | tee "$D/native.txt"
T=$(mktemp -d /tmp/xmss4.XXXXXXXX)
TMPDIR="$T" node "$B/browser.cjs" "$W" | tee "$D/browser.txt"
rmdir "$T"
diff <(grep -oE '(cache|log)_sha256=[a-f0-9]+' "$D/native.txt") \
     <(grep -oE '(cache|log)_sha256=[a-f0-9]+' "$D/browser.txt")
```

Set `CHROMIUM` to an absolute executable path if needed. Timing arrays are
nearest-rank p50 and p95 in milliseconds. The largest pruned case measures
key construction and cache load only. The synthetic upper cache exercises
only recovery. See the [dated results](../../../research/crypto/experiments/2026-12-13-pq-xmss4/README.md)
for workload limits, hashes and measurements.
