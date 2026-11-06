# Hylix dirty-index coherence: batch 8

Base factory `6c14ca71`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK implementation changes.

The component uses complete unchanged actual WorkingSet/context source and
platform Memory modules. Only Arena's exact Block/Storage declarations are
selected for module compilation, as in the historical publication component;
no Arena allocator contract is supplied. Two real Rc-owned initialized 512-byte
Scoped buffers are inserted into an actual std HashMap. This is a supplied
owning resident seed, not a proof of cold loading, pool allocation, or cache
population. FIFO state and pools are outside the dirty-index predicate.

The bounded predicate admits at most two resident identities, 0 and 512, plus
one explicit detached victim. Dirty identities are unique, each has a nonempty
valid interval, and its dirty_position points back to that identity. Every dirty
resident/detached owner has one list entry. Clean positions may be stale. During
actual eviction the victim is removed from the map before remove_dirty; the
proof fixture performs that same std map transition and checks the detached
phase explicitly. It does not claim the complete load/eviction/refill algorithm.

Actual State::mark_dirty checks empty and repeated marks, interval union and two
distinct dirty residents. Actual non-last remove_dirty checks the swapped
identity's new position while an independent Rc pins its immutable byte slice,
then checks last removal. Pointer, payload and pin counts are framed.

The actual finish consumer starts from two admitted dirty residents with fixed
eight-byte intervals and an exclusive initialized 1KiB native Memory fixture.
On normal return it must write each interval once, empty the dirty vector,
clear ranges and frame all other provider bytes. The fixture uses retained clean
buffers. Provider mutation Err must abort; a native finite client checks that
an earlier successful write and the failed write's partial prefix remain
visible before the entire failed image is abandoned. This is not rollback.

Kani uses the immutable corrected native64 profile, normal safety/unwind checks,
90-second harness caps and declared unwind66. Native allocation/ownership,
std containers/compiler models and raw word-to-byte transport remain trusted.
No pool origin, arbitrary cache history, physical stable-world construction,
Arena/Store publication, IC rollback or general Wasm refinement is proved.
The older cold-cache timeout is not rerun or relabeled here.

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
