# Grouped descriptor cache and aligned allocator: IC lifecycle

The unchanged 17-case cache/owning-value protocol passes on exact SDK
`d2ff07d28e04b4c818e40958822e19f7dd19133d`. Actual IC execution takes **6.104
seconds**; three full canonical builds take **83.669 seconds** separately.
All 323 guarded inputs remain unchanged through build and execution; 310 SDK,
tool and configuration inputs match the frozen SDK commit. The three different
ordinary Wasms have fresh native-derived interfaces with the same DID hash.

The candidate keeps the grouped descriptor cache and successful startup cleanup.
Its private transient `RuntimeHeap` has 4096-byte alignment and compile-time
size/alignment assertions. This does not change persisted contracts. The fixture
uses generated root initialization and post-upgrade hooks, so installation and
both KEEP upgrades exercise the actual allocator and `initialize_actor` /
`open_actor` startup path. Normal updates retain finalized cache admissions.

The seven warm-cache checks cover returning updates, full-key collisions, current
root/revision replacement, a late trap after root finalization followed first by
another Write without reopening Store, two changed-binary KEEP upgrades, rejected
contracts preserving old state and binary, and exact-slot reuse rejecting stale
handles. The ten owning-value checks cover full payloads and aliases, external
fallback, same-write moves, rollback, KEEP, rejection and bounded reclamation.
All three 32-payload churn batches take exactly 160 budget-one cleanup units.

The [receipt](receipt.json) indexes all 47 archive members, including the three
Wasms, 18 canonical output hashes, source snapshot and post-IC guard, build logs,
unchanged runner and helper pins, raw assertions and source review. The exclusive
warm target was released before the IC run. No new native or broad suite was
needed for the unchanged fixture.

One failed preflight is retained: an incorrect assumption about this older
branch's SHA dependency led to a fixture lock edit. `--locked` stopped before
canister compilation. The fixture lock was restored to the frozen commit before
the successful builds; no failed artifact ran. The raw runner retains a historical
`5388` scope label because its operations and assertions were reused unchanged;
the build receipt and snapshot identify the actual `d2ff07d2` SDK.

This qualifies lifecycle behavior, not throughput or strict SDK nonregression.
The separate application screen retains its small positive instruction deltas.
No production cache counter was added, and no explicit conversion scenario was
added: unchanged conversion code finishes through `open_actor`.
