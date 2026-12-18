# Evolve a Rechain record family

Keep the V3 header, positions, original payload bytes, and commitments intact
across a payload or reducer upgrade. Readers use the same source, genesis,
chain and record contract across local and archived ranges. A populated
chain pins its `RecordContract` and hook data. Select a record-family identity
that covers the extensions you intend to support from the first public release.
A change to the commitment or disclosure contract needs its own explicit
cutover. [Record and read hooks](../README.md#record-and-read-hooks)

To try a tagged addition on a standalone prototype, run
`cdk-rsx new road-closures --example rechain` and follow its README.
The PocketIC scenario populates V1, rehearses KEEP and reads the same
history through both generated clients. For archive and projection changes,
use the rehearsal below.

## Preserve the meaning of recorded actions

Follow one accepted action through `history.dispatch`. The Store tree
prepared a temporary plan. Rechain stored the bytes returned by
`Chain::record`. The default is the encoded action. The road starter
stores a kind-1 envelope around a tagged notice. Changing the plan's
Rust type alone requires no history decoder. Changing the business
rule that interprets the same notice can change replay.

For example, if a V1 settlement computed a fee from a fixed schedule,
retain that rule for V1 records. Select it from an explicit version or
an unambiguous recorded cutover. For new actions the thunk can bind the
authorized fee and schedule version into the action. Validate them in
the responsible owner. Never ask today's price service or restart a Takt
workflow to reconstruct an old settlement.

Test a fresh projection from the original starting state. Decode every
supported record in order and run its rule in isolation from the live
writer. Compare balances, indexes and other recorded state after each
prefix. Vary an unlogged setting and require the same projection. Keep
the Reader acknowledgement and the applied prefix in one write frame.

## Put evolving data inside a stable envelope

Give each public action a stable kind ID. Store a bounded envelope containing
that ID and the original payload bytes. Use it as the chain's action type,
or encode it with `block::encode` in a custom record hook. Encode and decode
a known kind's DTO with
`cdk_rsx::wire::evolve::{encode_payload, decode_payload}` and IC Wire 0.34.10.
Use the Wire derive from V1 for kinds that will gain fields. Add optional
fields with fresh `#[wire(id = N)]` tags, and keep each published tag's meaning
and type. Treat the configured byte and visitor allowances of supported
clients as part of the delivery contract. Check a full mixed reply against
those limits. [Record hook](../src/lib.rs#L30)

`Reader::apply` can use the envelope as its fixed decoded type. A closed action
enum in that position will reject a new case. Register per-kind DTOs through
`cdk_rsx::interface::PayloadType` and `wire::evolve::schema_for` when generated
clients should decode payloads that are carried as bytes. Run
`cdk-rsx docs cdk-rsx-wire docs/guide.md` and use the exact package key from
**Payloads outside typed methods**. The descriptor selects registrations by
package name, version and manifest directory. [Reader entry point](../src/reader/mod.rs#L526)

## Define what each projection can skip

Verify original bytes, positions and links for every record, including kinds
the client does not display. A projection may acknowledge an unfamiliar kind
only if its V1 contract already guarantees that kind cannot affect the
projection. Document this at the action-family boundary. A transfer-only
activity view can omit an allowance approval, while a balance reducer needs
to apply any fee. A decoder for authoritative state must stop at an effect
it cannot interpret. [ICRC-2 approval](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-2/README.md#icrc2_approve)

Stage each record's supported interpretation before changing the projection.
Commit the projection and the matching Reader prefix in the same Store write
frame. Reject altered bytes or malformed data for known kinds. For unsupported
effects, surface the stopping index and preserve any unacknowledged work.
Keep the same read policy at the source and archive. The Reader validates
original disclosure, commitments and contiguous links. A public verifier
separately checks the signed certified tip against those links.

Follow [Verify a certified history](verify-history.md) to check the original
records, witness and certificate with the generated client and PocketIC clock.

If a new projection needs actions it previously omitted, replay the
saved history or start from a qualified checkpoint including those effects.

## Rehearse with the original client

Freeze a V1 client, Reader and archive. Populate V1 and archive a prefix.
For a source KEEP, use the installed typed root's dispatch switch and check
the source's retained archive and transport state before upgrading.
[Pause outgoing dispatch for KEEP](../../cdk-rsx/docs/dispatch.md)

KEEP-upgrade the source, then append a familiar action with a present tagged
field, an unfamiliar action and another familiar action. Check that V1
verifies through the certified tip and keeps original positions for the
actions it displays. Check that V2 can read V1's missing field and replay
both versions. Exercise corrupt archived bytes and an unsupported effect that
matters to a projection.
[Archive and evolution fixture](../../../../tests/canisters/rechain-archive-reader-probe/README.md)
