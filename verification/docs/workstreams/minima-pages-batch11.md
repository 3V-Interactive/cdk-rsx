# Minima owning-page connections — batch 11

This lane starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK implementation changes.
The final qualified component and its original source identity are recorded below.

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
Reused-payload clearing and post-clear Block/linear publication are not claimed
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

## Qualified component

Qualification source is factory
`615dcb0655135fbe8e0b8b2a83490d16a24db221`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The integration owner independently
readmitted all nine original artifacts; a separate read-only source/runner/
provenance review found no blocker within this conditional scope. Later notes
or merge commits do not relabel that original source.

The three positive harnesses establish **20 authored assertions and four reached
covers**: two source-projected owning histories and one unchanged actual
read-only Block/Root caller. All normal checks, unwind5 and90-second caps remain.
The actual positive verifier exits are0; the four semantic controls exit1 only
at their exact designated source assertions. Native metadata/build/owning-history
exits are0, and the duplicate-view control exits101 at its expected assertion.
Canonical body admission rejects omitted raw disarm before any verifier runs.

The formal directory histories have **len0/1 and stay inline**. Spill storage,
multi-page release and arbitrary histories are not established. Each fixed
caller supplies the exact one Authority whose address occurs in its resource
wrappers. The helper signatures do not generally enforce that relationship;
these private proof adapters are **not a generic checked resource API**.
Mutable Rc/RefCell dispatch, automatic owning-wrapper Drop refinement and physical
startup/metadata origin remain open. The actual borrow result and finite full-SDK
native history do not close those gaps. The reservation component retains dirty
bytes and exports no reused-payload zeroing/publication theorem; no historical
B10 result is silently imported.

The original cohort-map log SHA256 is
`4f4e1cd547dcd64c5adb7fb10c8101cd3e19cc670fe430d3e58de5b2663e7b72`.
Output identities below are the suffixes after `minima-pages-` in the original
ignored output directories; seals bind the original source, stages, tools,
commands, fixed environment, inventories, actual exits and reports.

| Artifact | Original output identity | Original seal SHA256 |
| --- | --- | --- |
| native | `20261106T231807Z-native-ed3b6b1c` | `0749211913111f31ec61cbf075f4c88e21dd48c6ce2f50bab9c05033e4ee84e1` |
| body-control | `20261106T231851Z-body-control-28724a24` | `accfa53fdb7c5515179d4d29bf650c6fbbf3bbfb1ca9cd343bf7d53d80c03e5e` |
| history | `20261106T231854Z-history-afb47c88` | `c00aee285e92c5856ac97d34e0d36f490e95450021753515387565cff6a923bc` |
| drop | `20261106T231912Z-drop-b966ab2c` | `f019123f6dbbb8afce5a79f6e58c169a051fe4c6119af935d26a7d208a98909f` |
| borrow | `20261106T231926Z-borrow-cfe55840` | `6f71668b89d0df9d73bd1e1a9aa5ca1170b6ebacf40c1f653567fc20b4e665e1` |
| transfer-negative | `20261106T231937Z-transfer-negative-82175475` | `01a47bdf3d922fc065693c822b59cf9bb3c0509ac03c070f4719bfa069f7cea6` |
| owner-negative | `20261106T231947Z-owner-negative-69186327` | `af41849ae32c97377c849a59e41074f9e7506c9a1eb31aa4fdad2e0eba0f8160` |
| generation-negative | `20261106T231958Z-generation-negative-6aac8320` | `ff404a98442350cfc082662674e584d56f03bc31733bec0b72812bf8a4e07c02` |
| neighbor-negative | `20261106T232011Z-neighbor-negative-c7044b8b` | `2eed31b1946ac824841a664d08e17b8fdd55ce081549b1eff39f89defdf95db5` |

Reproduce fresh evidence with `python3 -B verification/tools/minima_pages.py all`;
the runner's `audit --output ... --seal-sha256 ...` reconsumes an original artifact
at its frozen source. Historical absolute paths are not fresh-build receipts.
All18 focused/admission and stable-authority tests passed, along with complete
documentation links, research-index and diff checks. No SDK/runtime source changed
and no new runtime defect was found; the confirmed-fix counter remains2.
