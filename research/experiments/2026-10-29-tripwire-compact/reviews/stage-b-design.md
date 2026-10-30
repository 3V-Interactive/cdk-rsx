# Stage B envelope design — review only

Stage A must pass its matched benchmark before this design is implemented.
This note changes no product source. Reviewed current factory base `a5417109`,
application adaptation `a3339f1d` and SDK compact codec `4847007f`.

## Put origin on the variants that consume it

The smallest clean retained change is to move `origin: Rc<SavedOrigin>` from
`SharedFrame` into `SharedPayload::Request` and `SharedPayload::Notify`. Keep
`SharedFrame { sequence, required_reader, payload, wire_bytes }`. Response and
Event then cannot contain an origin. Mirror that structure in ordinary Wire
`Payload`/`Frame`, Wire `PayloadRef`/`FrameRef` and Tripwire views. Keep the
existing outcome variants. There is no optional origin, sentinel principal,
fabricated operation, side table or second ownership mechanism.

Construct the saved origin only inside accepted Request/Notify receive arms.
Today `RetainedPacket::frame` allocates `Rc<SavedOrigin>` and copies operation
bytes before matching every payload kind. Merely dropping fields from the wire
would leave that cost behind. The new match must append only Request/Notify
operation bytes and create their Rc; Response appends route/reply, and Event
appends body. Preserve one admitted-frame copy into the existing bounded
SharedBytes chunk and its exact initialization/range proof.

Keep Rc for the remaining origins in this first change. Inlining `SavedOrigin`
would enlarge the enum's maximum inline payload and therefore may enlarge every
map/queue node, including controls. Eliminating the control Rc allocation does
not itself prove that each inline `SharedFrame` becomes smaller: Rust's enum
layout is governed by its largest variant. Measure the actual retained root
layout and grown pages separately.

`Publication.origin` also serves only to populate Event origins. Remove it and
remove the unused origin argument from Reactor `publish`, Coordinator `publish`
and their callers. `fanout_one` then shares only body, reader and recipients;
the publication creates no origin Rc or operation owner to begin with. Keeping
an ignored origin argument would preserve unnecessary business-side identity
cloning even after removing the saved field.

Sources: [retained contracts](../integration/rrt/crates/cdk-rsx-reactor/src/transport/memory/v1.rs),
[retained conversions, receive, process and publication](../integration/rrt/crates/cdk-rsx-reactor/src/transport.rs),
[Tripwire admission copies](../integration/rrt/crates/cdk-rsx-reactor/src/transport/tripwire/mod.rs),
[Wire DTO](../integration/rrt/crates/cdk-rsx-reactor/src/wire.rs) and
[Wire borrowed DTO](../integration/rrt/crates/cdk-rsx-reactor/src/wire/borrowed.rs).

## Use compact generated row shapes

A bounded next step can retain the batch's separate descriptor table and lazy
data area. Declare generated fixed Request, ResponseReply, ResponseExpired,
Notify and Event row types instead of one 114-byte union row. Each contains its
kind, sequence and required-reader values, followed only by its own fields.
Request/Notify alone contain caller, issuer and operation span. Explicit span
scalars still address the shared lazy data area; they are integers, never native
pointers. Generated rows have no variable tail of their own and are opened over
their exact compiled row slice.

Keeping principal representation and existing offset/length span pairs for this
minimal design gives the following source-derived row sizes. These are a design
calculation, not measured Stage B bytes or performance:

| Generated row | Fields after kind/sequence/reader (13 bytes) | Row bytes |
| --- | --- | ---: |
| Request | Caller 30, issuer 30, ID 8, expiry flag/time 9, operation/route/body spans 24 | 114 |
| ResponseReply | ID 8, route/reply spans 16 | 37 |
| ResponseExpired | ID 8, route span 8 | 29 |
| Notify | Caller 30, issuer 30, operation/route/body spans 24 | 97 |
| Event | ID 8, body span 8 | 29 |

This variant-shaped table removes unused control fields without introducing a
per-frame offset directory. A single bounded table-validation pass already
exists. Read its tag, choose that generated row's compile-time width, use checked
cursor addition, validate that exact slice and its data spans, then advance.
Require exact final row-table consumption and declared count. Keep frame
iteration sequential. The materialized `FrameList::Packed` can store its known
count and last sequence while validating, replacing `rows.len()/ROW` and
`chunks_exact(ROW).next_back()` without a per-frame heap index or registry.

Retain the existing bounded all-row scratch/read before accepted payload copies.
That keeps authentication and structural validation ordering clear and avoids
one new IC header copy for every individual frame. The generated fixed row
reader may still copy from this native row scratch; its instructions belong in
the complete measurement. An alternative that embeds full variable messages
per frame needs an extra frame-end directory and more per-frame source reads;
it is a larger experiment than control-origin elimination requires.

Variable principal bytes and a further cumulative-span directory can be a later
explicit envelope choice. They overlap with origin elimination: no principal
saving exists for a control origin already removed. Do not silently include them
in Stage A or report their modeled savings as measured Stage B savings.

## Preserve the authority and delivery checks

Response processing uses `key.sender`, address ID, `CompletionKind::Response`,
route and outcome. Event uses sender, ID, `CompletionKind::Event` and body.
`deposit` verifies producer, completion kind and response route before publishing
the outcome. The original caller, issuer and operation are absent from both
decisions. Request and Notify still construct the existing handler `Context`
from their real retained origin. Do not weaken those matches or add caller
substitution through a fabricated origin.

Keep authorized-peer admission, sequence/cursor handling, priorities, installed
reader gating, bounded counts/bytes and per-frame instruction checks. Preserve
the order: validate tables, check accepted cursor/budget, retain one frame,
commit that frame and cursor, then check the next frame. Duplicate/unauthorized/
unaccepted payloads remain unread. Control delivery cannot gain a capacity
rejection or lose its blocked/fenced/duplicate behavior.

Every sender-owned queued frame and physical exchange retains its exact encoded
identity/payload and retry sequence. Logical timeout does not cancel a physical
handler. Unresolved completions remain pinned. Source replacement is a fresh
prototype contract; it introduces no compatibility decoder, queue converter,
memory upgrade routine or schema registry.

The existing 512-byte `wire_bound` base is conservative admission accounting;
keep it while removing only the omitted origin operation's variable component
from controls. Update bound calculations by variant in Wire, borrowed Wire,
Tripwire validation, native frame constructors, replies and event fanout.
Retained chunk planning must still satisfy
`remaining_payload_bytes = total_bound - batch_base - frame_base * count` and
copy no rejected bytes. Bound changes can change batching and physical-call
counts, so report those counts rather than pretending the schedule is identical.

## Required separate evidence

Build and benchmark both Stage B Tripwire and matched Stage B Wire. Both use the
new typed DTO/retained representation; their actual encoding and byte prices
remain distinct. Keep Stage A Tripwire, original Tripwire and original Wire as
separate exact-artifact controls. Report complete instructions (including heap
fees), settled cycles, bytes by request method, replies, signed ingress, actual
calls, identical completed work, latency and grown Wasm/stable bytes.

Focused behavioral evidence should include all five row forms; maximum and
empty fields; truncated/unknown-tag/overflow geometry; wrong producer, ID, kind
and response route; partial ACK/retry; blocked reader capability; unaccepted
suffix no-copy; origin lifetime for Request/Notify; and a control receive that
proves no origin allocation/operation copy. Same-artifact KEEP and pending-call
recovery remain actual canister gates. Changing both old Wire DTO and current
development V1 layout is allowed by the prototype contract, without adding
legacy adapters or a migration chain.
