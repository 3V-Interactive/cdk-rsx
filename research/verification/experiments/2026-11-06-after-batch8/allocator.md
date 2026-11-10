# Allocator ownership research after batch 8

Source assessment: 6 November 2026, factory
`36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is a source-only audit of the
actual algorithms, checked shadows and qualification notes. No compiler,
verifier, test suite or generated result was run or newly qualified. SDK source
is unchanged; the confirmed runtime-fix counter remains **2**.

The largest missing connection is ownership between components, rather than
another arithmetic model. [Batch 8](../../qualifications/batch8.md) has strong
local actual-source results and final admission/reuse checks. It does not yet
provide a complete allocator contract for a production owning container.

## Current status and exact boundaries

| Component | Available result | Missing consumer obligation |
| --- | --- | --- |
| Buddy metadata | Actual split/coalesce fragments conserve all 256 cells of the same transition; actual count prefix and local bin helpers have checked effects. The separate global-bin representation preserves sequences under those effects. | Bind the live/free partition to physical spans and actual global header ownership; connect complete acquire/release and PageSource return. Counts alone are not ownership. |
| Buddy byte owner | At qualified `aeb3338a`, 15 reports/97 goals/248 leaves establish the ordinary existing-bin order-six/seven seed, with a real same-page MaybeUninit span and framed complement. | Fresh provisioning, other orders, populated page lists, HintedHeap and issued capabilities across independent calls are excluded. The client consumes its span locally. |
| Slab byte embedding | At `4663f3fc`, eight reports/102 goals/102 leaves retain the class-0/15 supplied-span proof, two pops, free-empty nonfinal release/reuse and populated local list frames. Exact per-case controls are qualified separately. | Free-cell ownership is retained by the caller; `LiveTicket` only borrows its permission. Nonempty-chain prepend, bump allocation, capability issuance/return and final span return remain open. |
| Resize | At `90725afb`, 12 reports/96 goals/96 leaves plus owning-caller controls establish selected direct arms/suffix for ordinary and hinted receivers, fixed 37→65537-byte layouts at 64-KiB alignment. | Complete entry correspondence, general layouts, slab origin/priority dispatch, real Nyxus backend and zeroed-tail composition remain open. |
| Owning collections | Retained-region bounds/projections have scoped actual-source proofs and native lifetime controls. SharedSlice has product tests and an audited physical/interpretation recipe. | No formal SharedSlice initialization/refcount/final-release contract or complete allocation-backed container ownership theorem is recorded. |

The counts above are overlapping, separately qualified populations, not a sum
or percentage. The final `1b9d5607` comparison reconsumes these results under
complete source/stage/theory/evidence checks; it is not another SMT run.
Historical metadata/model producers retain the source and target identities in
their notes, including earlier SDK409 results. A new consumer must refresh or
explicitly authenticate its actual imported closure.

Source anchors:

- [Production allocation/release/resize, span acquisition and return, list helpers and geometry](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/transient.rs).
- [Buddy byte shadow](../../../../verification/proofs/allocator/creusot/buddy_owner.rs),
  [same-object backing](../../../../verification/proofs/allocator/shared/buddy_owner_source.rs),
  [qualification](../../../../verification/docs/workstreams/buddy-owner-batch8.md) and
  [projection repair](../../../../verification/docs/workstreams/physical-review-batch8.md).
- [Universal release ingredients](../../../../verification/docs/workstreams/buddy-release-batch6.md),
  [global-bin correspondence](../../../../verification/docs/workstreams/global-bins.md) and
  [separate partition model](../../../../verification/proofs/allocator/verus/buddy_partition.rs).
- [Slab shadow](../../../../verification/proofs/allocator/creusot/slab_embedding.rs),
  [backing](../../../../verification/proofs/allocator/shared/slab_embedding_source.rs),
  [scope](../../../../verification/docs/workstreams/slab-embedding-batch8.md),
  [case controls](../../../../verification/docs/workstreams/case-controls-batch8.md) and
  [earlier conditional chain invariant](../../../../verification/docs/workstreams/slab-chain-batch7.md).
- [Resize shadow](../../../../verification/proofs/allocator/creusot/resize_entry.rs),
  [entry boundary](../../../../verification/docs/workstreams/resize-entry-batch8.md) and
  [owning controls](../../../../verification/docs/workstreams/resize-owning-review-batch8.md).
- [Nyxus allocator/backend](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-nyxus/src/allocator.rs),
  [SharedSlice implementation](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/src/nyxus/shared.rs)
  and its [runtime tests](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/tests/shared.rs).

## Four next contracts

### A1 — One buddy span becomes the actual slab backing

**Priority: high; first establish the small ownership/type-projection bridge.**
The current byte-owner buddy proof returns 16/32 KiB at offset 32768, whereas
the current slab caller owns a separate 512-byte `SlabImage`, with class-0
extent256 or class-15 extent512. The existing results therefore cannot be
connected directly. Even matching pointers would not permit constructing a
second owned image or interpreting arbitrary uninitialized bytes as `Slab`.

Keep the same admitted PageImage and existing-bin seed. Its physical owner is
still supplied; this lane does not construct a production PageSource or replace
the provider/callback workstream. Extend the checked
selection/split result to one requested order0/1, returning exactly 256/512
owned bytes at the real selected pointer. This needs new multi-split loop,
intermediate bitmap-state and final rebin support: the existing order6/7
physical proof handles at most one split and its order6 rebin. It does not
already establish the smaller orders. Preserve old spans and the entire free
complement.

Class0 owns exactly 256 bytes: header32 plus payload224, at the real 256-byte
alignment. Its old `SlabImage`/`slab_add` projection assumes 512 bytes and
payload480, so it cannot be reused as authority for the smaller object. Bytes
`[base+256,base+512)` remain in the buddy complement. Class15 owns 512 bytes:
header32, three stride128 cells and trailing96 bytes. These exact partitions
must be carried through the new interface; the old stronger class0 alignment
and extra frame remain historical fixture premises.

Then check the actual slab-header write before constructing any initialized
typed `Slab` reference. Split/move the exact same span byte authority into its
initialized header and residual cell/tail permissions without duplicating it
or reborrowing the parent PageImage while its subloans remain live. A new
borrowed-span projection must retain that origin. Do not copy/repackage the
bytes into a new fixture.

Proposed export: `owned span → initialized Slab header + disjoint uninitialized
cell/tail bytes`, with exact class geometry, initial `free=NO_SLOT`,
`bump=live=0`, and untouched page/header/old-payload frames. The valid client
must allocate then initialize the selected header on that same PageImage.
Controls should retain the true claims and valid references while adding a
false selected-offset/origin or complement claim; never construct an invalid
typed reference merely to exercise a negative. A header-write/body mutation
must fail strict erasure. Each admitted order needs its own reachable control.

Use the existing Creusot permission discipline and numeric/bitmap producers.
The typed-write/byte-permission conversion is a new physical leaf requiring
separate source/native correspondence, not an axiom of successful allocation.
Actual `[0; SLAB_RESERVED]` initialization also reaches the documented `Repeat`
frontend boundary. If either bridge cannot be qualified, stop at the named
small-order owning-span result; do not label a supplied-slab proof a completed
buddy handoff. Fresh PageSource acquisition remains an explicit later producer.

### A2 — The slab, rather than its caller, owns the free cells

**Priority: high; can begin independently under the existing supplied span.**
Start with one class0 span and a small fixed collection of actual cell
permissions. Represent the nonmonotone free chain and live slots in a
proof-only move-only owner; free cells belong to that owner, and allocation
moves one whole-stride permission into a live ticket. Release consumes the
ticket after requested/padding loans end and returns that permission to the
free owner. Begin with a fixed representation, avoiding a generic capability
map framework before the ownership move itself is qualified.

The first new actual transition should prepend onto an already nonempty chain:
the SDK writes the *old* head into bytes0/1 of the returned cell and installs
its index as the new head. Preserve every other cell's bytes and the remaining
tail, even while an unrelated requested-byte loan stays live. A second small
contract can take the actual bump arm from an unissued cell, keeping bump/live
counts and partial-list membership coherent. Neither requires a fabricated
allocation history.

A valid client should start with at least three free cells plus a live
neighbor, pop two cells, release one while another free node remains,
reallocate the returned head, then rejoin its owner. A concrete class0 seed is
`bump=4`, free chain `2 -> 0 -> 3 -> NO_SLOT`, and live cell1. The existing
two-free-cell fixture cannot witness a nonempty prepend after two pops.
The enlarged chain and its link-word/cell-ownership support need their own
qualification. Separate controls must retain valid references and add false
claims about the old chain tail, returned cell, consumed ticket or live
neighbor; an edited link-word or bump body must fail erasure. Retain
request1/stride8 distinction: a two-byte free word may overwrite padding after
the user loan ends.

Use Creusot for actual source and ownership; the existing Verus partition is
a design/reference theorem until correspondence is proved in this execution.
The full allocation block's uninitialized lexical `let index;` is an existing
erasure obstacle. A selected prepend or bump fragment is a legitimate fallback
only with its excluded guards and dispatch stated. If moving permissions into
the fixed owner is unsupported, a returned-cell source transition remains
useful but must not be called arbitrary capability-history coverage.
Final release is deferred until all cells/header/tail can be reassembled into
A1's exact buddy span; buddy release must subsequently discharge the page
owner/count/global-list and provider-return obligations.

### A3 — Complete fixed direct entry before Nyxus grow_zeroed

**Priority: reserve, behind a separate frontend feasibility gate.**
The selected suffix currently proves copy-before-retirement, initialization
state and refusal frames, but the production `resize_layout` still dispatches
through full `allocate`/`release`. Its unreachable slab initializer and generic
PageSource/closure correspondence prevented the existing strict full-entry
attempt. Do not assume full entry merely because the fixed direct guards close.

First qualify narrow frontend support/correspondence with independent positive
and changed-body controls, without changing runtime code. Then strictly erase
the complete fixed direct `resize_layout` for both receiver policies, with the
same owned image callback resources and matching actual aliases. Add a valid
caller for move and refusal; retain all old/new initialization-state and
ultimate-owner frames. Wrong pointer, short prefix, early retirement and
post-rejoin owner controls should each leave exactly their named obligation
open, with the complete inventory otherwise closed.

Only after that producer is available should the actual Nyxus `resize` wrapper
consume its backend contract and prove the nonzero-old grow_zeroed case:
`[0,old_size)` is preserved, `[old_size,new_size)` becomes initialized zero,
and allocation capacity outside the logical new extent is framed. In-place
same-class growth and moved direct growth are different cases; refusal must
perform no zero-tail write. Old-size-zero `allocate_zeroed`, new-size-zero
retirement, full native/Wasm backend admission and arbitrary layouts remain
separate obligations. A checked tail-zero fragment under an explicitly supplied
live result is a named fallback, not verification of production grow_zeroed.

### A4 — First SharedSlice<u8> normal-return client

**Priority: ready reserve; useful conditional progress alongside A1–A3.**
The actual `Building` owns header plus checked tail layout, tracks initialized
prefix, and publishes only when `initialized == len`. `clone` increments the
actual strong counter; final `Drop` destroys the tail before exact-layout
deallocation. For u8, generic destructor/panic behavior can be excluded from
the first contract, but allocation and dynamic tail origin cannot.

Start with a small fixed byte length and an explicitly supplied owned allocation
meeting the real header/tail layout. Check actual layout/header initialization,
`copy_from_slice` or a selected building path, immutable `as_slice`, one clone,
first drop retaining storage, and final drop releasing once. The two live owners
must share one resource/counter invariant; two independent header permissions
would be invalid. A valid client should hold an immutable byte loan from the
surviving owner while dropping its separate clone, then end it before final
retirement.

Controls: wrong initialized prefix, byte corruption, premature deallocation,
missing/double final release and changed count body. Select one construction
path first; `from_reader` additionally needs exact destination origin/length
and partial-write/panic behavior, so do not inherit it from a copying result.
Use existing qualified Creusot/Kani patterns only after a small actual-source
translation check. No experimental Kani contract-stubbing path is qualified.
The supplied allocation establishes a conditional container theorem; substituting
a high-level successful Nyxus stub would not verify the production constructor.
Overflow traps, arbitrary lengths, generic/ZST/overaligned elements, panicking
destructors, private append spans and compiled Wasm remain later work.

## Ordering and acceptance

A1 and A2 can proceed separately, with their span contract agreed before merge;
A2 starts conditionally from its real supplied span. A3's frontend work is
independent but should be owned by the common toolchain lane. A4 is a reserve
until its aliasing/resource representation is demonstrated on actual source.
General buddy acquire/release histories and final page return follow the
single-span and owned-ticket handoffs; repeating broad whole-page Kani unrolls
at larger caps is not the proposed next step.

Each resulting lane needs a clean source freeze, complete independently printed
obligation inventory, exact source erasure, constructed callers, separate
per-case false/body controls and authenticated native imports. Reuse must retain
its original producer identity and verify every changed source/contract input.
All provenance/layout/primitive leaves remain explicit. Add no runtime owner
registry, extra scans, rollback journal or changed allocator representation for
proof convenience. Real runtime fixes require their normal SDK/native/IC and
matched performance qualification; this research found no confirmed runtime
defect. One synchronous upgrade with DTS and owner-private memory remain policy.
