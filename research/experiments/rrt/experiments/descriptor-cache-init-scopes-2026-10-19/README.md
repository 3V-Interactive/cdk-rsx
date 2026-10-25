# Constructor admission lifetime trial

Isolated follow-up to held grouped cache `d701f202`. Heap benchmark business
and seed methods bypass Store, while generated initialization still constructs
a catalog and marker-only Market module. The grouped descriptor allocation is
currently retained beyond that constructor Write through root cleanup, then
freed. Long-lived control-cache Rc allocations remain interleaved with it.
The exact cause of the later heap tracking-cost shifts is not established.

This trial changes only fresh-initialization cache lifetime. `Module::create`
executes the full initializer in one Write. The completed scope releases its
derived descriptor cache before cleanup starts; each subsequent bounded cleanup
Write does likewise. All normal cache admission, full64 capacity, publication
checks, ownership finalization and reclaim work stay intact within each Write.
Open/conversion retains its existing installation-wide caching and end cleanup.
No Store fields, owner representation, hit branches or cache-as-proof exception
are added. The init cleanup policy is a private compile-time parameter.

The focused initializer test explicitly checks that the current constructor
Write has populated admissions, then existing tests check empty post-init state,
ordinary reuse, conversion, collisions, stale handles and root coherence.
Measure the populated SDK heap gate before broad/heavy work; do not promise
that an earlier free restores the control's allocation addresses.

## Source result: no IC gate

Seven focused native checks pass on the archived patch (37.21 + 7.55 seconds,
compilation included). No IC build was launched. The saved actual heap root
trace has no descriptor access in its final cleanup Write. `reclaim_units`
reads already-cached owner metadata, sees an empty retirement head and stops;
its empty maps, sets and Vec do not allocate. Thus moving the cache free from
after that scope to just before it should not change the allocator state at
binding. This removes the proposed causal explanation for the heap workload.
The native-only patch is preserved, then runtime files are restored to `d701f202`.
Do not promote it or claim a speed result. A paired heap-node address diagnostic
is the next source-supported investigation; even that will not by itself prove
the complete tracking access/dirty set.
