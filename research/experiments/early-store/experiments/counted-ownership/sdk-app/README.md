# Counted ownership populated SDK screen

Exact counted runtime `a88936bb` passes the existing 96-row populated application
screen: sizes 100 and 100,000, three trials, retained/stable/heap/upstream controls,
288 measured intervals and 2,568 actual endpoint calls. Every row's complete
generated-endpoint metered instructions is **exactly unchanged** from the selected
NativeMap control. All actions, replies, before/after state inspections and memory
observations are exact. This is an early regression gate, not an RRT gain or
ownership lifecycle qualification.

| Control | Sum of 24 row means, control and candidate | Change |
| --- | ---: | ---: |
| RSX retained | 329,327,856 | 0% |
| RSX stable | 323,152,144 | 0% |
| RSX heap | 294,784,414 | 0% |
| Upstream stable | 426,188,970 | 0% |

The sums combine interval totals of different lengths; they are a regression
summary, not one average endpoint cost. Raw rows retain operation counts and
per-call means. One separate no-op precedes each restored scenario; it is never
subtracted. Distributed scenarios include all 32 returning calls and the mixed
trace includes all three, with no intervening state/observer query. The shared
observer measures after the original wrapper returns, including argument/reply
handling and cleanup. Its small overhead/prepaid block tail remains; scheduler
round overhead is outside that counter. Cycles are separate.

The selected control is the previously qualified e757 NativeMap SDK screen,
reused by the selected `f1a1804f`/`dadc33aa` source. Its later source differences
are comments, the unsafe Memory implementation contract and native test support;
there is no later executable platform/collection/Store algorithm change. The
archive records that exact source diff. The candidate contains no descriptor
cache, terminal-node, Candid or compiler candidate. The benchmark and observer
sources are unchanged; the same hash-pinned typed runner, shared observer and
upstream binaries are reused. Three fresh canonical backend builds have fresh
native interfaces, ordinary typed Candid checks and source/artifact markers.

Canonical parallel build wall times were 13.959, 7.428 and 4.705 seconds for
retained, stable and heap; the PocketIC run took 18.865 seconds. Both content
freshness settings were enabled and source hashes for 353 guarded files were
unchanged after builds and execution. No qualified unchanged control was rebuilt.
An initial copied-driver preflight still compared one source against c124; that
assertion stopped before any build or IC call. The corrected driver checks all
SDK crate bytes against a889, and both attempts are archived.

`receipt.json` indexes the archive, and `audit.py` verifies hashes, canonical
markers, source equality, observer closures and exact raw comparisons without
running the benchmark. This leaves actual IC alias/trap/KEEP/reclaim qualification
and any selected RRT measurement pending.
