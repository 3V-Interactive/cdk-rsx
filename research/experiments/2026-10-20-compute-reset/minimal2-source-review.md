# Initial source review of the selected native-root upgrade design

This is a source/design review of the minimal-upgrades proposal on `9082d60a`.
It is not implementation, safety or performance qualification. The frozen
`f627e1f5` Heavy16 result remains the control; its exact-artifact-only guard has
not been relaxed by this review. [Source receipt](minimal2-source-review.json)
pins the inspected proposal, local Rust sources and read-only IC source.

The proposed default-transient allocator, allocator-typed retained containers,
opaque module owners, nonowning service identities, explicit predecessor/root
conversion and old-code teardown address the measured prototype's main gaps.
Application conversions must preserve frozen V1 readers until all V1 bytes and
typed retirement work have gone. The bootstrap must validate the accepted source
raw format and a fresh clean-handoff marker before allocator recovery or reset;
the full physical contract must validate before retained pointer interpretation.
A marker must be consumed/rotated
on startup; skipping pre_upgrade must not reuse a previous upgrade's marker.

IC source establishes useful failure behavior. `InstallCodeHelper::new` clones
the clean canister at `install_code.rs:128`. Failed post_upgrade returns through
`finish_err(clean_canister)` at `upgrade.rs:546`; `install_code.rs:959` preserves
the old canister except logs/cycle accounting. A rejected target therefore must
restore old-code teardown mutations too. The actual rejection test should invoke
the old services afterward and verify exact data and allocator/accounting state,
not merely observe an error. No Store-local undo journal is needed.

Two ownership details were raised, then resolved in the proposed API boundary;
their implementation still needs verification:

* A move-only owner can still leave a plain `&mut State` through `mem::replace`,
  `Option::take` or `Vec::remove`; forgetting that result bypasses Drop. The frame
  must learn about every ownership detachment through private attachment slots,
  projections or another mechanically constrained API. A branded explicit
  detach method alone does not cover those alternate moves.
* Every nested typed view must share the same live frame. Retirement, slot reuse
  and conversion cannot occur while a view remains borrowed. Deferring physical
  retirement until finalization is sufficient only when reentrant scopes cannot
  bypass that boundary. Scalar weak/generational identities must validate before
  forming a typed pointer; service/TLS references cannot root detached modules.

The revised cell separates `Data: RetainedData` from a closed `ModuleChildren`
record. Only Data receives direct mutable access. Attachment slots/maps do not
implement RetainedData and expose only immutable projections with accounted
ownership methods; each binds its parent ID at creation. Those methods must
require a write-frame capability. Frame-owned orphan tickets cover forgetting,
and scope-branded guards share a frame with zero-loan checks before conversion.
This addresses both design concerns without per-value ownership graphs.

The ABI lane found actual private-field reflection in the pinned compiler.
`core::mem::type_info` exposes TypeId size, kind, field types/offsets, generics and
pointees in constant evaluation. This can measure private Vec/RawVec/RcInner/
BTree node structure, rather than infer it from an outer record. Raw TypeIds,
vtable addresses and process-dependent identities must never enter the persisted
certificate; use a stable structural graph with local cycle deduplication.

Reflection still lacks a direct TypeId alignment query and general niche/tag
encoding. A possible alignment route is `TypeId::trait_info_of::<dyn Marker>()`
in `core/src/any.rs:772`, then `TraitImpl::get_vtable()` and the emitted
`DynMetadata::align_of()` in `core/src/ptr/metadata.rs:199`. A blanket marker could
materialize private concrete-type metadata without constructing a fake value or
reference. Those size/alignment getters are not const in this pin; a cold emitted
probe complements the constant graph. The reviewer inspected and replayed the
peer-built native probe: a reflected private `RawVec<u64>` reports size 16,
alignment 8 and its inner field at offset zero. The diagnostic uses a raw-pointer
receiver that never dereferences the pointer, avoiding a fabricated reference.
The receipt pins source/binary/output. This establishes native feasibility only;
no vtable may persist and actual target Wasm proof remains required.

The revised initialization order is concrete: raw fixed-format bootstrap and
fresh prepared marker first; replay new transient statics; compute an allocation-
free target-layout digest from the new metadata; validate the accepted source
contract; only then open retained Heap/root. New vtable offsets must not be read
while those locations still contain old static bytes. Failed validation after
static replay is covered by IC install_code rollback. The exact-artifact guard
remains unchanged until this target path has been implemented and qualified.

A restricted frozen `Option<Root>` recipe can be defensible if mechanically
checked: Root contains one NonNull node pointer, an unrestricted integer height
and admitted ZST markers; the pointer null is its sole compiler validity niche;
Option has only None/Some, equal size and measured Some payload offsets. Source
variant indices are not discriminants. Inactive None fields and BTree backing
tails contain uninitialized bytes and must never be inspected as live values.
Public Option<NonNull> has a separate
[documented representation rule](https://doc.rust-lang.org/std/option/index.html#representation).
The Root recipe above is an inference about the restricted measured shape, not
a public guarantee for arbitrary structs. The
[Rust layout reference](https://doc.rust-lang.org/reference/type-layout.html)
requires size, alignment, field offsets and enum tag interpretation as separate
facts. General
enums, unsized data and HashMap remain unsupported unless their complete layout
and allocator/semantic recipes are established. LeafNode is repr(Rust), while
InternalNode is repr(C); guessed private-node alignment is insufficient.

Finally, zero transient allocation count is not an Rc proof: cloning a retained
Rc allocates no block. Explicit old-code teardown must drop each supported owning
TLS/static reference and break scheduler/controller/cleanup cycles. Weak scalar
service identities avoid retaining a module in the first place. Ordinary
Cell/RefCell fields exposed through `&Data` would permit interior writes. The
revised initial boundary excludes user Cell/RefCell/UnsafeCell; private module
and attachment infrastructure may use them behind real frame capabilities.
Current RRT interior-mutable aliases must be ported rather than blanket-admitted.
A later failed
upgrade must restore these old references through IC rollback. The initial
full-drain restriction still rejects live physical callbacks and async work; a
logical timeout cannot release those obligations. None of these source findings
claims collection-layout, changed-Wasm or arbitrary cyclic-data qualification.
