# Internal descriptor reuse: source review

No blocking source issue was found at frozen `e210258b`. The
[receipt](qualification/descriptor-internals-source-review-2026-10-19/receipt.json)
pins and archives both production files and the three focused tests. This was a
read-only review, with no new build or measurement.

The raw-slot helper remains private kernel infrastructure. Its callers keep the
original free-list, kind-neighbor and retirement-list checks. Deferred disposal
still ignores an old serial after slot reuse before attempting live admission.
Graph operations instead use the existing validated Write lookup, which checks
Store identity, serial/state, owner, retirement policy and storage support even
on a cache hit. The helper does not manufacture an unchecked capability.

Full descriptor publication replaces the cache entry and invalidates object
admission. Narrow allocation-head, root and revision publications patch the same
cache fields. Free publication replaces the descriptor with its free state;
reuse publishes a new serial before exposure. Fresh descriptor-page writes
cannot alias an existing live descriptor. Existing unique Memory authority,
Store-open reset and successful-scope cache return remain the coherence boundary.
No new borrowed bytes, ownership pins, finalization boundary or reclaim work
unit is introduced.

The new tests exercise pending old disposal after same-scope reuse, ranked and
unranked hybrid-storage aliases through collisions and bounded cleanup, and
structural-error ordering with native rollback. The author's focused/native and
populated SDK gates remain separate evidence. A cache hit avoids descriptor
decoding but still clones its value; neither that fact nor native timing proves
an IC saving. Any changed allocator placement stays included in measured totals.
