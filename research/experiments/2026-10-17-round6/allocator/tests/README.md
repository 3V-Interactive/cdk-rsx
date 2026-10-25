# Private release batch tests

Baseline: `0ad1dd5`. Requires the allocator candidate with
`StoreWrite::free_private_slots` and internal `release_private_batch`.

`tests.patch` adds three public valid-input tests, one internal rollback test,
and expands the existing mixed Hash clear ownership fixture from 40 to 260
entries. The latter exercises a clear chunk containing more than 64 pooled
entries, ordinary large entries, duplicate reference occurrences, root aliases,
reopen and reinsertion. Existing Hash cursor tests cover zero/nonzero revision
semantics and trap restoration.

The allocator tests cover both placements, interleaved classes, partial and full
slabs, excess empty backing return, one retained empty slab per class, exact live
slot accounting, reopen, reuse and tail zeroing. An empty batch preserves all
metadata; a nonempty batch with no backing frees publishes one revision.

Deliberately invalid calls use the checked internal helper, wrapped in the same
mutation trap boundary as the public API. A test-local host snapshot simulates
IC rollback. Every failure follows an actual valid release and must restore
stats and descriptor revision, including duplicate addresses after an excess
slab was reclaimed. Wrong resource/tier, stale, duplicate, unaligned and
out-of-capacity inputs are covered. Production Store gains no snapshot code.

No tests or builds have been run by this helper. Only pinned rustfmt was used.
