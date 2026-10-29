# Retained packet experiment: IC and ownership review

Source review frozen, 2026-10-29; actual candidate IC qualification pending.
This lane reads source and frozen results only;
it runs no Cargo command, canonical build, canister, server or benchmark.

## Source and measured boundaries

- Harness baseline: `e230f0494f0c34b3ee83a985dbcecea3f703f225`.
- SDK baseline: `b115bf754ece1d3f2aa0ee5671381163504e98f8`.
- Local IC source: `/srv/shared/ic` at
  `49a94778d9aff90139cadc4f9c14b98b2aae42a4`. This is source research, not a
  claim that this checkout produced the measured executable.
- Measured PocketIC 16.1.0 executable:
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
  Its frozen explain document is
  `playground/tripwire-heavy16-20261029/profiling/pocket-ic-explain-frozen6a.json`,
  catalog `593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8`.
- SDK candidate: `09e68c714fa7966704d2d776df4d7e89a9091efc` in sibling `sdk/`,
  verified clean after freeze. Final `span.rs` SHA-256 is
  `6bf9656d48b92d81876ad16d587b5b78afd2a16d342cddd68cd77d934f9b445d`;
  `shared.rs` is
  `82249798e603b5e64896073f40445b5154989b7fbe1d6fc93a9b0973970947cf`.
- Borrowed app candidate: `2a58e60bf3e51bec6bc1184ed0b969c0d90834c0`
  in sibling `workflow/`, verified clean after freeze.
- Combined transport candidate:
  `4f60af6a7cae5ae68aab0ac7b1db33059c474760` in sibling `transport/`,
  verified clean with SDK `09e68c7`. It includes the borrowed app as
  `e13cf7fd6120b8a7a93e5faafba16354ae40eaf4` (same change as lane `2a58e60b`).
  Final transport source SHA-256 values:
  `transport.rs` = `4908bf5689acb67e37cb801de92891bb8b93d16888bffd53f19135d8bb8e16ba`,
  `transport/tripwire/mod.rs` = `31bf6efbfc33bb6f2101d7e396c993c2e3d2ae53afe7aa3a9d9ba4d08cc89738`,
  `transport/memory/v1.rs` = `8e692d5ce40e841fcc947da98c126975063b9f4f4352b99499885497a07cf5a2`.

## The existing matched result

The original `c-results` and `wire-c-results` under
`/dev/shm/tripwire-round2-20261029/` contain the unchanged full Heavy16 population.
Their JSON `runs[0].nativeMemoryTrace.completedWithMaintenance.replicated`
records:

| Complete primary plus normal maintenance | Tripwire C | Wire C | Tripwire minus Wire |
| --- | ---: | ---: | ---: |
| Instructions | 94,808,165,875 | 93,549,758,138 | +1,258,407,737 |
| Included heap-page instructions | 49,099,120,000 | 47,077,920,000 | +2,021,200,000 |
| Other instructions, by subtraction | 45,709,045,875 | 46,471,838,138 | -762,792,263 |
| First-access region events | 328,151 | 315,629 | +12,522 |
| First-dirty region events | 285,588 | 272,845 | +12,743 |
| Finished replicated entries | 25,051 | 25,091 | -40 |

Both runs completed 18,000 roots, 594,000 graph steps, 180,000 endpoint messages
and 27,600 dispatches in 48 primary rounds with 10.8 seconds of drain and no
ingress rejection. Both reported request-to-completion p50/p95/max of
4.8/12.6/19.2 seconds, followed by one ordinary maintenance round. Physical calls
were 2,422 and 2,434 respectively. These are matched completed work and latency,
not identical message schedules. The page excess is exactly 25,265 region events
times 80,000 instructions. It outweighs Tripwire's smaller other-instruction
component. This establishes the optimization target; it does not attribute each
extra fault to an individual allocation or prove the new candidate improves it.

## IC copy and page-cost facts

`msg_arg_data_copy` obtains a checked ordinary Wasm heap destination and copies
the checked incoming-payload subrange into it. It returns no guest pointer into
argument storage. See local IC `rs/embedders/src/wasmtime_embedder/linker.rs:304`
and `:522`, and `system_api.rs:2660` / `:2699`. A final Nyxus retained allocation
is ordinary Wasm heap, so it can be that direct destination. Filling the admitted
bytes there is one argument-to-final-heap copy; adopting or cloning an owner
does not copy the payload. Tripwire headers and descriptor rows still have their
own bounded reads. The frozen 6a catalog gives this API a 500-instruction base
plus copied bytes, independently of memory first-touch costs.

Stable memory is a separate address space. The stable write replacements emit
`MemoryCopy { dst_mem: stable_memory_index, src_mem: 0 }`; see local IC
`rs/embedders/src/wasm_utils/system_api_replacements.rs:941` and `:1173`.
There is no argument-to-stable copy API. Hylix/Minima require argument to reusable
heap scratch to stable memory, with any engine buffering accounted separately.

The actual frozen 6a rules `ic.memory.heap.access.v1` and
`ic.memory.heap.dirty.v1` each debit 80,000 instructions on the first respective
event in each aligned 64 KiB region in one physical execution. A first write may
pay both, totaling 160,000. Host copies and Wasm reads/writes share the tracker.
A later callback/message starts a fresh epoch; DTS slices preserve the current
physical execution's tracker. This is not a fee per object, allocation, field,
copy or 4 KiB logical accounting page. The local mechanism is
`rs/memory_tracker/src/deterministic.rs:341` / `:366`.

## Proposed ownership and alias proof

`SharedBytes` has private `owner: SharedSlice<u8>`, `start: u32`, `len: u32`.
Its whole-owner constructors check representability. Relative slicing checks
the current range before cloning and cannot broaden it. Owner cloning changes
only retained reference-count metadata; final Drop frees the allocation after
the last descriptor is gone. Empty spans also retain their owner.

The proposed synchronous append builder initializes its fixed capacity once,
keeps the complete owner private and obtains its raw tail pointer before any
span exists. It has no `NyxusData` implementation. Exclusive builder access
serializes appends; the next destination begins at `used`, and previously
published spans end at or before `used`. Only a successfully initialized exact
destination advances `used` and produces a new span. The builder must never lend
the complete owner or construct a mutable reference covering a published
prefix. Neither builder nor source loans cross `await` at transport call sites.

The draft was corrected to project `SharedBytes::as_slice` directly through
private `SharedSlice::as_range_unchecked`, constructing a reference to exactly
the requested range. Its caller supplies the checked private construction/range
invariant, without redundant read-time bounds checks. Forming a whole-owner slice
and then subslicing would unnecessarily cover
the appendable tail. `SharedSlice::len` is now a header-only read, avoiding the
same problem from autoderef to `[u8]`. Header references cover the real sized
header with a zero-length element field, not the dynamic tail; private count
mutation uses `Cell`. The appendable tail is disjoint from header and all lent
published spans.

A safe fill callback receiving `MaybeUninit` can overwrite an initially zeroed
destination with uninitialized elements and then panic or return a foreign/short
slice. The reviewed `UnpublishedBytes` guard zeroes only this unpublished
destination on failure, disarmed only after exact initialized-slice proof. This
restores constructor validity; it records no old state and is not a rollback
journal. A failure leaves `used` unchanged, publishes no owner, and cannot modify
an older span. The guard's callback borrow ends before its failure cleanup runs.

## Admission, retries and retained capacity

Preserve the existing per-frame order: validate descriptor geometry, read the
current accepted cursor and instruction budget, copy only an admitted frame,
commit that `Incoming` and accepted cursor, then check the next frame. Computing
all admission decisions before copying would change the budgeted prefix because
storage cost currently falls between checks. Capacity may be planned from
validated remaining lengths; unused capacity holds zeros, never rejected source
bytes. Duplicate, unauthorized, over-limit, gap-blocked and budget-rejected
payloads must not be fetched or retained.

Each admitted operation/route/body uses a checked span in the same append-only
cohort. Queued entries and outgoing `Exchange` snapshots retain their own
descriptors. Partial ACK removes only the acknowledged queue prefix; its live
snapshot may retain those bytes until the physical exchange finishes and drops.
An uncertain result retains exact bytes, sequence, origin and retry identity.
A logical timeout neither cancels a physical callback nor permits replacing the
request. Existing exchange guards and physical-slot rules remain authoritative.

A remaining live span, retry, completion, publication or snapshot pins its entire
cohort. Mixing short-lived and blocked/future-reader frames therefore retains
finished neighbors until the slowest owner drops. A bounded cohort limits that
amplification. A frame larger than the cohort bound needs an exclusive exact-size
owner; even a following empty span should not attach to that jumbo allocation.
No live owner may be evicted to reclaim its neighboring finished bytes.

The SDK's current direct allocations above 16 KiB begin at a 64 KiB page-aligned
run and have no allocator prefix (`platform/src/transient.rs:150`,
`:572`; Nyxus `allocator.rs:378`). `SharedSlice<u8>` adds two native words.
On wasm64, 65,536 bytes of payload therefore require two pages; 65,520 bytes plus
its 16-byte header fit one page. The transport draft uses
`64 * 1024 - 2 * size_of::<usize>()`. Small slab allocations stay within their
own page spans. This is an allocation-geometry statement, not an observed fee
reduction. Zero-filling unused capacity still costs instructions and memory
writes, so actual instruction results must include it.

Replacing the old `Shared`/`Direct` payload enum with the sole `SharedBytes`
carrier removes the former zero-copy `Rc<NyxusVec<u8>>` adoption path.
`IntoBytes for NyxusVec<u8>` now copies into `SharedBytes`; existing complete
`SharedSlice<u8>` producers still transfer into a whole span without copying.
This is an explicit outbound-copy tradeoff in the candidate, to be included in
complete measurements. A later improvement should fill the final shared owner
at the producer rather than restore a second carrier or old-format adapter.

## Remaining metadata and simpler alternatives

Packing bytes does not pack all mutable metadata. `SharedFrame` still occupies
incoming map nodes; each frame still owns `Rc<SavedOrigin>`; queue/index nodes,
lane cursors, completion records and scheduler controls change on their existing
pages. Snapshot clones and span Drop write the shared allocation's header, which
is beside payload bytes. A read-only payload visit that clones/drops an owner
can therefore dirty that payload region in each new physical execution. Multiple
updates to the same region within one execution pay only one dirty fee, so fewer
refcount instructions do not automatically imply fewer region fees.

If actual ledgers still show scatter, one simpler ownership shape is one retained
span for a complete admitted frame plus its small scalar queue metadata, lending
typed origin/route/body views synchronously from that span. This avoids three
field-level refcount edges and a separate origin object. It requires a complete
frozen frame interpretation contract and measured qualification; it is not an
authorization to introduce a registry, collector, journal or legacy reader.
Other useful cohort boundaries follow the existing receive/priority/physical
exchange lifecycle rather than collecting arbitrary unrelated lifetimes.

## RootSignature and review status

The physical catalog must follow `SharedBytes`' actual `owner/start/len` fields,
the `SharedSlice` non-null typed pointer, and its actual header with `[u8; 0]`
element edge. `SharedBytes`/`SharedText` have their own `span.rs` interpretation
policy, and the typed owner brings `shared.rs` initialization/refcount/Drop/helper
policy. The dynamic tail interpretation remains source-qualified, not inferred
from pointer size. The new transport operation, route and payload aliases must
appear in the actual selected root's catalog and source recipes. There must be
no digest waiver, old carrier adapter or runtime schema registry.

The SDK source includes focused checks for disjoint appends while an earlier
borrow is live, empty/capacity/overflow cases, adversarial callback failure,
UTF-8 range preservation and final owner Drop. Its `memory-abi/tests/shared_spans.rs`
fixture compiles a real private child module beneath a root catalog and follows
the actual header/u32/zero-tail graph. The SDK lane's preserved logs under
`research/experiments/2026-10-29-tripwire-packets/sdk-span-native/` confirm
19 collection tests, 9 ABI/interpretation tests and 16 documentation tests pass.
This reviewer checked the logs without running Cargo. Changed-file formatting,
diff checks and 381 SDK documentation links pass; the retained workspace-format
log reports unrelated pre-existing formatting differences. The real application
root descriptor and actual canister checks remain build-owner evidence.

## Borrowed application dispatch

`with_command` lends `CommandRef` through a higher-ranked callback. Its
`NatRef`/topic/memo fields borrow the same retained packet; the return type is
independent of the scoped lifetime. `dispatch_command` keeps handler failures in
an inner `Result`, so malformed admission blocks the addressed request while a
storage/handler error still propagates. Synchronous Rechain prepare/commit and
block publication complete before the packet scope ends. Reducer plans contain
owned scalar business state, not packet references.

The fieldwise serialization proof is concrete: `NatRef` uses the same
`serialize_bytes` as `Nat`; `IntRef` serializes `(bool, NatRef)` exactly as owned
`Int` serializes `(bool, Nat)`; `CommandRef`/`ActionRef` retain declaration order;
`MetadataRef` preserves `None` versus `Some(empty)`, exact memo bytes and both
timestamp options. Replay hashes retain their framing and omit receipt time.
`NatRef` rejects a trailing zero and accepts empty zero and arbitrary-width
canonical magnitudes, matching `Nat`. Values above u64 still reach the existing
reducer's `InvalidUnits` rejection rather than being narrowed at admission.

`dispatch_reply_numbers` opens the nested result in place. It validates the
result branch, caller representation and `has_metrics` boolean before the
original successful block's u64-domain `expect`. Metrics' numeric values already
occupy a complete checked fixed header and require no additional semantic
validation or owned `Metrics` record when the workflow does not use them. Errors
retain the existing typed error decoder. This preserves malformed-input handling
and the original out-of-domain panic after complete relevant validation.

The source includes direct owned/borrowed byte comparisons in both Wire and
Tripwire paths, including arbitrary-width Nats, negative Int and optional memo
cases; packet pointer containment; malformed Nat and flag checks; and reply
truncation/metrics/domain cases. The stack `CommandInput` tests independently
construct the original Memo/FanoutMemo/RelayMemo and owned Command for all seven
workflow names and representative u64 extremes, then compare both exact
Tripwire and Wire bytes and confirm the topic stays borrowed. Final passing
logs remain to be confirmed.

The borrowed app lane's `fourcans-tripwire-v3.log` at
`/dev/shm/tripwire-packets-workflow-20261029/logs/` records 29 passing native
tests. That log precedes the final scalar Observe response addition and explicit
Wire-error conversion. The first default build's conversion failure is preserved
in `fourcans-rechain-default-v3.log`; the frozen source maps that decode error
explicitly to the existing codec-rejection path. Default and final combined
reruns belong to the integration owner. `ObserveOutputNumbers` uses the existing
read-only scalar selector, canonical stack magnitude and the exact original
output schema; its final exact-byte test is source-reviewed but not claimed to
have run in the earlier v3 log.

The combined transport lane's frozen native record is
`transport/research/experiments/2026-10-29-tripwire-packets/transport-native.json`.
This reviewer independently summed and hashed its preserved logs:

| Frozen combined native gate | Passing tests | Suites | Log SHA-256 |
| --- | ---: | ---: | --- |
| Default Wire | 199 | 18 | `ec9394dcb6920fc61b72da1b5dfea6786ebf73d1c7d471636e0f0d54528c8562` |
| Tripwire workload | 223 | 18 | `2df89fdacb90658f8ed5bb054c8c2f04862c07c56c08d9584862ed1330157a1f` |

Both logs at `/dev/shm/tripwire-packets-transport-native/` report zero failed
tests and no compilation errors. They include the final Wire conversion and
scalar Observe additions, plus all four new transport tests. Existing
queue-growth/partial-ACK, snapshot, exact-retry and callback-permit checks remain
present and pass. This supersedes the earlier isolated app test gap while
preserving its failure evidence.

Frozen source review accepts final span cleanup, exact-range aliasing,
transport ordering, retry/snapshot ownership and borrowed dispatch with no
source blockers. Actual application catalog evidence and IC qualification remain
pending. Native Takt progress already uses typed retained state; this experiment
does not remove a supposed per-step encoded snapshot absent from the baseline.
`takt/src/engine.rs:1885` still clones `(*task.input)` into the handler, and the
workflow Request's derived Clone copies its Nyxus topic/blocks vectors. The
candidate removes reconstructed command/magnitude/memo/reply values around that
path; it does not eliminate all native input snapshots or make every graph step
mutate one fixed record in place. No new mutable packet projection is introduced.
