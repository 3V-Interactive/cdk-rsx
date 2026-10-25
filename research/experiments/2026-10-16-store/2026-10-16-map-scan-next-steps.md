# Next Store experiments for ordered Map scans

16 October 2026. Read-only source review after adding the scoped Map cursor and
the focused 100,000-record workload. No implementation or new benchmark was
performed for this note. The checksum-qualified rerun is authoritative for
performance; the earlier entry-consumption diagnostic must not be quoted as a
final entry-scan result. Recommendations below are hypotheses, not speedups.

The strongest next experiment is **bounded immutable scan batches with one
payload window per leaf**, supported by shared Store access primitives. Keep the
current tree, root ownership and application service model. Metadata admission
is already cached; repeating less work within a proven immutable interval is
more promising than merely enlarging those caches.

## What the current call actually does

The [benchmark endpoint](../../../bench/common/endpoints.rs:85) runs as an update for
instruction measurement but calls `root::read`. Its cursor therefore uses
`Query::read`, which directly invokes its closure: it does **not** acquire the
outer `Update` frame's `RefCell` on every step. The Store's internal cache and
scratch cells still have their own short borrows. Root binding/startup and SDK
argument/reply work are not repeated for each visited entry.
[Access implementations](../../../ver1/crates/cdk-rsx-store/src/binding.rs:57),
[host access](../../../ver1/crates/cdk-rsx/src/wasm.rs:111).

| Frequency | Current source-level work |
| --- | --- |
| Once on cursor creation | Check Map resource and schema; descend from root; decode the initial leaf into owned keys and payload locations. |
| Every `next`/`next_key` | Scoped access call; fetch cached resource metadata; recheck kind, schema and root/length consistency; compare revision. |
| Every value returned by `next` | Resolve the value slab through the block cache; check its requested range; take/restore reusable scratch; enter the backing byte callback; decode the value. |
| On each new leaf | Admit the index allocation, read its bounded bytes and decode all its keys/framing into a fresh `Vec`; turn that into the cursor's `VecDeque`. The first requested value also admits this leaf's payload slab. |

Sources: [scoped cursor](../../../ver1/crates/cdk-rsx-store/src/binding/collections.rs:55),
[resource checks](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:255),
[cursor construction](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:547),
[cursor advancement](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:1369),
[value reads](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:1002),
[node decoding](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:1231).

Important limits on that interpretation:

- Cached descriptor reads do not reread persisted descriptors. Cached block
  reads do not reread allocator headers or live-start bits. Those allocation
  checks are approximately per newly encountered leaf/slab, **not per entry**.
  A leaf has up to 32 entries sharing one value slab.
- `Read` metadata hits still compare Store identity and look up cached facts;
  `Write` hits additionally validate current serial, owner, liveness and storage.
  `InlineCache` has one pinned entry plus a `BTreeMap`, with bounds of 64
  descriptors and 128 blocks; it is not LRU.
- Scratch reuse avoids repeated payload allocations but does not cache payload
  bytes. A retained backend lends each requested value window. The IC stable
  backend uses the default scratch path, issuing a stable read for each window.
  For scalar values this can mean a separate eight-byte read for every entry.
- Keys are decoded once per loaded leaf; `EncodedBytes` also keeps their encoded
  form. Small scalar keys fit its inline buffer, so this is not a separate heap
  allocation per key. The cursor currently uses the general node representation
  also needed by mutation code.
- Existing `range` is not yet a batching solution: it calls `prepare`, then
  `next`, which calls `prepare` again. It still requests each value separately.

Sources: [read caches](../../../ver1/crates/cdk-rsx-store/src/storage.rs:744),
[cache organization](../../../ver1/crates/cdk-rsx-store/src/storage.rs:648),
[write checks](../../../ver1/crates/cdk-rsx-store/src/storage.rs:1644),
[scratch lending](../../../ver1/crates/cdk-rsx-store/src/storage.rs:1309),
[default copying backend](../../../ver1/crates/cdk-rsx-store/src/memory.rs:114),
[retained lending](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs:138),
[stable reads](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs:245),
[encoded keys](../../../ver1/crates/cdk-rsx-store/src/codec/encoded.rs:11),
[range loop](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:588).

The matching mo:fast `find` is ordinary Motoko traversal over already resident
node arrays and existing entry tuples. It passes their members to the predicate
and returns the stored tuple; it does not pass each value through a Store codec
and allocation-admission API. Iterator mutation invalidation is an API contract
there, whereas RSX actively checks it. This explains concrete differences but
does not establish their respective instruction shares.
[Semantic comparison](2026-10-16-map-search-semantics.md),
[mo:fast find](/srv/shared/code/motoko_experiments/plugins/packages/fast/src/Map.mo:337).

## Experiments in priority order

1. **Bound the operation, then borrow once.** Add collection-internal scan
   execution under one immutable access borrow. At entry, admit resource
   identity/owner/liveness/schema and validate the cursor revision. No Store
   mutation can occur before that borrow ends, so per-entry resource and
   revision checks are redundant within this interval. Revalidate at the next
   interval. A shared Store session abstraction can serve Map, NodeStore,
   sequence cursors and future spatial/index traversals. It must carry actual
   authority, not expose unchecked offsets as a convenient public shortcut.
2. **Read a bounded leaf payload window once.** Within that interval, admit a
   leaf's slab once and lend its used range on retained memory or copy that
   range once on stable memory. Decode requested values from the resulting
   window. This removes repeated Store/cache/scratch/backend entry, not merely
   repeated schema checks. Keep a byte budget: a large-value leaf must not
   force copying every value when the caller requests one. Key-only scans
   continue to request no value slab at all. Do not add a universal page cache;
   prior stable-fetch experiments already showed workload-dependent regressions.
3. **Avoid mutation-shaped temporary records for reading.** After measuring
   the shared interval/window changes, consider a bounded encoded leaf reader
   that advances positions without constructing every `Key { value, bytes }`
   and `Entry`. This is a read-path representation improvement, not a new tree
   algorithm. Variable-width codecs, ordering and malformed-length checks still
   apply. Keep this as a separate measured change.

There is an opportunity to preserve the existing `next()` authoring form:
`root::read` already excludes Store mutation for its entire scope. A cursor
whose sealed access capability carries that immutable-scope proof could reuse
admission for the whole scope. The raw cursor may survive different Store read
calls, and an update-scoped cursor permits writes between steps, so neither can
silently receive the same exemption. A shared session mechanism should encode
this difference instead of testing a public runtime flag supplied by callers.

Proposed application forms are `cursor.read_page(limit)` for owned bounded
results and a bounded `try_fold`/`find` for scalar results without a result
vector. Names and signatures are not implemented. Preserve ordinary `next()`
for callers that interleave service writes between individual steps. A callback
inside the borrowed scan must be nonmutating; a captured update view cannot be
allowed to invalidate bytes being read. As with current `edit`, a runtime borrow
guard can reject reentry, but the API should make this restriction clear rather
than imply arbitrary callbacks are safe. No view, session or borrowed slice may
escape the scope or be retained for an async continuation.

Admission of a resource alone does not prove an arbitrary allocation belongs to
it. Each newly followed block still needs ownership/incarnation/bounds admission,
or a collection-private proof satisfying the existing unsafe private-link
contract. Reusing that proof inside an immutable interval is valid; keeping an
unchecked pointer across released access, free/reuse, retirement or native
memory growth is not. Keep public stale-handle and wrong-owner rejection intact.
[Private-link obligations](../../../ver1/crates/cdk-rsx-store/src/storage.rs:111).

## Qualification and measurement

Keep exact lookup, seek-and-consume, keys-only scan, entry scan and predicate
find separate. The present predicate compares keys but the RSX loop calls
`next`, so source code requests values on every visited entry; changing only
RSX to `next_key` would change the compared access path. Measure a key-only
predicate as an explicitly separate workload. Do not replace the linear scan
with `get` simply because this benchmark's predicate can be indexed.

First instrument counts of metadata requests, block-cache hits/misses, backing
read calls/bytes, scratch operations and temporary allocations. Instrumentation
must forward optimized methods faithfully; it is diagnostic, not the final
performance artifact. Compare each experiment on frozen actual wasm64 artifacts
under the same PocketIC, with full checksums/visit counts, retained and stable
placements, first and repeated intervals, and small/bounded-large values.
Report body and loop counters separately. Source-level work is not an instruction
profile, and byte counts do not establish physical page-fault costs.

Required behavior gates are bounded result memory, early-stop position,
cross-leaf order, valid exclusive/inclusive bounds, no value reads for keys-only
access, cursor invalidation after replacement/insertion/removal, unrelated
service writes between batches, alias/retirement/reuse rejection, and prevention
of scope escape. The existing root graph, IC rollback and upgrade tests remain
qualification gates; scanning must not introduce a second persistence or
transaction mechanism.
