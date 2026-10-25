# Owed-output retention parity, 2026-10-18

This is the incremental follow-up to the concrete size defect in the
[independent SDK/cache and Reactor review](perf-round1-sdk-cache-review.md),
committed as `bead0ff8`, and [behavior-review F5](behavior-review/reactor.md).
The scope is observable Reactor behavior, not a scheduler microbenchmark.
The Motoko repositories were read only; all changes are in icrustmem.

## Source comparison

| Operation | Motoko | Rust before this fix | Corrected Rust |
|---|---|---|---|
| New request/notification | Checks the configured batch bound before admission | Same check | Same check |
| Received batch above its bound | Rejects without storing a prefix | Same check | Same check |
| Handler creates a reply above 1,900,000 bytes | Saves the owed response in the command with the handler effect | `SavedBytes` rejects it; ordinary adapter traps and rolls back the command | Saves its exact bytes and original response identity |
| A subscribed business commit publishes that body | Captures recipients and retains the publication | Bounded saving can trap and roll back the enclosing business commit | Captures the same recipients and retains the entire publication |
| First owed frame exceeds a batch | Tries that frame alone and retains it on rejection | Batching supports this, but the smaller saved-body bound prevents reaching it | Existing batching/retry path now remains reachable |

The Motoko evidence is `reactor/src/Events.mo:48–61` (capture and fanout),
`Transport.mo:156–176` (unbounded owed queue versus public `fits`), the request
handler response path, and `Transport.mo:435–438` (oversized first frame alone).
The Rust evidence is `cdk-rsx-reactor/src/memory/v1.rs` (`SavedBytes`),
`transport.rs` (`save_bytes`, `request_encoded_until`, `notify_encoded`,
`notify_with_event`, `receive`, `process_one`, `publish`, `prepare_exchange`).
No new Motoko executable was run for this comparison; its side is source-derived.
The read-only source is commit `be86e32e6638a2eee7439dfd4a889b654ac651ee`;
`Events.mo` SHA-256 is
`c8239aaeb1ba88190a986e7ff5ae36ab63af0cb307664eb74316ef233f66c463`, and
`Transport.mo` is
`cf86036fbfece78b494ed8a5c74b1e872a257a3d02273818746e835ad5e78f93`.

This guarantees retention, not successful delivery above receiver or IC limits.
An oversized owed output can remain blocked indefinitely until explicit repair.
It must not be truncated, dropped, given a replacement identity, or converted
into a new business rejection. Both implementations can exhaust actual memory.

## Representation and arithmetic

The fresh initial memory contract changes `SavedBytes` from
`ByteSlot<1_900_000, false>` to `ByteSlot<{ usize::MAX }, false>`. The slot still
contains a `u64` length and 32 bytes of inline data/resource identity: 40 bytes,
independent of its bound. Its ABI hashes the bound; its retained graph selects
the external `NativeBytes` child when the bound exceeds 32. None of these
constants adds a header to or multiplies `usize::MAX`.

`ByteSlot::from_bytes` compares the *actual slice length* with the bound.
`NativeSlice::create` allocates for that length, splits large values into bounded
segments, and checks the directory's actual multiplication/addition and maximum
allocation. The retention bound is not an allocation request. Existing wire size
and batching formulas still operate on actual in-memory payload lengths; the
unchanged public and ingress limits remain 1,900,000 bytes or the smaller setting.

Using `BoundedBytes<usize::MAX>` as a framed Codec would be wrong: its
`Codec::VALIDATE` rejects bounds above `u32::MAX`, and framed compositions can
add headers to their bound. The corrected detached `PayloadBytes` implements
only `Native`, lifts directly through `ByteSlot::to_bytes`, and has no Codec or
framed bound. The saved memory still owns every external payload reference.

The saved ABI includes this different bound. This unreleased first-version
design edits fresh V1 and builds fresh fixture pairs. It does not claim an
upgrade path from the obsolete bounded ABI and adds no compatibility schema or
kernel migration chain. KEEP qualification uses two revisions of the corrected
contract, retaining pending output across executable/runtime reconstruction.

## Native observations

The Reactor suite passed 30 unit tests, one opaque-composition ownership test
and two compile-fail doctests after the production change. New cases use
1,950,001-byte deterministic bodies:

- A small admitted request executes its handler once, removes the request, and
  retains the exact response. Duplicate request delivery does not repeat the
  handler. A real native receiver returns `Rejected(TooLarge)`. Rejection, lost
  ACK, and repeated Store reopen preserve the original response batch exactly;
  the response address stays unresolved and physical callback units return to 0.
- A captured publication survives partial fanout/reopen, leaves two owning
  outgoing events after its last publication entry is removed, and sends its
  oversized first event alone. Rejection, lost ACK and repeated reopen preserve
  exact bytes, origin, sequence and reader version. Both recipients stay
  unresolved and both events remain durable.
- Public oversized requests still create no completion. Notification and
  notification-with-event rejection checks also require no completion/outbox
  orphan; these checks are included in the final source qualification.

These are native persistence/protocol observations. The persisted effect counter,
IC rollback, real Candid transport/rejection callbacks and KEEP are checked by
the expanded actual IC fixture separately. No throughput gain is claimed here.

## Actual IC qualification

The fixture passed with 1,950,001-byte bodies, below the ordinary cross-subnet hard
limit while above Reactor's unchanged batch admission limit. Its receiver
checks every decoded body byte and the expected route/origin metadata, then
asserts the ordinary Reactor acknowledgement is `Rejected(TooLarge)`. The test
never synthesizes an accepted prefix for an oversized body.

It checked a durable handler effect exactly once with an oversized response;
publication plus its business-effect counter in the same root command;
rollback of that command; partial fanout before KEEP; lost rejection ACK through
callback trap while another peer owns two callback units; late ACK; exact-byte
retries; and producer/recipient KEEP after physical callbacks drain. The owed
outputs intentionally remain queued at the end: two publication events and one
handler response. The producer counters each remained exactly 1; all three
canisters ended with 0 incoming messages, active physical calls and callback
units. The original four deliverable-payload canisters all ended with 0 incoming,
outgoing, active calls and callback units.

Both canonical Wasms are 2,222,081 bytes, built against one unchanged 322-file
source receipt (`e0ce60a47dec455a72bcfca27e203bbd47a92318c947d9d150f313773f0705e6`).
The v1 hash is `28fe3df5392a6ec7b5a92d121492df3a1dd8e6be9206175bb8867e0214ade35f`;
v2 is `22f2a37f8466406d04e0b4f8bd28b2aa5b0ed5b217b837764263668fb98cee30`.
The runner's embedded source hash matched its current source, and the recorded
artifact hashes matched the actual IC results. The unchanged runner wrapper
owned and reaped the qualified PocketIC 16 server.

Evidence: [build receipt](qualification/perf-round1-reactor-owed-output-build-receipt.json),
[actual IC results](qualification/perf-round1-reactor-owed-output-ic-results.json),
[audit](qualification/perf-round1-reactor-owed-output-audit.json), and compressed
build, native-test and IC-run logs with that same prefix. An initial native
fixture export failed because a new helper lacked its Wasm-only guard; the
fixture correction `4396c466` preceded this complete pair, and that failed log
is preserved separately. Production fix `d4aabdc0` and fixture `3ed2a07d` are
separate commits. The SDK base is `59e3bfa1`; this does not qualify a later
integrated SDK revision, an upgrade from the old bounded saved ABI, or any
throughput claim.
