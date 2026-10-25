# Independent review of Reactor payload reuse

Reviewed production commit `93be0ce1` and fixture correction `357cc3f9` from the
Rechain lane. No source blocker was found. This is an independent code review;
the Reactor lane ran the native and actual IC suites. The review made no
production changes.

## Ownership and message preservation

`transport.rs::queue_frame` preserves the existing destination lookup, checked
sequence increment, outgoing queue append and readiness updates. It publishes
the owning `SavedFrame` to the outbox before `fanout_one` removes the recipient
or final publication. The publication's `SavedOrigin` and `SavedBytes` are
immutable native slots. Their external identities are tracked by the existing
`Retained` graph in both persisted owners; copying the slots does not create an
ordinary heap persistence substitute or bypass ownership accounting.

`memory.lower(SavedPayload::Event)` lowers the copied typed slots within the
same write scope. It neither detaches the publication nor releases its owning
edges. The final publication can therefore retire while pending outbox frames
keep the exact operation and event bytes alive. ACK prefix removal, backoff,
sequence allocation, peer authentication and callback permit handling are
unchanged. The saved Event wire bound remains exactly
`512 + body.len() + origin.operation.len()`, matching `Frame::wire_bound`.

The native external-payload regression uses a 65,537-byte body and 257-byte
origin, checks sharing without extra resources through incremental fanout and
reopen, removes only one ACK prefix, verifies retry frames and bytes, and checks
the final live-resource count returns to its initial value.

## Borrowed outbound Candid

`wire.rs::network::OutboundBatch` borrows loaded origin, route, body and outcome
values from the owned exchange. It retains `Nat` sequence/IDs/reader versions,
positive `Int` expiries, the `requiredReader` and `expiresAt` tags, and every
payload variant. The native regression compares its Candid type with the receive
DTO, covers all payload cases and extreme supported integers, decodes using the
owned receive DTO, and checks exact re-encoded bytes and domain values.

`Call::with_arg` synchronously encodes the DTO into `Cow::Owned` argument bytes.
The borrowed DTO is destroyed before `call.await`; neither a Store access view
nor a payload borrow crosses the await. The outbound helper is private and does
not replace the authoritative receive DTO or generated public interface.

## Actual IC evidence

The Reactor lane committed the expanded lifecycle evidence in `cd268beb`:

- [Audit](qualification/perf-round1-reactor-payload-audit.json)
- [Actual IC results](qualification/perf-round1-reactor-payload-ic-results.json)
- [Unchanged-source build receipt](qualification/perf-round1-reactor-payload-build-receipt.json)

The audit names production `93be0ce1`, fixture `357cc3f9`, and base SDK
`59e3bfa1`. Its 322-file source fingerprint remained unchanged across the paired
canonical builds and run; artifact hashes match the actual IC results. Both
checked Wasms are 2,166,993 bytes. The actual suite adds a 131,073-byte shared
body and 257-byte origin: rollback after partial fanout, partial-fanout KEEP,
lost and late ACKs with independent physical permits, and consumption of all
event results. The original callback, maximum batch, reader gate, blocked inbox,
offline peer and unsent outbox KEEP cases also pass. All four final canisters
have zero incoming, outgoing, active-call and callback-unit backlog.

The fixture correction matters: `FAULT_PEER` is transient, so it installs the
fault after KEEP while the relevant peer is stopped, then restarts that peer.
This makes the intended lost-ACK callback fault observable after recovery.

This evidence qualifies the Reactor branch's lifecycle behavior on its stated
SDK base. It establishes neither a throughput gain nor qualification of the
later integrated phase-two source.

## Owed-output retention follow-up

Independently reviewed production `d4aabdc0` and the qualification audit committed
in `7d812ff8`. No source blocker was found. This review made no production
changes and did not rerun the Reactor lane's tests.

The previous `ByteSlot<1_900_000, false>` imposed an admission-sized storage
limit on replies and publications that were already owed. The source Motoko
transport retains these outputs and attempts an oversized first frame alone.
Adopting that behavior preserves a successful business effect and its exact
output identity even when the receiver rejects delivery. It does not promise
that such a payload will become deliverable.

`SavedBytes` now uses the native byte-slot bound `usize::MAX`. The slot still
owns its external payload through the same retained-resource graph. Allocation
uses the actual byte length; the bound is neither an allocation request nor a
framed-header calculation. The private `PayloadBytes` implements only `Native`,
so loading the slot does not apply `BoundedBytes`' inappropriate u32 Codec
framing limit. New request, notification and receive admission checks, ACK
prefixes, sequence allocation, callback accounting and retry behavior remain
unchanged in this production diff.

The bound participates in the saved ABI. This is a correction to the unreleased
fresh V1 contract, with KEEP between revisions using that corrected contract.
The evidence does not establish an upgrade from the previous bounded ABI.

The Reactor lane's [audit](qualification/perf-round1-reactor-owed-output-audit.json)
records 30 native unit tests, one ownership-composition test and two compile-fail
doctests. Its unchanged 322-file canonical pair used 2,222,081-byte Wasms on
SDK base `59e3bfa1`. The [actual IC results](qualification/perf-round1-reactor-owed-output-ic-results.json)
checked the complete decoded 1,950,001-byte pattern and real `Rejected(TooLarge)`
ACKs, rollback, partial fanout, lost/late ACKs, independent callback permits and
KEEP. Publisher and handler effect counts remained one each. The ordinary four
peers drained completely; the three oversized-output peers ended with zero
incoming messages, active calls and callback units while deliberately retaining
two publication events and one handler response. These pending outputs are the
required behavior, not a full-drain claim. This evidence establishes neither
throughput improvement nor qualification of a later integrated SDK revision.
