# Typed region: first native screen, 2026-10-19

Core source: `373bb07e`. This isolated implementation replaces per-local-object Store ownership with one
Store-owned, nonmoving typed region and persisted incremental tracing. It is not
selected for production or an actual-IC performance claim. The scalar result
rejects a heavy build of this shape; the owning case is near parity.

The candidate has dynamic object/payload growth, explicit RegionNative lowering,
local bytes/strings/arrays, trace-plan contracts, and an explicit Foreign adapter
for genuine Store handles. Short read loans cover each collection traversal.
An outer nonborrowing frame prevents collection across staged heads and reentry.
Foreign pins remain until actual local sweep, a deliberate change from immediate
last-alias invalidation. Retiring the anchor delegates its outgoing releases to
ordinary Store reclamation. No old-layout reader is supplied.

The locked/offline release example `region_cost` compares 1,024 identical scattered
keys and module scope boundaries. It includes scalar u64 and an owning record
with 304 bytes and 64 UTF-8 bytes, allocation, hit/miss reads, fresh replacement,
delete/reinsert, unlink, populated/empty full collection and anchor retirement.
Construction, lifting, drops and ordinary automatic reclamation are timed;
validation and stat snapshots are outside phase timers. Region Map is AVL with
separate index/value objects; selected NativeMap uses the packed native B-tree
with degree eight (up to fifteen entries per node). This is a
whole representation comparison, not an isolated ownership/collector experiment.

Six fresh processes ran the same immutable binary in a fixed four-arm order.
All model, checksum, full-drain and final resource/private-slot assertions passed.

| Profile | Selected median phase sum | Region median phase sum | Median paired ratio |
| --- | ---: | ---: | ---: |
| Scalar u64 | 5.040 ms | 32.079 ms | 6.333x |
| Owning bytes/text | 47.359 ms | 46.378 ms | 0.982x |

Owning paired ratios range from 0.952 to 1.008. Median owning reads are 3.014 to
1.798 ms and replacements 14.360 to 4.059 ms, but delete/reinsert rises from
7.982 to 11.413 ms, and the two region tracing drains add 12.783 ms. These data
support no material end-to-end gain. Native timings do not price IC tracking or
Wasm metering and do not predict heavy-workload instructions.

After populated full drain, allocated Store bytes are 174,080 versus 779,008 for
scalar and 2,558,208 versus 2,217,216 for owning. After unlink/full drain, warm
region backing remains 639,744 scalar / 1,647,872 owning bytes, versus selected
108,544 / 633,344. Region object payload drops to 40 bytes in two root/header
objects, but retained object-header high water stays 3,074 / 8,194. Both collector
pending flags are false after the forced drains. Final anchor retirement returns
live resource/private-slot counts to each arm's bare-module baseline; physical
address space and descriptor capacity need not shrink. Store counters overlap.

The exact-source native gate passes six kernel tests, five owned/foreign tests,
nine negative API doctests and three collection-model tests. It covers more than
700 cyclic objects, more than 2 MiB payload, bounded cursor resume/reopen, trace
role/catalog rejection, stale IDs, nested frame protection, exact foreign alias
releases, dead-anchor denial and Store-only finalization, queue reuse and
interleaved collection. Actual IC rollback/KEEP qualification of this dynamic
implementation, a general safe branded collection facade, stable-memory paging
and generational collection remain unqualified. Runtime structural-program
compilation occurs at first type registration. Idle subthreshold debt is lazy;
full drains here are explicit and charged. Takt adapter files remain separate
uncompiled work at this core milestone.

[Receipt and exact raw evidence](qualification/typed-region-native-screen-2026-10-19/receipt.json)
record the compiler, both content-freshness controls, emitted executable hash,
258 unchanged source pins, commands, logs and all phase rows. Shared ignored run
outputs remain under `rrt/tmp/perf-round8/typed-region-native/cost-screen`.
