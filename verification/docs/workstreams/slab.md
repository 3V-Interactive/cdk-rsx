# Slab slot and partial-list verification

Factory baseline: `9386ed0117ed78188d05cfd4ce760c320bbe66d9`.
SDK source: `409a7176096c06c2dd9b7e491e8dc630951e83b4`.
The checked product is `cdk-rsx-platform/src/transient.rs`; production source,
layout and runtime behavior are unchanged. This work follows the
[engine primitive checkpoint](engine.md), with the
[page authority boundary](../page-authority.md) kept explicit.

## Local list producer contract

The [slab list harnesses](../../proofs/allocator/kani/slab_links.rs) call the
actual `link_slab` and `unlink_slab` bodies. They cover both supported policies:
`Heap = AllocatorHeap<2, 1>` and `HintedHeap = AllocatorHeap<3, 2>`. Every domain
and all 77 class coordinates are symbolic, including the final coordinates.

The caller supplies distinct, initialized node and neighbor objects; valid
domain/class bounds; and local list adjacency. Link requires the inserted node
to be absent from the selected list and the old head to have no predecessor.
Unlink requires the node's predecessor/successor links to identify its actual
current membership, with the selected head equal to the node when there is no
predecessor. The full absence and global-membership facts remain caller
obligations: these harnesses check the source operation's local footprint,
not arbitrary list histories.
An allocator membership invariant additionally needs correct domain/class,
nonfull slot state, and absence of duplicate or self membership. The list
operations do not validate or construct those global facts.

The checked postconditions give exact selected-head and predecessor/successor
updates; preservation of the other named link fields; unchanged free-head,
bump, live count, domain and reserved bytes; and an unchanged arbitrary other
partial or page-bin coordinate. Other bins and inactive links may contain
arbitrary raw values. These values are never dereferenced: their preservation
is a frame claim, not a claim that they describe a globally valid allocator.
The symbolic query coordinates are independent of the operation, so their
pointwise frame quantifies over every bin.

Link followed by unlink restores the selected list head, old head's links,
all bin coordinates and all payload fields. The removed node retains inactive
links (`previous = null`, `next = old_head`); unlink does not clear them.
Empty, head, middle, tail, sole-node and both roundtrip cases have mandatory
reachability covers. The [negative control](../../proofs/allocator/kani/slab_links_negative.rs)
deliberately claims an old head retains its null predecessor after insertion;
only `NEGATIVE_CONTROL_SLAB_PREDECESSOR` may fail.

## Slot transition boundary

The [slot harnesses](../../proofs/allocator/kani/slab_slots.rs), using the
[local fixture](../../proofs/allocator/kani/slab_slot_support.rs), call actual
`Heap::allocate` on a supplied nonnull partial head. The qualified domain is
class zero, `Layout(8, 8)`, with its 28 slots in a 256-byte span. The fixture
owns one pinned, 256-byte aligned native object with uninitialized payload;
only its header, a freed-cell u16 link when applicable, and one arbitrary
payload byte are initialized. This is a local memory/effect contract, not a
claim that a production page provider has produced this span.
Header links are both null and unrelated bin heads are null in this fixture.
Reserved header bytes are arbitrary and their exact values are preserved.

The prestate is either an issued prefix with no free cells and an unallocated
suffix, or an issued prefix with exactly one freed cell and at least one other
live cell. Bump, freed index and the payload probe are symbolic throughout
these domains. A zero-live bump prefix represents the internal just-linked
fresh slab state; a publicly persistent empty slab is not claimed.
The all-refusing `PageSource` cannot grant a new page, and counters check
nonexecution of its methods. Release panics, so any call is a proof failure.
No buddy/provider operation is stubbed or replaced by a simplified algorithm.

Postconditions check the exact returned slot, alignment and extent; actual
free/bump/live header updates; full slabs leaving the partial list; an arbitrary
other bin in this otherwise-empty local heap; the initialized freed-cell u16
link remaining unchanged on reuse; and a pointwise payload-byte frame.
The bin/link frame is restricted to those supplied null values; unlike the
separate list suite, this fixture does not quantify over other linked slabs
or arbitrary bin/header states. The byte-frame query ranges over every payload
position except the freed-cell link, whose two initialized bytes are checked
separately. Other payload bytes remain uninitialized in the fixture.
An independent arbitrary slot query checks that exactly the selected cell
becomes live, other live/unallocated cells retain their state, the poststate
has disjoint live and unallocated sets, and every previously live cell's
extent is disjoint from the returned cell. These are complete bounded local
prefix/one-free-state contracts, not arbitrary free-chain histories.

The [slot negative](../../proofs/allocator/kani/slab_slots_negative.rs) makes an
actual class-zero bump allocation then deliberately claims the following cell
was returned. Only `NEGATIVE_CONTROL_SLAB_NEXT_SLOT` may fail.

Two larger full-call experiments did not qualify. An all-small-layout,
32-KiB backing fixture and a classes0–15, 512-byte fixture each hit the first
90-second harness cap; remaining same-cost cases were stopped. The wide
fixture's SSA conversion alone took 69.7 seconds, versus 8.75 seconds for the
512-byte fixture. Fixing geometry and using ordinary Heap enabled the bounded
checkpoint; the remaining Hinted solver bottleneck was not isolated.
No assertion counterexample was produced. With fixed class zero, both Heap
operations pass, while both Hinted operations with symbolic priority exceeded
a 30-second cap in the earlier fixed-reserved-byte fixture. The
[Hinted research suite](../../proofs/allocator/kani/slab_hinted_slots_research.rs)
retains that bounded shape and shares the final symbolic-reserved-byte and
literal-geometry assertions. That strengthened research fixture has no accepted
result and is excluded from qualified claims. These timeouts neither establish
a product defect nor disprove the operation. No wider slot search is claimed.

## Composition limits

Proofs use pinned Kani 0.68.0's native64 supported memory model. Source staging
appends only a child proof module to the complete verbatim production file;
the runner checks exact prefix bytes and input hashes before and after the run.
There are no proof annotations in production and no runtime proof cost.
The unused `RECIPE_SOURCE` include-string sees the staged file; this checkpoint
does not claim a recipe/source-fingerprint contract. Checked methods do not
read that constant.

No experimental function/loop contracts or unchecked operation stubs are used.
Native alignment/addressability and pointwise accesses do not establish Rust
aliasing/provenance completeness, Wasm pointer/layout refinement, physical page
provider behavior, or exclusive ownership exported by `acquire_span`.
The slab allocation's fresh-span branch, arbitrary release, final-span return,
resize/copy/failure behavior, global list histories and caller liveness remain
open. A valid buddy/span producer contract must be composed before claiming
the entire allocator. Fixture teardown is not a proved release transition.
These are checked one-step producer facts with explicit caller premises;
they do not install an automatic cross-verifier lemma or a trusted whole-slab
ownership boundary. A downstream proof must discharge those premises and
reuse the checked domain, or inline the unchanged production operation.

## Reproduction

From the owning checkout with the existing isolated pinned tools:

```sh
python3 verification/tools/kani.py run slab-links --timeout 90
python3 verification/tools/kani.py run slab-links-negative --timeout 30
python3 verification/tools/kani.py run slab-slots --timeout 30
python3 verification/tools/kani.py run slab-slots-negative --timeout 30
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

All six final list harnesses passed strict complete-report validation in
315.199 seconds under a 90-second per-harness cap. All 18 mandatory covers were
satisfied. The list negative completed in 0.223 seconds: exactly its named
assertion failed, with the other safety/assertion checks passing and its cover
satisfied. The final list fixture admits an arbitrary opaque prefix head,
removing the initial checkpoint's second-node-only fixture restriction.
These are solver times, not allocator instruction measurements.

The final two-Heap slot suite passed in 21.544 seconds under 30-second caps,
with all ten covers satisfied. Its final next-slot negative completed in
1.456 seconds with only the designated false assertion failing. All 100
verification-tool tests, local documentation links and research indexes pass.
No production bug was found in the qualified scope; SDK source is unchanged.
Generated logs, compiler artifacts and solver JSON remain ignored under
`verification/tmp/` and are not evidence committed to the repository.


The [sixth batch](../../../research/verification/qualifications/batch6.md) extends actual partial allocation and
nonfinal release to both policies/classes 0 and 15. The earlier result above
retains its original identity. Nine new [paired UNLINK controls](unlink-correspondence-batch6.md)
check the admitted byte-Slab/typed-Heap representations, including the original
ordinary complete allocation call. A separate [LINK comparison](slab-release-batch6.md)
exposes a false-theorem discrepancy in one mixed representation and remains
unqualified. Passing local controls does not establish general verifier or Rust
memory-model correctness.
