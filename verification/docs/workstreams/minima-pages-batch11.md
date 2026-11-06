# Minima owning-page connections — batch 11

This lane starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK implementation changes.
Current source is a feasibility checkpoint until separately qualified.

The [runner](../../tools/minima_pages.py) keeps actual Authority, CollectionId,
Owner, Slot, Page, PageDirectory and Vec declarations/operations. Nyxus's allocator
parameter uses Global; allocation origin is supplied. Selected Block::into_page,
Block/Collection Drop, Collection::truncate_nodes and Root owner/validate/release/
retire statements receive an explicit exclusive Authority and proof-only
receiver/page arguments. Root identity becomes the address of that same supplied
Authority. Every exact source edit is reversible and staged bodies are rebuilt
canonically. Same-Root validation is an explicit fixture premise at the truncate
entry. This is a receiver/resource projection, not unchanged Block/Collection
representation or a semantic proof of mutating Rc/RefCell refinement. That bridge
remains open; source equality alone cannot close it.

One genuine initialized four-page mutable slice supplies the sole byte authority.
Safe split slices give disjoint header, first raw-page, second directory-page and
linear-page resources. Proof wrappers own these references and are consumed;
metadata alone manufactures no permission. The initial two-owner/three-live-page
ordinal embedding is supplied, with distinct owner generations5/17 and physical
generations7/13/19. The selected transfer disarms the raw Page before explicit
selected Drop-body dispatch; actual directory push/truncate and selected release
then retire the first collection. Reused owner6 and physical reservation8 remain
independent, with stale owner refusal and the same dirty, unpublished payload.
The second directory/linear metadata and physical-byte observations survive at
an arbitrary u16 position, covering every byte position of each64KiB page.
All page loans rejoin the original image. A second caller exercises nonempty Collection Drop directly, returning its real
page capability for reservation while framing the second owner/linear pages.
Clear and publication are not claimed
by this reservation component.

Native64/compiler/std/verifier semantics, initialization and lower physical
ownership are explicit trust boundaries. Formatting/startup, fresh growth,
Nyxus metadata origin, arbitrary histories, final Root/provider teardown,
Wasm/IC refinement and rollback are outside this component. No source assumption,
unchecked algorithm stub or runtime proof bookkeeping is introduced. Only the
satisfiable four-page input-resource shape is constrained; dirty covers are
mandatory. Normal safety, pointer and unwinding checks remain enabled, unwind5
and90s per harness. Generated evidence stays ignored.

## Feasibility boundaries

These superseded direct-Rc/RefCell callers remain in Git history, unqualified;
none completed a report or established a runtime defect. No cap was increased.

| Source | Attempt | Remaining VCs | Outcome |
| --- | --- | ---: | --- |
| `01b6d521` | Full owning fixture, final teardown | 8885 | 90s cap |
| `ed263303` | Retained addressable World, combined history | 16674 | 90s cap |
| `1aef0901` | Same combined history, checked unwind5 | 5544 | 90s cap |
| `c3c09231` | Transfer only | 1690 | 90s cap |
| `c8ecb6c8` | Transfer with entirely arbitrary image | 1679 | 90s cap |
| `c69144f3` | Actual owning read views | 1295 | 90s cap |

The current method exposes the receiver seam explicitly rather than repeating
whole-object SAT. A finite complete-SDK owning history is separate evidence and
cannot promote this conditional component to a whole-engine theorem. Confirmed
runtime fixes remain2; no new runtime finding has been made.

The first projected source `836002d9` stopped before verification at a missing
NODE_BYTES constant dependency in staging; the canonical geometry inventory now
includes it. This was a harness compile repair, not a runtime defect.

An independent actual read-only caller retains Root, Block and a genuine sole
byte owner. It runs unchanged Block::borrow, BlockRef geometry and
Root::validate_block for supplied live/retired owner states. It contains no
projected mutation and cannot close that refinement boundary. A custom native
complete-SDK history exercises two collections, raw Block retirement/reuse,
truncation, nonempty directory Drop and a simultaneously live Hylix image,
including stale refusal, zero-on-reuse, neighbor bytes and final provider lease
return. Its duplicate-view control is a finite runtime rejection, separate from
formal proof. Native build/dependencies/source relocation/commands/environment/
actual exit identities are sealed independently.
