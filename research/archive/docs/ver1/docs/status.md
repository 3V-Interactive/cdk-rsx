# Current implementation and limits

Nyxus, the persistent heap engine, and Hylix, the stable engine, share the
module tree in `ver1/crates/`; `rrt/` targets Nyxus and `rrts/` exercises Hylix.
They replace the former object/codec/ownership-graph engine. The public capability is Store;
there is no separate research runtime to select for application development.

## Implemented

- Nyxus explicit retained allocation over the platform Heap and shared page authority;
  default Global allocations remain transient, with no fixed scratch quota.
- Nyxus Map/Set/Vec/Queue/Box/Rc/String plus SharedSlice/SharedString.
- Per-Memory engine selection for each complete Data record: Nyxus by default,
  Hylix explicitly. Modules can compose several private memories with different
  engines beneath any parent at any depth under one root.
- Owner-private Data and opaque ChildSlot/ChildMap attachments beneath one root.
- Move-only Detached tickets, nonowning generation/epoch-checked ModuleRef,
  scoped read/write guards and transient services independent of attachment paths.
- Owner-local typed conversion that moves unchanged native collections.
- Compiled physical layouts, source/semantic policies, exact source admission and
  raw bootstrap/clean-marker checks before native pointer interpretation.
- SDK-owned transient allocator and generated root init/pre/post lifecycle;
  bounded Wire endpoints, async calls, timers and executor.
- Owner-private memory declaration generation, rooted owning-type catalog closure,
  scoped service/view/dependency generation and ordinary APP teardown inventories.
  Custom semantic inputs and extra transient roots remain explicit.
- Generated root admission from its actual actor service, explicit predecessor
  catalogs, publication after successful binding, and a static adapter for
  existing generic RRT service views.
- Persistent Reactor/Rechain/Takt and JSON-generated workflow ports in `rrt/`.
- Hylix stable64 arena, compiled fixed-record codecs and module
  records in the existing Store tree; Hylix Map/Set/Vec/Queue/Blob/String/Cell/
  Shared/SharedCell. Module records decode once per actor frame and publish each
  remaining dirty record once before segment flush; collection row edits publish into
  coherent arena bytes on Drop. Class-local slabs and a bounded clean segment
  cache replace the earlier prefix-read arena. Defaults are 256 4-KiB segments
  (1 MiB payload plus metadata), clean retention across committed write frames,
  query discard and provider teardown before KEEP. Storage wrappers forward
  required frame hooks. A bounded list stages dirty resident keys once and
  finalization visits that list without scanning clean segments. Explicit
  move/share/retire authoring still requires careful ownership handling.
- Dense payload pools now lease default 4-KiB segments from exact 64-KiB backing
  allocations, with metadata outside. First use initializes only one slot;
  unpinned eviction reuses both its unique Rc control and initialized payload,
  while pinned views keep their lease and all-pinned misses use scoped Vec
  scratch. Refill clears dirty tracking and publishes only after a successful
  read; failed refills release the victim.
- Cell borrow bookkeeping holds four distinct live allocation identities inline,
  with growable overflow and immediate release of empty overflow backing.
  ContextLoan, epoch, reader/writer and retirement exclusion remain.
- SharedCell combines the counted owners and encoded mutable payload in one
  stable allocation, with one 16-byte Block carrier and direct per-guard decode.
  Takt uses it for nodes, parallel results and history, retaining Store and Cell
  loans. Nonfinal count updates may coexist with payload guards; final retirement
  requires an exclusive allocation loan before nested owners are freed. The
  workflow contract pins its source-qualified Collections interpretation policy.
- Active same-segment `read_with` combines checked header validation and payload
  access under one pin. Crossing/inactive paths remain checked; formats and
  cache policy are unchanged. This reduces local work, not established mapping fees.
- Map/Set insertion uses one read-only search, retaining the leaf and only the
  ancestor suffix needed to absorb splits. Provider loans end before
  encoding or writes; overflow exists only in transient workspace and persisted
  nodes remain within capacity. Encoded planes and split entries move without
  materializing unchanged owners. Only compared keys and returned values decode;
  only new key/value spans encode after zero-initialization. Removal/rebalancing
  likewise move encoded planes, reuse root/sibling workspaces and decode only
  comparison keys and the returned row. Retirement and conversion materialize
  consumed/constructed owners.
  Iterator frames own encoded bytes across provider visits.
  Nodes now pack live keys, values and branch-only children into an initialized
  prefix. Structural writes and iterator copies omit spare capacity. The compiled
  interpretation policy changes; ordering, owning carriers and node capacities
  remain. No legacy reader is retained.
- Checked `Storage::copy_bytes` preflights complete live-generation ranges,
  preserves memmove overlap and transfers bytes without ownership events. Arena
  uses resident-segment moves or bounded scratch; default providers preserve
  read/write observation. Queue growth and Vec shifts share this primitive.
- The stable arena caches decoded frontier/generation/class bins inline and
  publishes changed metadata once per completed write frame, after retirement
  and module publication. Discard invalidates the cache; unscoped mutations
  publish synchronously. The stable anchor format and generation checks remain.
- Opt-in `stable-page-reuse` provider-call/byte and bounded region diagnostics.
  Observed 64-KiB repeats and 4-KiB novelty/overlap cover a controller-turn subset,
  not whole-execution first access or IC page fees. Overflow/incomplete history
  is explicit. Historical dense-era artifact 80ed163a captured 32 turns with all 1,020
  physical reads wholly novel at observed 4-KiB granularity in their turn;
  this is not a combined-artifact or full-Heavy16 capture. Ordinary builds
  compile the counters out.
- Separate unsafe `Plain` physical native-record proof, requiring initialized,
  pointer-free, padding-free bytes and a frozen physical/endianness contract.
  RRts remains Codec-backed; there is no new native stable Map implementation
  or qualified Plain application conversion/KEEP.
- Scoped stable temporary owners and a key/count-preserving balanced Map
  conversion builder. The frozen million-row conversion crosses two default IC
  upgrade slices, reuses freed nodes without advancing the stable frontier and
  passes subsequent KEEP; this is layout-specific evidence, not an arbitrary
  migration capacity guarantee.
- Generated named-record field ownership transfers, with a compile-time
  fieldwise-ownership certificate and preserved module privacy. Same-size
  persisted core-Wire interpretation changes propagate through carrier/owner
  contracts to rooted admission.
- Separate `rrts/` Hylix libraries and generated Fourcans app.
  Typed ownership snapshots compare owning-field identities without codec round
  trips; immutable payloads/slices materialize directly into transient typed
  values, and Reactor shares exact saved request bytes through counted edges.
  Selected main artifacts pass matched full-workload and application lifecycle
  checks; component and historical results retain their exact artifact scope.
  Individual operation and historical gains are not additive.

## Not implemented by this runtime

- General upgrades with pending work or unresolved remote calls. Full drain
  remains the default. Native RRT has a narrow explicit opt-in for pinned local
  work; external waits, uncertain effects and live physical handlers remain
  excluded. RRts does not opt in automatically.
- Cross-compiler/standard-library image migration. The current certificate
  deliberately rejects a different compiler, even when measured layouts match.
- The removed engine's HashMap, HashSet, RadixMap, BloomFilter, RTree, Cell,
  Blob, log and resource-pool APIs. Native replacements need real implementations
  and representation recipes.
- General tracing GC, moving compaction, automatic workload affinity or automatic
  discovery of every transient/static root.
- Rechain archive/Reader functionality in the minimal port. Local chain behavior
  and workload accounting remain; unsupported legacy code is removed.

## Qualification boundaries

Current selected artifacts are pinned below. Earlier component and historical
measurements retain their own frozen source and artifact scope.

Stable domain records intentionally keep small retained directory, attachment
and record anchors. A heap-independent stable root is not a project requirement.

Final selected MAIN `691ea2f9` uses bottom-up single-search Map/Set insertion.
Hylix **4698ffea** completes Heavy16 in **382,011,879,541
instructions /66 rounds**, **2.40% fewer** than
previous removal MAIN's 391,405,250,500 /66. Admission p50/p95/max is
**21.0/29.4/33.0s** (change **+0.6/+0.6/+1.2s**); root receipt is
**22.2/30.0/34.8s** (change **0/+0.6/+1.8s**). Calls are
1,995, exported heap fees 61,634,880,000, and grown heap/stable
capacity 269,484,032/285,736,960 B. It matches the selected
`5a9cee40` comparison vectors/configuration, with **670 higher complete cycles**.
Full-node extents,
capacity, Arena/WorkingSet and Storage APIs are unchanged; smaller leaf layouts
and dense cache controls are unselected.

Nyxus **43e09f4f** retains **105,264,785,076
/49** and all 14 audit and
67 workload vectors, 25,091 replicated
rows except sequence numbers, across 48 raw comparison groups. Individual query equality is outside that claim. Both final
MAIN artifacts complete exact work with zero errors and pass all five lifecycle
gates. Fresh SDK tests pass **176 native +30 doctests**; RRts passes **134 native
+five doctests**, with 958 source guards unchanged. These dependency cohorts
are not a rerun or aggregate of all historical IC fixtures. See
[final qualification](../../../../experiments/2026-10-21-hylix-bottomup/README.md).

The previous **98597273** removal MAIN remains historical at 391.405B /66,
admission 20.4/28.8/31.8s, receipt 22.2/29.4/33.0s and 279,511,040 stable bytes.
Its separate [qualification](../../../../experiments/2026-10-21-hylix-encoded-removal/README.md)
retains the −11 complete-cycle difference from its isolated removal candidate.

The selected bottom-up policy's separate ascending-map screens cost **3.09%
more at 300k rows** and **35.90% fewer at 3M**, with mixed individual operations.
Shape+leaf (385.380B /66), bottom-up+leaf (382.889B /70) and dense-fast cache
(393.455B /69) remain unselected. Smaller leaves' newly audited 300k screen saves
3.04% and uses 21,823,488 stable bytes, without a Heavy16 instruction win.
The repetition capture failed before its trace ticks; the planned two-tick
repetition comparison remains unqualified despite archived fresh counter snapshots.
Class-fit stopped before implementation;
further population/experiment runs were cancelled. The batch is closed.

Separate interleaved-map screens use 100k/1M rows per map, three maps each.
Single insertion improves about 1.17% at both sizes. Complete mixed screens
change −0.065%/+0.792%, with equal capacities; extra heap-page touches explain
some read regressions. These results do not establish a general lookup speedup.

The [pre-naming layout qualification](../../../../experiments/2026-10-21-db-layout/README.md)
saved 6.73140% with lower latency but cost 1.9265% more in a separate populated-map
screen. Those archived results remain scoped to their exact binaries. The
cooperative 500M body threshold is not a hard finalization cap; per-entry peaks
and grown capacities must not be inferred from complete instruction totals.

Previous SharedCell main **ac3f0441** used **621,395,602,261 /103**, with
43.2/53.4/57.0s admission and 44.4/54.6/58.2s receipt latency, 3,083 calls,
71,525,280,000 heap-page instructions and 293,273,600 stable bytes. Its exact
qualification remains [frozen](../../../../experiments/2026-10-20-stable-shared-cell/README.md).

Previous Inline4/fused main **b993d5ad** used **625,581,024,473 /104**, with
44.4/53.4/57.0s admission and 46.2/54.6/58.2s receipt latency. Its admission
and receipt medians rose **0.6s/1.2s** versus dense, while both p95 values and
maxima improved. Its 3,055 calls, 70,404,160,000 heap-page instructions and
295,501,824 stable bytes are the direct control for the selected result.

Previous dense main 0e27c706 / c2e7ccce used **653,114,199,925 /105**, with
43.8/55.2/58.2s admission and 45.0/56.4/58.8s receipt latency. Its heap-page
instructions were 72,279,600,000 and stable capacity 295,043,072 bytes. It is
historical control evidence for the selected combined result above.

Qualified dirty-key main ad5861eb / 8f21ce75 used **673,429,448,936 /108**, with
47.4/57.0/60.0s admission latency, 89,799,520,000 observed heap-page instructions
and 298,909,696 stable bytes. It is historical comparison evidence for the
selected combined result above.

The previous main source 2718742c / stable artifact b230329b remains a frozen
745,060,274,341 /123 control, with 53.4/67.2/69.6s admission latency. Warm
component 2e1ce8f2 / dcd19888 used 705,221,613,346 /115 and 51.6/62.4/64.8s;
its 125,503,280,000 heap-page instructions and 305,856,512 stable bytes are
component tradeoffs, not the final main metrics. Dirty-key component e0f94465
matched the dirty-key main baseline; dense component 25904736 matched the
previous dense main instruction/function vectors. See [buffered backend history](../../../../experiments/2026-10-20-stable-working-set/fresh-buffered/README.md).

Frozen typed-row source 8970dee2 separately used **739,107,638,416 /128**, with
57.6/68.4/70.8s admission latency. This experiment is rejected for higher latency;
its authoring API and RRts adoption are removed. Component gains are not additive.
See [typed row evidence](../../../../experiments/2026-10-20-stable-working-set/typed-working-set.md).

Twelve earlier frame-buffering probe artifacts separately qualify SDK3/root4/
stable10k7 and a million-row two-slice conversion. The latter uses 3,198,604,082
bracketed /3,219,517,694 complete post-upgrade instructions, unchanged 331,643,072-byte
frontier and exact subsequent KEEP. Those probes and historical promotion,
callback/timer, local-work and standalone fixtures retain their original source
scope. They are not a unique aggregate test count or support for arbitrary
pending-remote upgrades. See [previous qualification](../../../../experiments/2026-10-20-stable-simplification/integrated.md)
and [frame-buffering IC gates](../../../../experiments/2026-10-20-stable-simplification/cache-gates.md).

See [verification](verification.md),
[promotion evidence](../../../../experiments/rrt/qualification/native-promotion-2026-10-20)
and [the whitepaper](../design/kernel.md).
