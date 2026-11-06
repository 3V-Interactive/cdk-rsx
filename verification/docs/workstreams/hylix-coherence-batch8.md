# Hylix dirty-index coherence: batch 8

Base factory `6c14ca71`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK implementation changes.

The component retains complete unchanged actual WorkingSet/context source and
platform Memory modules. Only Arena's exact Block/Storage declarations are
selected for module compilation, as in the historical publication component;
no Arena allocator contract is supplied. Two real Rc-owned initialized 512-byte
Scoped buffers supply the method-local state. Selected mark/remove bodies retain
all dirty-vector/Segment statements and Rc::get_mut, replacing only the resident
map lookup and moved-resident map lookup with supplied bindings. DirtyIndex is
explicit Vec/stats metadata, not a replacement cache. Actual HashMap embedding
and map detachment remain separate native checks. FIFO and pools are excluded.

The bounded predicate admits at most two resident identities, 0 and 512, plus
one explicit detached victim. Dirty identities are unique, each has a nonempty
valid interval, and its dirty_position points back to that identity. Every dirty
resident/detached owner has one list entry. Clean positions may be stale. During
actual eviction the victim is removed from the map before remove_dirty; the
formal fixture moves the supplied Rc into the detached phase explicitly; the
native fixture performs the actual map transition. No complete eviction/refill
algorithm is claimed.

The selected State::mark_dirty body checks empty and repeated marks, interval union and two
distinct dirty residents. The selected non-last remove_dirty body checks the swapped
identity's new position while an independent Rc pins its immutable byte slice,
then checks last removal. Pointer, payload and pin counts are framed.

The actual finish experiment starts from two admitted dirty residents with fixed
eight-byte intervals and an exclusive initialized 1KiB native Memory fixture.
Payload words outside those intervals are zero, matching the admitted provider;
the two dirty words are arbitrary.
Its proposed normal-return contract is to write each interval once, empty the dirty vector,
clear ranges and frame all other provider bytes. The fixture uses retained clean
buffers; this actual-map experiment remains unqualified. Provider mutation Err
must abort; a native finite client checks that
an earlier successful write and the failed write's partial prefix remain
visible before the entire failed image is abandoned. This is not rollback.

Kani uses the immutable corrected native64 profile, normal safety/unwind checks,
90-second harness caps and declared unwind66. Native allocation/ownership,
std containers/compiler models and raw word-to-byte transport remain trusted.
No pool origin, arbitrary cache history, physical stable-world construction,
Arena/Store publication, IC rollback or general Wasm refinement is proved.
The older cold-cache timeout is not rerun or relabeled here.

The actual-map repeated-mark attempt at factory `072f863b`/SDK16,
`20261106T004704Z-mark-9567ae89`, reaches the unchanged 90-second cap in
HashMap/SIMD symbolic execution with no completed checks. It remains unqualified
and is not repeated unchanged. The method-local lookup seams above are the
explicit fallback; they do not establish an actual State/cache theorem.

The local predicate's first form at `292d73d7`,
`20261106T005307Z-mark-d6932e2b`, also reaches the unchanged 90-second cap with
no completed checks because length-dependent scans expand under unwind66. An
exact two-position predicate removes those impossible scan iterations without
changing the admitted states or lowering the checked word-owner bound. Local
mark/remove then pass at `9d39f32c`; those preliminary receipts retain that source.

Actual finish at `9d39f32c`, `20261106T005627Z-finish-54cd1da5`, reaches the normal
90-second cap in std HashMap symbolic execution, with no completed checks. It is
retained as explicit `finish-research` and excluded from default `all` acceptance.
Finish, actual map lookup/removal, cache/provider origin and the complete cache
history remain formal seams. Native success does not close them.

The runner seals complete source, canonical staging, tool identities and fresh
independent assertion/cover inventories before verification. Three controls
must fail at their exact authored assertions: lost dirty identity, stale moved
position and changed pinned neighbor. A separate resealed actual-body mutation
must fail canonical staging admission. Native execution binds the production
compiler, source, staged files and executable. No shared runner is changed.

```sh
PYTHONPATH=verification/tools python3 -m unittest test_hylix_coherence test_hylix_publication
python3 verification/tools/hylix_coherence.py all
```

Qualification pending a clean source freeze. Generated outputs remain ignored
under verification/tmp for integration review.
