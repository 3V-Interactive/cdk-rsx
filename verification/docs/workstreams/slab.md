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
The nonnull-predecessor fixture selects that predecessor as the head, so the
checked nonhead removal is the second node. Arbitrary longer prefixes remain
open in this checkpoint. Empty, head, middle, tail, sole-node and both roundtrip cases have mandatory
reachability covers. The [negative control](../../proofs/allocator/kani/slab_links_negative.rs)
deliberately claims an old head retains its null predecessor after insertion;
only `NEGATIVE_CONTROL_SLAB_PREDECESSOR` may fail.

## Composition limits

Proofs use pinned Kani 0.68.0's native64 supported memory model. Source staging
appends only a child proof module to the complete verbatim production file;
the runner checks exact prefix bytes and input hashes before and after the run.
There are no proof annotations in production and no runtime proof cost.

No experimental function/loop contracts or unchecked operation stubs are used.
Native alignment/addressability and pointwise accesses do not establish Rust
aliasing/provenance completeness, Wasm pointer/layout refinement, physical page
provider behavior, or exclusive ownership exported by `acquire_span`.
The slab allocation's fresh-span branch, arbitrary release, final-span return,
resize/copy/failure behavior, global list histories and caller liveness remain
open. A valid buddy/span producer contract must be composed before claiming
the entire allocator. Fixture teardown is not a proved release transition.

## Reproduction

From the owning checkout with the existing isolated pinned tools:

```sh
python3 verification/tools/kani.py run slab-links --timeout 90
python3 verification/tools/kani.py run slab-links-negative --timeout 30
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

All six list harnesses passed strict complete-report validation in 303.24
seconds under a 90-second per-harness cap. All 18 mandatory covers were
satisfied. The list negative completed in 0.223 seconds: exactly its named
assertion failed, with the other safety/assertion checks passing and its cover
satisfied. These are solver times, not allocator instruction measurements.
All 98 verification-tool tests, local documentation links and research indexes
pass. No production bug was found within this scope.
Generated logs, compiler artifacts and solver JSON remain ignored under
`verification/tmp/` and are not evidence committed to the repository.
