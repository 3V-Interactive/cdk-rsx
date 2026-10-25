# Larger native access and ownership opportunities

Two experiments have a clearer source basis than further cache-size tuning:
**scoped native field access** and **counted ownership publication**. Both can
remove repeated work while preserving the existing identity and lifetime model.
Compact native references are feasible only with a context-aware slot boundary;
their direct size benefit is too limited to nominate first. None is implemented,
compiled or measured here. The [source receipt](native-access-ownership-opportunities-2026-10-19.json)
pins 16 local files and seven byte-verified public primary sources.

The review uses exact SDK `c12487e6` and NativeMap/Takt `87e836c4`, as separate
source views. It does not imply that their combination is qualified. The fresh
[E44 coarse profile](../../../rrt/research/phase4-coarse-profile-2026-10-19.md)
had metadata reads at 14.98%, ownership retain/release at 11.99%, and Cell get/set
at 12.19% of its instrumented total. Its 11.54% overhead, short workload and
pre-NativeMap/pre-cache source prevent projecting those shares onto the current
5.69-times-Motoko full-eight instruction result. These categories overlap the
proposed mechanisms; their percentages are not additive available savings.

## What the representations actually do

[ResourceId](../../crates/cdk-rsx-store/src/identity.rs) contains a 16-byte image
identity and two full u64 values, slot and serial: 32 bytes. Store reopen validates
the image against each backing domain. Handle admission additionally checks
serial, liveness, owner, storage and the typed resource/root contract. A backend
region loan supplies initialized bounded bytes for one exclusive or immutable
borrow; it grants no independent authority to follow an arbitrary offset.
[Memory](../../crates/cdk-rsx-store/src/memory.rs),
[region capabilities](../../crates/cdk-rsx-store/src/memory/region.rs).
The c124 unsafe Memory contract also requires one lifetime-unique, truthful
backing authority: no second writer or interior mutation through an alias. A
clone may copy an image, not share writable bytes. Reusing checked metadata
depends on that contract; it does not make arbitrary addresses trusted. Native
hosts must restore the full image after an abort before reusing the Store.

Native Cell, NativeSlice and collection handles embed that full identity.
[Native](../../crates/cdk-rsx-store/src/retained/value.rs) separates application
values from compiled slots, but `Retained::read` and `visit_references` are
context-free, and every Retained type has a blanket Native implementation.
A Cell handle therefore remains a full ResourceId even inside a native slot.
Dropping its StoreId without changing this boundary would silently manufacture
wrong-image handles. The ownership trie already has a safe narrower precedent:
its leaf persists only slot plus serial and `read_edge_payload` restores the
Store domain from the owning Store. Allocation headers do the same. Compressing
native handles would not shrink those already-relative metadata identities.

The [NativeMap adapter](../../crates/cdk-rsx-collections/src/retained/native_map.rs)
lifts a whole slot into a detached value; its
[private-slot map](../../crates/cdk-rsx-collections/src/retained/map/indirect.rs)
reads and writes the complete fixed value extent. Takt's Node and Execution are
private heads. Their immutable ValueSlot fields are copied as slots, rather than
implicitly decoding every application Data/Error payload on every Node lookup.
Thus a claim that every head lookup allocates all its dynamic Data would be
incorrect. Whole-slot writes and materialization still give field access a
plausible opportunity; LLVM may eliminate unused read copies, so logical bytes
alone do not establish emitted Wasm traffic.

At the exact measured Motoko revision `9f6ebeedc`, the local read-only source is
`/srv/shared/code/motoko_experiments/motoko_sha`. Its backend is `src/codegen/compile.ml`;
`compile_enhanced.ml` belongs to a different checkout. The EOP runtime uses
one-word tagged values, an object header containing tag/forwarding/hash-blob
references, and pointer-valued fields. The backend emits word field loads/stores.
This explains why accessing a scalar need not materialize a containing record.
[Exact RTS layout](https://raw.githubusercontent.com/dfinity/motoko/9f6ebeedc547e389a0529b4c91442e46b88fcbe0/rts/motoko-rts/src/types.rs),
[exact compiler](https://raw.githubusercontent.com/dfinity/motoko/9f6ebeedc547e389a0529b4c91442e46b88fcbe0/src/codegen/compile.ml).

Motoko also has incremental write/allocation barriers, forwarding and a tagged
pointer visitor. Its cheap field representation is supported by that runtime;
it is not evidence that RSX can omit serials, exact ownership or bounded cleanup.
The source checkout now matches the reported measured compiler revision, but no
new assertion about linked compiler/RTS artifact provenance is made here.
[Barriers](https://raw.githubusercontent.com/dfinity/motoko/9f6ebeedc547e389a0529b4c91442e46b88fcbe0/rts/motoko-rts/src/gc/incremental/barriers.rs),
[visitor](https://raw.githubusercontent.com/dfinity/motoko/9f6ebeedc547e389a0529b4c91442e46b88fcbe0/rts/motoko-rts/src/visitor/enhanced.rs).

## First: one admitted record, compiled field projections

Extend the existing typed native boundary so a collection can lend a generated
read view or edit a declared set of fields of its current live entry. The owning
collection admits its full identity and current index entry once. Generated
field operations use compiled offsets and exact slot types. They return detached
scalars or properly qualified handles; they never expose the private address,
a generic mutable byte slice or an unrestricted `&mut T::Slot` to application
code. Several fields in one logical head publication should share that admission
and one normal publication, rather than become independent setters.

The earlier [field-change diagnostic](../../../rrt/research/native-cell-field-edits-2026-10-19.md)
already identified this opportunity. In its small parallel graph, 48 of 84 Node
sets changed only four or five reference-free field bytes out of 1,632. The local
loop changed Data plus visit, 392 bytes; Reactor address/attempt edits were nested
inside a roughly 1-KiB optional Task. Those are model frequencies, not Fourcans
frequencies. NativeMap already has keys-only scans; this proposal concerns
actual fields within a live head. The diagnostic recommended trying Cell payload-cache bypass first;
that subsequent candidate saved instructions but worsened full drain rounds.
NativeMap now removes the per-head Cell and its payload-cache refresh, so a
projection experiment can target the remaining wide-slot publication directly.
It must reuse this evidence rather than repeat the rejected Cell bypass or the
underfilled wide-B-tree experiment in the
[head-slot report](../../../rrt/research/experiments/takt-head-slots/README.md).

The safety boundary is narrow:

- Every new operation still validates Store domain, owner, serial, liveness,
  typed representation and the current index. Address authority lasts only for
  the synchronous loan. Retained region bounds and initialized-slot rules stay.
- Reference-free edits may write only compiled valid field values. An owning
  replacement first lowers its new value outside the loan, then resolves the
  current entry again, computes exact old/new references and publishes additions
  before removals. Lowering may allocate or reenter trusted code; an earlier
  private address cannot survive it. Missing entries remain missing.
- Nested Option/variant projections require a live active-case proof. They cannot
  mutate a tag while another payload projection exists, read inactive bytes, or
  write Rust padding. Immutable submitted Data/Error values remain immutable;
  only the containing execution machinery changes as it does today.
- No view, pointer or access guard crosses await, Store growth, slot release or
  another mutation. Takt callbacks continue using execution/node/visit/version/
  attempt fences, never pool offsets. Each existing logical publication remains
  in its original workflow position and ownership scope.
- Preserve revision invalidation, control-cache coherence, per-scope disposal and
  automatic reclaim progress. A late trap restores fields, counters and caches
  together through IC rollback. This requires no undo journal or extra persisted
  epoch/token per head.

This can begin without changing persisted layout. Its most valuable screen is
whole-slot replacement versus a generated multi-field publication on the same
NativeMap representation, with all constructor/cleanup work included. Inspect
emitted Wasm and complete-entry instructions; do not infer savings from changed
byte counts. External large Data fallback, aliases, stale/reused slots, active
optional tasks, late callbacks, rollback and KEEP remain required qualifications.

### Why compact references should follow that boundary

A future context-aware native slot could persist `{slot:u64, serial:u64}` and
supply the admitted Store domain when lifting or visiting it. Full public handles
and encoded interchange boundaries would still carry the full image identity;
lowering would reject a handle from another Store before dropping the qualifier.
Independent Stores with matching slot/serial values must remain distinguishable.
The 64-bit serial must not be truncated or replaced by a reusable raw address.
A snapshot retains its existing logical image identity, not a newly minted one.

This needs a deliberate replacement of the context-free native-handle path,
including visitors and the blanket Native/Retained relationship. A detached local
slot must not be interpreted in whichever Store a caller happens to pass later.
The slot must stay private to its originating admitted container, or carry a
borrowed domain capability until full handles are restored. Cross-image copying
requires checked lowering/reconstruction; copying relative bytes is not import.
Owner, kind/schema, root/block incarnation and current-index checks remain.

The direct Takt size bound is modest: request/children/results supply three such
handles in Node, and nodes/history supply two in Execution. Removing 16 bytes
from each gives arithmetic savings of 48/1,632 and 32/968 bytes, before a real
layout calculation. ValueSlot's 384/64-byte head extents remain fixed. ByteSlot
keeps its 32-byte inline buffer; reducing that threshold would change allocation
behavior and is a separate policy experiment. No claim of a twofold head shrink
or proportional instruction saving is justified. A new native identity ABI must
change the checked contract/format as needed and reject abandoned prototype
images before interpretation, not add compatibility adapters. Future intentional
upgrades need explicit source/target layouts; retired resources must remain
reclaimable without interpreting them under the new native ABI.

## Second: publish counted ownership changes directly

[ReferenceChanges](../../crates/cdk-rsx-store/src/retained.rs) already sorts exact
identities, cancels opposing occurrences and obtains signed multiplicities. It
then expands each remaining delta back into repeated `retain` or `release` calls.
The [graph](../../crates/cdk-rsx-store/src/storage/graph.rs) already stores one leaf
per distinct source/target with a u64 count. Repeated aliases therefore incur
repeated graph lookup/admission/publication even though they share one edge.

Add a trusted counted publication path that changes that pair count and the
exact target inbound count once per net delta. For an existing pair, combine it
with fixed-field descriptor publication: only edge count, source revision,
target inbound count and target revision change. Current code writes a 64-byte
edge and two fully encoded 240-byte descriptors: 544 logical payload bytes per
increment. Those four fields occupy 32 bytes. This is a source operation/byte
comparison, not an instruction ratio; extra tiny calls could erase its benefit.
A specialized path can also help multiplicity one, without changing the format.

Preserve the source/target pair index. A single owner-wide total cannot prove
which resource owns an occurrence or release the right children when one source
retires. This proposal retains exact pair evidence and current ranked/unranked
cycle rules; it is not the earlier
[payload trace-program proposal](../../../rrt/research/native-payload-tracing-2026-10-18.md)
or a new graph allocator. The existing reclaimer already removes an entire
counted edge in bounded work; it should remain unchanged.

Required semantics are exact, including intermediate visibility:

- Counts become visible when that collection publication returns, not at a later
  root scope or end of IC execution. Keep all positive deltas before negatives,
  final-detach deferral, same-scope reattachment and current finalization timing.
- A decrement must prove the source's existing pair count covers it. Both full
  identities, target owner/liveness, rank constraints and arithmetic bounds still
  apply. Check cycles for newly created unrestricted edges using the existing
  graph proof. Ranked edges do not acquire a new reverse index.
- Retain the existing logical revision effect: a delta of magnitude `m` can use
  checked revision addition by `m`, while persisting once. Narrow writes must
  patch both caches and invalidate the same stale object admissions as full
  descriptor saves. They must not overwrite allocator/list fields from an old
  cached descriptor after edge allocation or coalescing.
- New-edge allocation, reverse-list updates and zero-edge removal still use their
  full structural paths. IC rollback covers partially applied multi-target work.
  No local journal, additional epoch, broader graph scan or new admission cap is
  needed. Cleanup retains its existing work-unit definition and progress budget.

Before nominating a heavy build, obtain the net-delta multiplicity distribution
from an existing matched diagnostic and separately count existing/new/last pair
updates. The current coarse retain/release counts do not establish that most
real deltas exceed one. Test the fixed-field path with multiplicity one as well
as repeated aliases, unrestricted cycles, both arenas, underflow/overflow,
retirement/reuse, late trap and KEEP. The broad SDK screen must include real
positive residuals; no subtraction or layout-padding search is appropriate.

## IC cost and selection boundary

At pinned replica `fc21803c`, Wasm64 scalar and vector loads/stores have static
cost two. Bulk copy/fill has a fixed cost plus a dynamic length charge. Fewer
bytes matter only through emitted instructions and accessed/dirty tracking
regions. Removing repeated full-head or metadata operations is the hypothesis,
not a conversion from bytes to instructions.
[Pinned instrumentation](https://raw.githubusercontent.com/dfinity/ic/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs).

The pinned tracker charges first access and first dirtying separately at
64-KiB region granularity, through sixteen 4-KiB OS pages. At 5,000 per OS page,
one region event contributes 80,000 instructions. Compact layouts can therefore
help or hurt through placement; a smaller live-byte statistic alone cannot prove
less metered work. Already-touched regions may supply no tracking saving at all.
[Tracker](https://raw.githubusercontent.com/dfinity/ic/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs),
[configured overhead](https://raw.githubusercontent.com/dfinity/ic/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs).

Select one mechanism at a time against current qualified source. Preserve exact
workload, budget, batching/admission limits, scheduling/recovery guarantees and
complete drain. Use the short screen first, then selected full ordinary and
whole-entry observer runs plus lifecycle and populated SDK gates. A lower
instruction total must be reported separately from rounds, endpoint placement,
latency and cycles. Neither proposal establishes the requested twofold Motoko
throughput; no new runtime candidate or expensive build is nominated here.
