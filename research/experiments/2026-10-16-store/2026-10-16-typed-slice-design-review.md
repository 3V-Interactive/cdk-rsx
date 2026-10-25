# Typed Store slice: design review

16 October 2026. Independent review of the implementation direction. This file
records recommendations and review obligations; it does not assert that the
interfaces below already exist. The measured prototypes are documented in
[the experiment plan](2026-10-16-next-store-experiments.md) and its linked evidence.

The delivery should preserve the existing application model while replacing the
physical access path: a marked actor root, opaque module memories, startup service
composition, scoped service methods, and composed typed upgrades. Current format
6 metadata and allocation geometry are not product requirements.

## Boundary that already works

`binding::Memory<R>` contains a module identity. A service view contains that
identity and a small `Access` or `MutAccess` capability. Each individual method
borrows the shared frame through `Access::read` or `MutAccess::write`. Merely
constructing a facade does not borrow the Store. This supports sequential calls
between independent services, including aliases of one service, and rejects
incompatible reentry while a detached edit snapshot is live.

Retain this boundary. Do not replace it with an admitted facade holding
`&mut Store`, a persistent byte slice, a raw mutable reference, or an allocation
cursor across application calls. The controlled synchronous method is the
admission lifetime; no view crosses allocation growth, `await`, or an upgrade.
Direct retained access must use explicit stored byte layouts, not Rust struct
layout, Rust pointers, vtables, allocator addresses or enum discriminants.

## Recommended shared substrate

Introduce a checked exported-object admission and private allocation domains.
A public resource identity is checked against live authoritative metadata,
expected kind, exact schema/layout, owner and store. Its object body is then
accessed by a bounded callback, yielding an owned result. The retained backend
lends the bytes; the stable backend fetches the needed bounded bytes into reusable
workspace. The shared interface should express layout size/alignment and byte
windows, not the current 96-byte allocation header or buddy rounding.

Existing graph descriptors can remain the lifecycle authority during this slice.
Their retaining-edge accounting, pending detachment semantics and bounded resource
retirement do not need to be redesigned to prove that direct scalar/private
chunk access works. This is not a reason to retain descriptor and allocator
validation on every private node read. The important structural change is that
private traversal no longer re-enters the general exported-block protocol.

A private allocation domain owns reusable pools, keyed by exact compiled layout.
The global allocator obtains slabs infrequently; slots inside a slab use a bump
frontier and reusable free list. The collection owns private slot links. Ordinary
reads do not examine buddy topology or each slot's global allocation header. Slab
allocations remain attached to the resource's bounded reclamation chain.

The implementation must make the trusted collection boundary explicit. Private
links cannot be forged by safe application APIs. A collection must unlink every
reference before freeing/reusing a slot; an operation-local cursor cannot be
used after that transition. Exported NodeStore identifiers still need generation
checks. A private link is not an exported durable identity merely because both
can be represented by an integer.

A variable-sized object may relocate its body while retaining its exported
identity. Such a replacement invalidates any admitted body location before a
later operation. Resource retirement/reuse must likewise invalidate caches.
Mutable access is short and exclusive; root reachability alone does not prove
that a cached body address is still valid.

## Generated record layout

The selected first delivery uses `Codec::OBJECT_SIZE`, `OBJECT_ALIGN`,
`OBJECT_CONTRACT` and explicit object encoding/decoding hooks. Records whose
fields all have fixed object layouts get compiled offsets; small bounded strings
can have an inline fixed-capacity object layout. Truly variable codecs keep their
existing bounded encoding as active functionality. This differs deliberately
from the broader prefix-and-tail option below. The latter is a follow-up design
option, not a completion requirement for this fixed-object slice.

A practical future compiled record representation is a fixed prefix plus packed tails.
For fields in deterministic contract order:

- An exact-width `Codec::FIXED_SIZE` field occupies that many bytes in the prefix.
- A variable field occupies an eight-byte `(u32 offset, u32 length)` descriptor;
  its canonical encoded bytes live in the tail.
- Each field's prefix offset is a const expression generated during compilation.
  The prefix width is independent of current variable-field lengths.

This permits a generated field accessor to read one known scalar/handle window,
or one descriptor and the selected variable tail. It avoids scanning the whole
record's TLV tags and avoids reserving every variable field's `MAX_SIZE`.
`BoundedString<64>` may still use an explicitly chosen inline capacity strategy,
but that is a layout choice rather than a requirement to inline megabyte bounds.

Whole-record decoding checks canonical tail ordering, exact framing and all
bounds. A projection from a checked stored record validates its selected dynamic
range; it need not decode unrelated fields. Stable field access should evaluate
whether fetching a small bounded record once is cheaper than separate descriptor
and payload reads. The IC probe specifically shows that source read order can
change mapping cost, so source-level byte counts are not enough.

The persistent ABI must include this layout algorithm and the child field
contracts. Include ABI versions in schema/contract hashes, bump the unreleased
Store format, and reject incompatible bytes. Do not retain an old format reader.
Forward exact-width capabilities through transparent wrappers, resource handles
and the module `Versioned<R>` wrapper; otherwise generated layouts fall back to
variable framing for values that are inherently fixed.

The existing codec ecosystem can carry this representation, or it can expose a
separate storage-layout trait. The latter is useful only if it cleanly separates
object storage from encoded collection values without forcing duplicate contracts
and blanket-implementation conflicts. A new trait name by itself does not remove
serialization. Require the implementation to demonstrate direct field ranges and
no full-record scan in generated accessors.

Generated field writes should be narrow when a fixed-width field changes. A
reference-bearing field update must retain new occurrences before publication
and release removed occurrences afterward; multiplicities matter. Whole-record
`get`/`edit` remains useful when application logic genuinely needs a snapshot.
Generated setter names must not silently collide with declared fields or support
methods.

## Cell and sequence gate

A Cell is an exported typed object, not merely a cached `BlockId`. It must keep
schema/kind/liveness checks, variable-size replacement, reference visitors,
retirement and alias semantics. Fixed-size scalar operations should no longer
encode through heap `Vec`s or read allocation topology. Variable codecs are
active functionality, not a compatibility path to remove.

Sequences should use the same private pool substrate. Keep front/back operations,
indexed reads through the radix directory, bounded scans, variable-sized values,
reference-bearing entries and reusable storage. The experimental endpoint-only
linked sequence is evidence about a cost floor; replacing the current Deque with
that lower-functionality structure would not satisfy this delivery.

Retained and stable placements share identities, graph barriers and application
APIs. They may have different byte-fetch policies. A child module's selected
placement must survive reopen and upgrade, and constructors invoked through it
must inherit that placement. Cross-backend attachments still use checked exported
handles.

## Review and qualification obligations

The review should establish these properties from code and targeted tests:

1. Physical bytes and saved contracts match the compiled source, including
   collection representation versions, and there is no hidden old-format branch.
2. Two independent services, including two aliases of one child, work sequentially
   in one root scope. Nested incompatible mutation during edit is rejected.
3. Parent modules cannot obtain child mutable records through ordinary generated
   bindings; field visibility remains owner-local.
4. Newly created detached children work before publication, move/reattach within
   the scope preserves identity, final detachment retires, and physical storage
   is eventually reused. A transient service does not pin discarded memory.
5. Pool reuse never exposes prior payload and private pointers cannot outlive
   relocation/free. Exported stale handles reject after resource-slot reuse.
6. Variable fields grow beyond their previous size without changing unrelated
   fields; fixed-field mutation preserves variable-tail contents.
7. Stable and retained operations have correct cache coherence after write,
   replacement, disposal, alias access and scope end.
8. Reference-bearing cells and sequences preserve duplicate-edge multiplicities,
   subtree disposal and graph cycle rules.
9. Actual newly built Wasm64 artifacts pass root V1-to-V2 conversion, mixed
   placements, wrong schema rejection, late traps and IC rollback. Native panic
   tests alone do not establish IC behavior.
10. IC measurements separate cold first operations from repeated operations and
    report any remaining general allocator/header work. Match algorithms and
    counter boundaries; do not compare the finished sequence to an endpoint-only
    lower bound as though they had the same functionality.

## Implementation review status

Initial source inspection completed. No production files were changed by this
review. The implementation teams selected fixed objects first, existing graph
lifecycle and allocator reuse, unsafe collection-private byte primitives, and
full sequence functionality. New per-resource private pools remain a follow-up
if they do not land in this delivery; do not describe existing buddy reuse as a
new slab allocator. Implementation-specific findings will be added as the shared
substrate, generated layouts and collections become available.

### Live source review

The fixed-object implementation now has the important shape of the proposed
slice: `ObjectType` describes an expected kind/schema/size; scopes cache admitted
root locations rather than payload bytes. Admission checks the resource identity,
liveness, owner and actual root allocation before direct bounded access.
Generated `project_layout` methods reach selected byte windows instead of
fetching the whole record. Generated fixed leaf setters write one slot;
reference-bearing setters deliberately use complete record accounting.

The record object ABI is separate from the bounded codec. Its contract includes
its layout version, alignment, size, deterministic field order/offsets, child
object contracts and explicit variant ordinals. Padding is initialized but is
not application state. Root catalogs and source/target conversion contracts have
been changed to compare the object contract. This avoids accepting a changed
physical representation merely because the wire codec remained unchanged.

Two review findings were sent to the implementation teams:

- Sequences now use private address-only links with no public incarnation. A
  default private method forwarding those links into checked public `read_block`
  is not semantically valid. The shared primitive must require adapter forwarding
  or provide a correct private implementation, rather than quietly failing for
  wrappers that otherwise implement Store access.
- Sequence mutation briefly retains obsolete persisted links after freeing a
  node and before final publication. The valid proof is that no further
  dereference, allocation/reuse or application reentry occurs through those
  obsolete links, and all links are corrected before publication/return. The
  former comment claiming every link was already removed before `free` was too
  strong. Ring pop/push may allocate afterward, but uses its updated local header
  rather than re-reading the obsolete persisted header.

These are source review observations, not a substitute for the in-progress
native and IC qualification.

### Source review sign-off

The implemented fixed-object and sequence slice passes this independent source
review. No unresolved code-review blocker remains. This is source sign-off;
actual IC qualification and measured performance are separately recorded by the
coordinating validation run.

The review covered `codec/object.rs`, derive object layouts and field accessors,
Store object admission/invalidation, Cell representation selection, module and
root contract propagation, binding borrow lifetimes, and the complete Deque,
HistoryRing and AppendLog private-link paths. Public handle reconstruction still
resolves a real descriptor with current generation, owner, kind and schema; it
does not admit an arbitrary address into allocator controls. Private reads are
unsafe collection infrastructure and are not exposed through ordinary application
capabilities. Global backing bounds and storage-tag overflow remain checked.

Resolved findings:

- Private reads/writes/frees now require correct adapter implementations; the
  default private lending operation delegates to the private read primitive.
- The free/publication safety contract now matches the actual exclusive mutation
  ordering, and sequence cursors check current revision and liveness before
  following cached links.
- Exact object layout validation now propagates through Cell and sequence/log
  handle contracts. Versioned modules validate their referenced record layouts.
  Fixed Cell objects exceeding the allocator's supported extent fail const
  validation rather than only failing during allocation.
- Root catalogs and both atomic and resumable conversion contracts include the
  recursive object contract. Cell and sequence contracts incorporate the object
  representations they actually store; Map payload contracts continue to describe
  their active wire representation.
- Admission caches invalidate at root/length changes, descriptor lifecycle saves,
  free/reuse and allocation-control promotion. They cache neither payload bytes
  nor Rust pointers. Repeated fixed leaf writes advance revisions and are visible
  to aliases without refetching or decoding unrelated fields.

The implementation intentionally retains the existing buddy allocator and graph
ledger. It does not implement new slab pools or the optional fixed-prefix plus
variable-tail representation. Whole records with a truly variable member use
bounded codec access; fixed reference-bearing field replacements use full-record
edge accounting. Fixed-array decoding still uses owned temporary vector storage.
These are explicit performance follow-ups, not compatibility paths or omitted
memory-safety checks.
