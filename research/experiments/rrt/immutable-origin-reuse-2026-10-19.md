# Immutable origin reuse — source review, 2026-10-19

Recommend a small **bytes/text-only native experiment**, after authorization.
Keep each owned Vec/String and its existing deep Clone. A private, non-owning
origin hint can avoid allocating and copying a new persistent NativeBytes when
an unchanged lifted value is lowered again. Do not change BoundedVec, add Rc/COW,
change Native's authoring trait or launch an application build in this first trial.
There is no implementation or new timing result in this report.

## What can be reused

At `ec03e771`, `codec.rs:704–886` gives BoundedBytes/String private Vec/String
storage, immutable slice/string access and consuming extraction. Their ordinary
constructors and Codec decoders create values without an origin. Native lift
already reads the external immutable NativeBytes into an owned buffer; assign a
hint only **after** its existing declared-bound/UTF-8 checks succeed. Keep that
owned copy across await. Clone copies the bytes as today and copies the hint;
`into_vec`/`into_string` discards the hint. There is no persistent lifetime pin.

On lower, lengths at most32 retain the existing inline path and require no origin
lookup. For longer bytes/text, a matching live origin can reconstruct the same
ByteSlot. Otherwise the unchanged fresh-copy path constructs a new NativeBytes
from the owned buffer. No borrowed arena pointer, Store capability, registry or
new persistent field is needed. ByteSlot/NativeSlice layout, codecs, framing,
canonical bytes and root signatures can remain unchanged.

All logical traits must keep their current value-only behavior. Adding a field
must not let derived Eq/Ord/Hash/Debug start observing origin IDs; preserve the
existing tuple-style Debug and string Display too. Existing public constructors,
consuming conversions and ordinary generic bounds stay unchanged. The wrappers
currently have no direct Candid/serde derive: transport uses Vec/String DTOs;
origin must never enter those DTOs or Codec reference visitors.

The [materialization report](immutable-payload-materialization-2026-10-19.md)
and [prior elision analysis](fresh-local-native-proof-2026-10-19.md) explain why
an unconditional shortcut around arbitrary Native lift is unsound: custom
conversion can fail/normalize and user Clone/Drop can have effects. This trial
keeps every lift, deep Clone and unrelated custom Native callback. It replaces
only the builtin bytes/text lowering implementation's fresh immutable backing.
Allocation failure can disappear when an allocation is avoided; declared payload
admission limits and fallback construction failures are not removed.

## Exact validity and lifetime boundary

A hint is not authority. Reuse requires the same transient Store session plus
full resource identity, current owner, active liveness, retained placement,
NativeBytes kind/schema, root and matching length through ordinary Store
admission. Wrong Store/owner, stale/retired/missing origin or incompatible
metadata is a soft miss, not a new rejection of an otherwise valid owned value.
Do not catch corruption/backend failures as ordinary cache misses or suppress
persistent mutation failures.

Do not require positive inbound count: a last-detached resource remains ACTIVE
until the current Write finalizes. Reattachment in that Write must use normal
positive-before-negative counted publication. The hint itself retains nothing;
after final retirement, lower copies its owned bytes into fresh storage. No
resource is resurrected and bounded reclamation keeps its existing work units.

**StoreId plus resource serial is insufficient across native rollback.** The
native test host snapshots memory, catches a trap and replaces the Store with
`Store::open(restored)`. Counters are restored too. An owned value leaked from
the aborted native scope can carry an identity later reissued for different,
same-length bytes. Independent writable image forks are already unsupported;
this is a supported restore boundary, not a proposal for fork support.

The checked existing candidates do not supply the required session identity:
StoreId/OwnerId persist; block incarnations and fresh_token counters roll back;
metadata caches have no stable session token; the SDK Lease is a per-access
AtomicBool. Store addresses are unsuitable because HostedStore moves its Store.
The SDK does retain the same Store between ordinary messages (`wasm.rs:84–101`),
so a per-open identity preserves the desired await window.

The smallest new prerequisite is a transient opaque, non-repeating Store-open
stamp, issued on format/open and stored outside persistent metadata. An optional
hidden StoreRead method defaults to no stamp; native Read/Write forward it.
Unrecognized adapters, MigrationWrite and BirthWrite initially keep the default,
preserving ordinary construction and upgrade behavior. Reopen/host restoration
gets another stamp and simply misses. Do not use persisted fresh_token, clocks,
addresses, or cross-session payload hashing/readback. Stamp exhaustion must
only disable reuse. It must carry no lease and preserve Send/Sync properties.
The IC reviewer independently verified this restore/open boundary; no reviewer
build or execution was requested.

## Actual RRT opportunity and limits

Chat Send stores `body: BoundedBytes<4096>` and failure text. Its ordinary body
is carried unchanged through Request clones, sequence updates, optional direct
copy and remote reply construction. This supplies a concrete external-byte
reuse case. Command creation and Candid preparation still copy from
`as_slice()` into DTOs; origin reuse does not remove that work or Reactor's
separate saved-byte serialization path. Successful failure text is empty.

All seven Fourcans Requests have topic bytes and `blocks: BoundedVec<u64,32>`.
Normal topics are empty, so the initial bytes-only trial should not promise a
Fourcans gain. Block-changing operations push/merge, while fanout's twelve
branches keep an empty vector until Close. There is no twelve-way nonempty
fanout reuse to claim. Static terminal lengths and the existing synthetic
96-byte counter fixture are not dynamic IC reuse frequencies.

BoundedVec is **mutable today**: `bounded.rs:14–40` exposes push, pop and
as_mut_slice despite immutable Deref. Any later hint must be invalidated before
all such calls, even a no-op or rejected call. Arbitrary T can have interior
mutability, effectful Clone, fallible/normalizing Native conversion or custom
Retained writers; reference depth proves none of these pure. A later scalar-u64
restriction or conservative compiled proof could be investigated separately.
No vector callback, generic bound or representation changes belong in this trial.

Keeping Vec/String avoids another allocation, changes to Clone/Drop, consuming
conversion cost and Rc's Send/Sync consequences. The tradeoff is a larger
transient wrapper and an O(1) metadata check; neither changes persisted head
width. Empty/small bodies could regress from larger temporary copies even
without a lookup. Measure these cases rather than projecting a win from saved
persistent allocation alone. Shared owned bytes are a separate hypothesis.

## Minimum source plan and cheap decision gate

1. `storage.rs`: one private open stamp, a hidden conservative StoreRead hook,
   and forwarding in actual Read/Write only. No persistent format/cache changes.
2. `codec.rs`: private origin fields for BoundedBytes/String, native-only internal
   construction/access helpers, and explicit value-only trait implementations.
3. `retained/dynamic.rs`: attach hints after successful builtin lift; validate and
   reuse external NativeBytes on lower, otherwise run the existing path. Leave
   NativeSlice, vector/natural lowering and Reactor's direct ByteSlot API alone.
4. Focused native tests: equal bytes/different origins, inline boundaries32/33,
   wrong Store/owner, last-detach/reattach, retirement/reclaim/serial reuse,
   old owned values after reopen and trap restoration, unchanged codecs/ABIs,
   retained+stable parents, and adapters/upgrade constructors taking fallback.
5. One matched existing Takt/payload native harness with bodies0/16/96/250/4096,
   Local and owned-input handler paths. Count fresh NativeBytes and real resource
   cleanup separately from owned-buffer copies. Keep work/results/limits exact.
   Reject if empty/small costs outweigh useful Chat-sized reuse; no IC/full Chat
   build before a native mechanism gain and independent source review.

This applies Motoko's immutable sharing idea to backing resources without giving
Rust futures borrowed retained memory or replacing counted ownership with GC.
The owned snapshot remains the value; the hint only chooses cheaper storage.
