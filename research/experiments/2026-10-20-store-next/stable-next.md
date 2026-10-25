# Remaining stable hot paths: read-only architectural review

This review uses qualified source
[`0ad3bf60c467b3f70ac276a141f899d6b6e0b5cc`](https://github.com/Neutrinomic/cdk-rsx/commit/0ad3bf60c467b3f70ac276a141f899d6b6e0b5cc),
with report-only HEAD `eb934985ef6d8bfcd8ca9de704ec5980cca3fc3d`.
Its uninstrumented Wasm is
`2972dea30287efcef51a21c31d1b1e6a800b59fef42a92966b20c918cfa4ced7`:
[build manifest](../../../rrt/tmp/store-round2/performance/readwith-build/manifest.json),
[exact source archive](../../../rrt/tmp/store-round2/performance/readwith-build/reactor_cell.source-archive.json.gz),
[Wasm](../../../rrt/tmp/store-round2/performance/readwith-build/reactor_cell.wasm).
Source links below describe that base; ongoing authoring/ownership integration
and its combined qualification are separate. No code or new measurement was
produced for this review.

## Evidence and limits

The [qualified Heavy16 audit](../../../rrt/tmp/store-round2/performance/readwith-heavy16/heavy16-audit.json)
reports 1,132,656,131,451 complete instructions / 188 rounds for the unchanged
19,200 workflows, 594,000 visits, 202,800 attempts and 27,600 blocks. Retained
control `d24e60873685546bf669165c34d567afa893906ae665f03591532a7646719ac3`,
source `44c9a3c006f9c6285fa8c59c27a60530c914b26d`, uses
105,190,233,309 / 49. The remaining instruction ratio is 10.77. These are complete
matched workload results, including ordinary maintenance, rather than operation
microbenchmarks. See [performance qualification](performance.md).

Selected stable Reactor turns consume 896,684,517,683 instructions, 79.17% of
the complete total. Their recorded heap tracking debit is 4,718,000,000; stable
source tracking is not included in that heap trace field. The original stable
control's conservative bound places at least 89.695% of its Reactor-turn
instructions outside heap and stable first-touch fees; that historical bound
must not be silently transferred to this different candidate and schedule.

The [equally instrumented selected screen](../../../rrt/tmp/store-round2/performance/readwith-profile.json)
captures all 52 turns of 64 workflows in 13 rounds. Its observed turn total is
2,590,803,255. Raw nonempty read/write `20+n` debit is 290,674,109, or 11.22%.
Provider/logical traffic and stable allocation/growth counts equal the Map-only
screen, while observed instructions fall 14.86%. The remainder includes ordinary
Wasm, transient allocation/initialization/copy, changed heap first-touch fees and
other API work. Neither this screen nor the full trace attributes percentages
to the three sources below. Their ranking is an architectural hypothesis.

## Shared arena and collection boundary

The shared arena should own allocation/free/resize, byte access, allocation
identity and the dynamic safety checks needed to use those bytes. It should
remain independent of B-tree nodes, queues, rows, Wire payloads, application
placement and access predictions. Retained kernel anchors are allowed; removing
them or making roots heap-independent is outside this work.

Collections should choose layout, initialized logical intervals, chunk/read
window sizes and operation-local buffer reuse. A buffer is still heap work:
allocation, initialization, copying, lifetime and touched pages all matter.
Larger windows trade fewer API calls against extra copied bytes and scratch
charges. They must be measured as part of the whole workload, rather than
assumed free. No general cache, prefetcher, persistent decoded heap substitute or
allocator-managed collection placement is proposed.

## First priority: remove record and ownership identity serialization

[Store Write::drop](../../../ver1/crates/cdk-rsx-store/src/stable.rs#L141) and
[collection Edit::drop](../../../ver1/crates/cdk-rsx-collections/src/stable/mod.rs#L123)
allocate a buffer, encode the complete fixed record and publish it on every
guard drop. A nested value edit can also republish enclosing descriptors whose
root/count did not change. Runtime metric helpers similarly open and publish
the complete shared record for individual counters
([RuntimeView::record](../../../rrts/crates/cdk-rsx-rrts-takt/src/runtime.rs#L187)).

[save_execution/save_node](../../../rrts/crates/cdk-rsx-rrts-takt/src/engine.rs#L563)
first make a new-row snapshot through an encode/decode round trip
([snapshot](../../../rrts/crates/cdk-rsx-rrts-common/src/stable.rs#L21)). After
replacement, [retire_changed](../../../rrts/crates/cdk-rsx-rrts-takt/src/memory/v1.rs#L505)
encodes old and new owning fields into separate buffers to compare identity.
This is extra serialization beyond the real stable read/write boundary.
Retained save paths replace typed values directly.

The next experiment should replace those round trips with compact, explicit
owner identities and variant tags: payload/Rc allocation identity, slice identity
and which optional owner exists. Existing `ptr_eq`/`same` operations already
express much of that comparison. Capturing only the new ownership identities
before insertion avoids manufacturing another complete row snapshot. Batch
local changes within the existing synchronous commit window and distinguish
descriptor changes from value-only edits. A `DerefMut` dirty bit alone does not
recognize that editing a Map row can leave its root/count descriptor unchanged.

This must preserve exact transfer/share/retire behavior. Dispose displaced
owners after guards release, preserve retirement of temporary owners created
and consumed before publication, and keep handler/size callbacks outside mutable
row loans. Do not replace explicit identity handling with another generic
encoded-diff or object-graph engine. This is the first proposed experiment,
before wider buffering or kernel changes.

## Second priority: collection geometry and sequential windows

[Map point access](../../../ver1/crates/cdk-rsx-collections/src/stable/map.rs#L226)
still reads a complete compiled node, including unrelated value bytes.
Structural insertion/deletion decodes and rewrites whole nodes. Its geometry
targets 4,080 bytes and keeps at least three keys. Stable
[NodeTable](../../../rrts/crates/cdk-rsx-rrts-takt/src/memory/node_table.rs#L5)
uses this generic tree for the small live node set; the
[retained NodeTable](../../../rrt/crates/cdk-rsx-takt/src/memory/node_table.rs#L34)
instead has a compact sorted vector, singleton allocation and direct replacement.
A collection-owned sorted/chunked table could preserve full sparse IDs, range
order and current deletion semantics without reading several wide rows for
every singleton access. A Map layout separating search keys from wide values
is another option. Neither has a measured Heavy16 benefit yet.

[Queue::iter](../../../ver1/crates/cdk-rsx-collections/src/stable/sequence.rs#L185)
calls `get` for each element. Each `get` allocates a fresh element buffer, and
[Arena::read](../../../ver1/crates/cdk-rsx-stable/src/arena.rs#L406) currently
combines header and payload by reading the entire allocation prefix through
`at+len` when that end is at most 4,080 bytes.

For a head-zero ring of 128 twenty-byte Work rows, all accesses use that path.
The raw read lengths sum to:

```text
sum(i = 0..127) [16 + 20*i + 20]
  = 16*128 + 20*128*129/2
  = 167,168 bytes, for 2,560 requested payload bytes
```

That is source arithmetic for this shape, not measured queue occupancy, an
attribution to the diagnostic, or a forecast instruction saving. It excludes
the additional `20` per raw API call. Later offsets can instead use the separate
header/payload fallback, so the formula is not valid for arbitrary lengths or
ring heads.

Collection-owned bounded sequential windows could reuse one buffer for iteration
and acknowledgement removal, respecting wrap, item/byte limits and prefix order.
The [outgoing batch traversal](../../../rrts/crates/cdk-rsx-rrts-reactor/src/transport.rs#L1366)
and [acknowledgement removal](../../../rrts/crates/cdk-rsx-rrts-reactor/src/transport.rs#L1475)
are concrete callers. Bitwise copying decoded or encoded handles is not a new
owning edge; acknowledged removal must still transfer and retire each actual
owner exactly once. Whole-ring growth copies are geometric expansion work,
not a rebuild on each ordinary push/pop, and are a lower initial priority.

## Third priority: immutable byte-carrier conversion layers

[SharedSlice::as_slice](../../../rrts/crates/cdk-rsx-rrts-common/src/stable.rs#L203)
first materializes a raw `Bytes` Vec and then decodes into a second typed Vec,
including for `u8`. New snapshots reset both lazy buffers. Cold `Bytes::len`
reads the allocation header separately. The saved request path materializes
arguments into a transient DTO, then
[PreparedRequest::saved_args](../../../rrts/crates/cdk-rsx-rrts-takt/src/engine.rs#L100)
allocates another stable byte copy at each Reactor attempt through the
[adapter](../../../rrts/crates/cdk-rsx-rrts-takt/src/adapters.rs#L71).

Options are a direct byte carrier without the second typed buffer, immutable
length in the carrier, and sharing the original saved body into a new durable
Reactor attachment. Inline length widens descriptors and changes node geometry;
it is not a cost-free metadata reduction. Keep materialized DTOs for native
async calls, which execute after the Store scope ends. Keep typed payload decode
where a handler needs the actual application value; opaque transfer need not
decode and reencode an unchanged value. Retry identity, body bytes, route,
expiry and uncertainty rules remain exact.

## Narrow allocation views: possible boundary, not a frame cache

[Header/bounds validation](../../../ver1/crates/cdk-rsx-stable/src/arena.rs#L221)
currently proves address/alignment, live generation, valid capacity and logical
extent before ordinary byte access. Collection checks additionally prove node
counts, indices and initialized logical intervals. Codec reconstructs trusted
descriptors; it neither creates owning edges nor proves current liveness.

A private allocation view could validate live generation and extent once inside
one existing [with_storage_read callback](../../../ver1/crates/cdk-rsx-stable/src/context.rs#L172),
then perform collection-geometry-proven subreads. That shared provider borrow
excludes retirement, resize and reuse for its entire lifetime. A mutable view
must exclusively borrow Storage, end before structural free/resize/allocation
or callbacks, and be rebound afterward. Fixed geometry can establish constant
field extents at build time; dynamic indices and logical lengths still need
their appropriate checks. Initialization follows the collection's publication
invariant, not merely the allocation capacity.

Current decoded snapshots and `ContextLoan` do not pin an allocation. RRts
trusted snapshot aliases can survive the short provider borrow; a later owner
retirement can invalidate their Block. Consequently checking once per actor
frame, or once in Codec::decode, cannot authorize all later accesses. Keep
epoch/escape checks, fresh binding checks after invalidation, and the existing
forgotten-guard/rollback guarantees. The native analogy is a borrowed live
allocation, not an unchecked persisted pointer. An internal view must not add a
new per-access heap allocation or become an unsafe ordinary application API.

IC review agrees with this lifetime argument but identifies a cost trap: a
standalone header-validation read can consume the first stable-page read fast
path. The following payload read may then add 80k source mapping instructions,
even while copying fewer bytes. Fuse validation with the first requested span
where appropriate and qualify actual traces before assuming a win. Every later
nonempty read/write still pays `20+n`; 4 KiB collection windows are not the
native 64 KiB tracking granularity. See the pinned
[IC cost findings](../2026-10-20-stable-runtime/ic-costs.md).

The next experimental order is ownership identity/snapshot removal, publication
scope reduction, then collection-owned windows/layout and byte-carrier work.
These experiments are deferred until the ongoing combined round is measured.
Any selected implementation still needs matched uninstrumented Heavy16 and
applicable ownership, conversion, KEEP and rollback qualification. This review
does not promise that the proposed changes close the remaining 10.77x gap.
