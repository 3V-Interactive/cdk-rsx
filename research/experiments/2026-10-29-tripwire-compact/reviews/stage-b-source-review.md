# Stage B source review

Source and native review accept final factory
`f756fca53a40f6271bf0b5d22ac0e1d1d769f6b1` for actual-artifact qualification.
The original source review was frozen at `d176170e`; the final change removes
only an obsolete unused Origin import from Takt coordination. All implementation
proofs below remain unchanged. The SDK remains
`4847007fcd6bd95c41b98a179f3affe77cf065d4`. The worktree was clean at review.
Stage A commit `98534b45` and its actual artifacts/results were frozen and
reviewed before Stage B edits began. Parent `473cc7be` separately carries the
already-qualified callback fixture's malformed-ACK correction (255 for compact
Tripwire, with the Wire fault unchanged).

This reviewer ran no Cargo, build, server or canister. Native execution evidence
is verified below; actual artifact and both matched performance captures remain
pending. SDK 4847007f is fixed for this comparison. The independent 100-method
fixture and macro experiments are outside this source/capture contract.
This is a fresh prototype contract replacement, without an old-format
decoder, memory conversion routine, source alias or claim of cross-artifact
admission for unresolved Stage A queues.

## Origins match the consuming variants

Origin now belongs only to Request and Notify in owned Wire DTOs, borrowed Wire
DTOs, retained SharedPayload and Tripwire PayloadRef. SharedFrame retains
sequence, required reader, payload and its unrecorded conservative bound.
Response/Event cannot contain an optional, fake or sentinel origin.

Wire Frame/SharedFrame serialize sequence, required reader and payload in the
same order. Their Request/Notify variant fields also match: origin then the
original ID/route/body/expiry fields. SavedOrigin preserves caller/issuer and
exact operation bytes; its serializer still uses the same byte contract. The
borrowed projection lends those exact bytes. The existing owned/retained Wire
equality fixture covers every payload form and arbitrary operation bytes.

RetainedPacket creates an Rc<SavedOrigin> and appends operation bytes only in
Request/Notify match arms. Response appends route and optional reply bytes;
Expired appends route; Event appends body. The original source-to-final retained
copy and SharedBytes chunk ownership remain intact. The conservative bound
remains 512 plus exactly the appended field lengths, so subtracting frame base
and batch base still computes the retained chunk budget correctly.

Publication no longer contains an origin. Reactor publish, Coordinator publish
and the business listener callers remove the argument instead of constructing
unused identity clones. The Fourcans ledger no longer needs its Reactor service
dependency solely for that origin. Publication still captures the entire
recipient bucket, queues an Event before removing its recipient, and preserves
the body, required reader and remaining recipients on failure. No admission
quota, pending-message eviction or delivery loss was introduced.

## Frozen row shapes and checked iteration

Every row has sequence at 0 (u64), reader at 8 (u32) and kind at 12 (u8).
Generated scalar-only rows contain only their own variant fields:

| Kind | Row | Bytes | Important field positions |
| --- | --- | ---: | --- |
| 0 | Request | 114 | Caller 13, issuer 43, ID 73, expiry flag/time 81/82, operation/route/body spans 90/98/106 |
| 1 | Reply | 37 | ID 13, route/body spans 21/29 |
| 2 | Expired | 29 | ID 13, route span 21 |
| 3 | Notify | 97 | Caller 13, issuer 43, operation/route/body spans 73/81/89 |
| 4 | Event | 29 | ID 13, body span 21 |

Request/Notify principals remain padded 30-byte values. All IDs, timestamps,
sequences, capabilities and span integers retain their declared widths. The
application payload codecs and arbitrary-width natural values are unchanged.
Compile-time fixed-length assertions and a native generated-FIELDS fixture pin
every common/principal/expiry/span position used by the raw validator.

Materialization reads only the bounded segment/row table before payload
admission. For each declared frame it checks cursor+12, looks up the compiled
width for that kind, checks cursor+width and obtains that exact complete row
slice. Only then does validate_row_fields index dynamic fields. It receives the
already-known kind, so the draft's duplicate kind/width pass was removed.
Principal lengths, expiry bool and each offset+length remain checked before
views or admission. Each span is bounded by the already-selected data view;
its relative addition is checked. The sum of at most three bounded field lengths
also fits usize on wasm32 because the data region is bounded by 2,000,000 bytes.

Segment first/count arithmetic must stay contiguous and within the declared
frame count. Final decoded count and final row cursor must exactly consume the
declared frame population and row bytes. The single pass records each segment's
count and its final row's sequence; empty segments retain None. The private
forward iterator therefore has a proved complete row at every step and needs
no per-frame index, address registry or second full table scan. Cached last
sequence preserves the original order; it does not infer or sort sequences.

Batch framing remains the compact Stage A 17-byte area with two cumulative
boundaries and exact final data tail. Generated row readers open exact compiled
row slices; returned FrameRef values borrow only the independently scoped data
view, never a temporary generated row request. No view or scratch borrow crosses
await, and unaccepted payload suffixes remain unread.

## Authority, expiry, retry and publication

Independently compared the following complete source regions against Stage A;
they are byte-identical:

| Region | SHA-256 |
| --- | --- |
| Completion deposit authority | `68eb3ad236537dc31bf1b540dd338fc05549b273488e4053f58942bdca4c38cb` |
| Receive/admission/retention order | `139472d6fcd039cb3efe3b23487b3617f244ce2af35d8e6da4dd559632353a4a` |
| Outgoing queue | `630be1ef7e3ce9d7a6856e6c49bde228932acd040316fc6a530f5334c950f488` |
| Completion identity allocation | `96c62cebe6efb3860fb17c2b8b3c9041c6607853a7c5a19f47cc02d851c9be52` |
| Exchange snapshot/retry/ACK handling | `84be451785e1554d45b36424ac1458dd73e535c0e1c5025683a5d8d19a6f5617` |

Response and Event still require Control priority and pass IncomingKey.sender,
the addressed ID, expected CompletionKind and response route to deposit. Deposit
matches authenticated producer, kind and route before publishing an outcome.
Request/Notify route through the real retained origin; a response never replaces
peer authentication with the claimed origin issuer. Capability gating, fenced
and blocked work and one-time completion consumption remain unchanged.

Request expiry still compares the saved absolute u64 deadline with now, skips
the handler for expired requests and queues the existing Expired outcome with
the addressed ID and route. Request reply generation removes only the unused
origin and its bound component. Saved Request/Notify operation/route/body bytes,
sequence and physical exchange snapshots remain immutable across retries.
Timeouts do not cancel physical handlers or replace operation identities.

## Reviewed focused test source

Replacement row tests cover all five layouts; Some(max)/None expiry; maximum
principal/scalar values and empty payloads; unknown kinds, truncation, overflow,
invalid spans, principal length and expiry representation; incorrect frame
counts and exact table consumption; accepted-prefix no-copy; source-to-final
chunk writes; origin-free control copies; row scratch versus owned storage;
empty segments, count and last-sequence caching; chunk/jumbo ownership; and the
unchanged compact ACK/turn contracts. Native metadata pins every raw offset.

The dual-transport control-authority test sends wrong producer, address ID,
completion kind and response route, verifies no completion is published, then
accepts the correct producer/ID/kind/route and consumes each completion once.
Existing expiry, duplicate cursor, snapshot, exact request retry/origin lifetime,
oversized owed replies, callback permits and blocked-reader tests are adapted.
The publication test additionally preserves exact Event retry snapshots after a
rejection/lost ACK while both recipients share one payload and remain queued.

Source review finds no blocker. Independently verified all 52 files in the
frozen `app-b-native/SHA256SUMS`, the per-command source-before/source-after
equality and successful exit receipts. The preserved logs contain:

| Native gate | Passing checks | Stdout SHA-256 |
| --- | ---: | --- |
| Final default Wire | 200 | `d00a772fd751d5d47338f79381c705f94b585fa4423c46958ef52973767ba25d` |
| Tripwire | 226 | `62d25921a296699c2e190bae2bb6a621bb15b13ba6e9486e831c5d48120cba29` |

The verifier build, 34 Node plus 2 Bun host checks, and native metadata validation
also pass. Actual native ingress/header exports are byte-identical to Stage A's
reviewed 103/2/219-byte contracts; the envelope change does not alter those
application contracts. There are no native failures. Actual target/policy
metadata, callback/recovery and separately measured Stage B Tripwire plus
matched Wire remain required before performance conclusions.
