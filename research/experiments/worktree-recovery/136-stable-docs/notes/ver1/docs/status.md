# Current implementation and limits

The selected native runtime is promoted into `ver1/crates/` and `rrt/`, replacing
the former object/codec/ownership-graph engine. The public capability is Store;
there is no separate research runtime to select for application development.

## Implemented

- Explicit retained allocation over the platform Heap and shared page authority;
  default Global allocations remain transient, with no fixed scratch quota.
- Native retained Map/Set/Vec/Queue/Box/Rc/String plus SharedSlice/SharedString.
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
- Experimental stable64 arena, compiled fixed-record codecs and stable module
  records in the existing Store tree; stable Map/Set/Vec/Queue/Blob/String/Cell/
  Shared. Module records decode once per actor frame and publish each remaining
  dirty record once at finalization; collection row edits publish on Drop.
  Focused native tests and actual IC lifecycle gates pass. Explicit
  move/share/retire authoring still requires careful ownership handling.
- Scoped stable temporary owners and a key/count-preserving balanced Map
  conversion builder. Actual million-row conversion crosses two default IC
  upgrade slices, reuses freed nodes without advancing the stable frontier and
  passes subsequent KEEP; this is layout-specific evidence, not an arbitrary
  migration capacity guarantee.
- Generated named-record field ownership transfers, with a compile-time
  fieldwise-ownership certificate and preserved module privacy. Same-size
  persisted core-Wire interpretation changes propagate through carrier/owner
  contracts to rooted admission.
- Separate `rrts/` stable-domain-state libraries and generated Fourcans app.
  Typed ownership snapshots compare owning-field identities without codec round
  trips; immutable payloads/slices materialize directly into transient typed
  values, and Reactor shares exact saved request bytes through counted edges.
  Native behavior tests, actual IC lifecycle gates and the complete matched
  Heavy16 correctness checks pass. Key-selective Map access and scoped provider
  decoding reduce stable workload instructions by 48.78% from its first baseline;
  it remains substantially slower than retained RRT.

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

Stable domain records intentionally keep small retained directory, attachment
and record anchors. A heap-independent stable root is not a project requirement.

The final combined source `f294d1a5` passes 170 tests/doctests across the selected
SDK packages (zero failed/ignored), rather than a newly measured full-workspace
total. Native RRT passes 180 tests and eight doctests; RRts passes 165 native tests
and five doctests. Each standalone state-contract fixture separately passes 14
tests and two intended compilation failures. These overlapping dependency cohorts
are not a unique aggregate test count. All 18 final canonical artifacts build.
Actual IC gates pass three SDK scenario groups, four root groups, five stable
ownership/conversion groups, ten pending-local groups and all five Fourcans
lifecycle checks for each backend. Earlier promotion artifacts separately qualify
nested conversion, callback recovery and timer cancellation.

The original qualified promotion artifact uses 107.757B complete instructions /
49 rounds, with exact work and certified maintenance drained. Its independently
audited Motoko control uses 118.381B / 49 rounds: about 9% fewer instructions for
that Rust artifact and equal completion time.
These are artifact-specific measurements, not a universal collection-speed claim.
The fresh retained control for stable integration uses 105.190B / 49 rounds.
Native algorithms are unchanged; its reduction comes from fewer charged heap
regions. The stable result and exact artifact identities are recorded in the
[matched RRts report](../../research/experiments/2026-10-20-stable-runtime/rrts-heavy16.md).
The qualified stable access candidate uses 1,132.656B / 188 rounds, versus
2,211.971B / 349 for that first stable control. See the
[performance report](../../research/experiments/2026-10-20-store-next/performance.md).
The final combined retained/stable artifacts use **105.262B / 49 rounds** and
**1,132.909B / 179 rounds**, respectively: +0.0680% and +0.0223% instructions
versus those qualified controls. Stable remains 10.76 times current retained cost.
The final named-row million-entry conversion uses **3.210B bracketed instructions**
across two default installation slices, with the allocation frontier unchanged
and exact subsequent KEEP. This is costlier than the historical raw-owner probe;
see [combined qualification](../../research/experiments/2026-10-20-store-next/integrated.md)
for exact sources, measurements and limits.
See [verification](verification.md),
[promotion evidence](../../rrt/research/qualification/native-promotion-2026-10-20/)
and [the whitepaper](../design/kernel.md).
