# Round 8: demand-aware private-pool growth

Status: **both allocator designs are rejected for production**. They preserve
correctness but do not produce a useful measured speedup. The group-backed
candidate passed source review and 156 native checks; the embedded direct-return
candidate passed source review and
[157 native checks](../../archive/artifacts/2026-10-17-round8/growth-embedded/native-execution.json).
Both completed their core IC companions. No growth-hint API, Store format change
or allocator implementation from this experiment is selected for product code;
the source patches, fixtures and receipts are retained as rejected research.
The separate rare-size-class characterization also completed: the hint reserves
16 times as much pool space for each newly encountered class in this fixture.

## Scope and user-facing behavior

The experiment gives HashMap an expected eventual entry-count hint. It does not reserve that many
entries, determine key semantics, or cap growth. The collection persists the
estimate in its own metadata and chooses a refill preference from actual demand.
The shared Store does not know about hash keys, trie geometry or entry counts.
HashSet can forward the same policy because it uses the same engine. Other
collections keep their existing behavior. This API is not selected for production.

The agreed Hash policy is:

| Condition | Requested backing refill |
|---|---:|
| No estimate | Existing ordinary private allocator |
| Estimated, but actual length below 256, or horizon below 4,096 | 4 KiB |
| Actual length at least 256 and horizon at least 4,096 | 16 KiB |
| Actual length at least 4,096 and horizon at least 65,536 | 64 KiB |

`horizon = max(expected_len, current_len)`. Therefore underestimated maps can
advance from actual usage. Estimates of 100,000 and 1,000,000 intentionally share
the bounded 64 KiB ceiling; this first experiment does not reserve increasingly
large fractions of the estimate. The constructor creates no additional backing
slab or allocation group. The policy is evaluated when collection structure
actually needs allocation, and affects only a later pool refill. Existing
reusable slots and slabs are consumed first.

## First candidate: Store primitive and saved layout

The proposed public collection-author primitive is:

```rust
store.alloc_private_with_refill(
    resource,
    payload_len,
    prefix,
    PrivatePoolRefill::FourSlabs,
)
```

`PrivatePoolRefill::{Slab, FourSlabs, SixteenSlabs}` requests 4, 16 or 64 KiB.
The ordinary `alloc_private` entry point keeps its no-hint behavior. This is a
small generic placement primitive, not a universal collection policy framework.
Migration and birth adapters forward it, retaining birth ownership restrictions;
the native range-trace adapter records slots exactly as for ordinary allocation.

Private slots still live in ordinary 4 KiB slabs. Their address inversion, slot
capacity, bitmap, initialization and retirement proofs do not change. A hinted
size class lazily creates an ordinary resource-owned AllocationGroup only when a
refill first requests more than one slab. Fresh groups use `AllocationRole::General`.
Its identity is saved in the pool control; that record grows from 64 to 72 bytes,
still within the same 256-byte allocator class. Store format advances from 9 to
10, and the pool-control magic advances. Earlier prototype layouts are rejected,
not supported by compatibility readers.

Each refill claims exactly one 4 KiB backing slab. Additional buddy fragments
remain private to this resource and size class until needed or released. The
existing group allocator is reused, with an internal prefix-initialized backing
path: only slab metadata is initialized at creation, and each claimed slot is
fully initialized before exposure. A partial slab never enters the ordinary
public allocation admission cache. Pool promotion retains its authority-cache
invalidation.

Group state survives reopen, as does the Hash estimate. Changing a later
preference changes only future refill sizes. It cannot reinterpret existing
slots. A raw collection author who mixes ordinary `alloc_private` calls with the
hinted primitive can temporarily bypass an existing group's spare fragments:
ordinary calls remain ungrouped; hinted calls consume the saved group. Those
fragments remain bounded and are reclaimed with their resource. Hash's persisted nonzero estimate uses the hinted path consistently after
reopening. An explicit estimate setter can change that policy, including setting
zero to return to ordinary allocation; mixed-policy tests cover this case.

## Bounded spare-space proof and reclamation

The extra free buddy fragments are bounded by 60 KiB **per hinted size class**.
This excludes initialized slabs (including partially live slabs and the existing
one warm empty slab), and is not a bound on total collection storage.

Let F be this private group's free buddy-fragment bytes:

1. The group allocates only 4 KiB backing slabs. Its free fragments consequently
   have sizes at least 4 KiB. Allocation searches every eligible group free head
   before requesting fresh backing, so a fresh refill begins with F = 0.
2. A refill obtains at most 64 KiB and immediately claims one 4 KiB slab. Thus it
   sets F to at most 60 KiB. Allocating an existing fragment reduces F by 4 KiB.
3. When a slab is actually released, coalescing adds at most its 4 KiB to F. A
   result of at least 64 KiB already returns to the shared allocator immediately.
   Otherwise the implementation publishes the merged fragment, then returns one
   largest free fragment. That fragment is at least 4 KiB, so F cannot increase.

This induction covers arbitrarily sparse survivors across multiple refill
extents, not merely an append-only tail. The trim is performed only when a
hinted private slab actually returns; ordinary ungrouped pools are unchanged.
There is extra group/trim work on release, which must be measured rather than
assumed free. The group control remains while the collection is live, including
a clear/reinsert cycle, and resource retirement releases it and every fragment.

Accounting counters overlap: `group_reserved_bytes` includes live grouped
backings plus free fragments; `pool_reserved_bytes` includes all initialized
pool slabs, both grouped and ungrouped. They must not be added together. In a
mixed pool, subtracting total pool bytes from group bytes is also incorrect.
The focused fragmented-shrink fixture uses only grouped slabs so that its
subtraction specifically measures F.

## Verification and acceptance plan

Isolated sources, patch and checksums are under
[`experiments/2026-10-17-round8/growth/`](../2026-10-17-round8/growth).
Three focused internal tests cover both retained and stable storage:

- Explicit mixed ordinary/hinted allocation in one size class, verifying backing
  group identity, overlap accounting, release, reopen and retirement.
- Lazy initial slabs; later 16 KiB group creation; consumption before a larger
  64 KiB refill; mixed warm/reusable slots; initialized payloads after reopen;
  budget-one retirement returning all pool/group counters to zero.
- 321 capacity-one slabs spanning many refill extents; fragmented deletion with
  one survivor in each group of 16; nonincreasing F on every actual release;
  bounded clear tail; a disjoint resource's sentinel; reopen and retirement.

The sole measurement owner will run these with the existing group/pool and
migration tests, then compare the same root-attached Hash fixture with no hint,
100k and 1m estimates. Empty/sparse populations, growth past an underestimate,
ordinary lookup/mutation, refill-boundary insertion, bounded clear and memory
statistics matter. The extra group/control and release costs could outweigh the
allocation/locality benefit; production selection depends on actual IC results.

A refill extent is not a physical page-fault or instruction-charge guarantee.
It does not by itself fix the measured source-page overlap between the module
record and Hash root. See the separate IC investigation for that hypothesis.

## If group bookkeeping outweighs the benefit

A single growing collection already receives reasonably contiguous global slabs.
The reused AllocationGroup adds validation and live/allocation counters per slab,
so a faster refill is not guaranteed. An interleaved eight-map control separates
that case from a workload with actual placement competition.

The authorized second isolated candidate embeds the refill domain in the pool
control itself. It preserves the same public API and Hash policy. See
[`growth-embedded/`](../2026-10-17-round8/growth-embedded) for its source,
patch and checksums; it is an alternative to the group-backed patch, not an
additional layer composed on top of it.

The control is 104 bytes, still one 256-byte allocation. It stores a word marking
first use of a larger hinted refill and four buddy free heads for orders 4..7.
Their offsets exactly match the existing group-head arithmetic for those orders,
so the buddy helpers do not need a new domain framework. The already admitted
pool control's identity isolates its fragments; public AllocationGroup admission
continues to reject that control. No separate group-control allocation, group
admission or per-slab group live/allocation counters remain. The existing ordinary
4 KiB backing records, initialization and slot inversion remain unchanged.

The shared-head offset invariant is bounded: explicit search and trim loops use
only orders 4..7; splitting a fresh order-8 extent publishes siblings 7..4; a
coalesced order-8 result immediately returns globally. No order-8 free fragment
with the private control identity is ever published. Consequently coalescing
cannot remove such a fragment through an out-of-bounds head. Const assertions
tie the slab size, first head and logical control length to that geometry.

This alternative's accounting deliberately differs from the first candidate:
`pool_reserved_bytes` includes both materialized pool slabs and their spare
refill fragments, exactly once. Its materialized portion overlaps
`allocated_bytes`; the spare portion does not. Actual public AllocationGroup
counters do not include these private pool domains. No new public counter or
per-slab live counter is introduced. Ordinary pools retain their former values.
The focused tests calculate spare space from actual slab backing membership,
not by subtracting incompatible global counters.

The initial embedded snapshot (`9be1ab95…`) retained the one-largest-fragment
trim for active clear. Before screening, the authorized
[`direct-return successor`](../2026-10-17-round8/growth-embedded-direct)
(`25c6e38a…`) removes that churn: it coalesces the just-freed slab with any
adjacent private fragments, subtracts that entire extent from pool reservation,
and returns it directly to shared space. The returned extent contains at least
the newly freed 4 KiB, so Fnew = Fbefore + 4 KiB - returned_size <= Fbefore. No
private-list publication, largest-head scan or subsequent removal is needed.
This changes only active release; its layout, growth and four tests are unchanged.

Retired slabs return directly to shared space without following their control;
they cannot allocate again. Retirement drains a control's remaining free heads,
one fragment per bounded step, before releasing it. A fourth focused test
deliberately drains and releases a control before its still-live retired slabs,
then verifies all counters return to zero. The policy still keeps one ordinary
warm empty slab while the resource is live.

This alternative still creates one ordinary backing record per materialized
4 KiB slab. A single larger public backing subdivided into private slab records
could amortize those records too, but would change private address admission and
retirement more substantially. That further design is not implemented.


## First measured result: grouped backing is not a win

The [group core companion](../../archive/artifacts/2026-10-17-round8/growth-group/core-summary.md)
contains 324 core timing observations and 66 interleaved observations from the
same two Wasms, with estimates chosen at construction. Empty/one/100-entry
memory matches across estimates, and the actual-refill/late-trap/retry/KEEP
checks pass. Correctness and lazy allocation alone do not make this useful:

- At 100k entries, ordinary population costs about 0.26–0.27% more; query hits and
  misses are exact ties. Clearing 1,024 entries costs about 34–35% more, and the
  directed split costs about 18–19% more.
- Eight interleaved maps with 100k total records cost about 2.8–3.1% more to fill.
  Retained get32 rises from 1,916,503 to 3,515,845 instructions; stable get32 rises
  from 668,957 to 669,946. The hinted placement requires one more MiB of backing
  capacity in this fixture. That large retained regression could reflect working
  set placement, but these measurements do not establish a particular IC charge.
- The 100k and 1m estimates follow identical bounded policies in this core
  population range and produce the same results. Actual one-million-entry
  population is a separate [completed companion](../../archive/artifacts/2026-10-17-round8/growth-group/large-summary.md):
  hit/miss queries still tie, new insertion adds 21 instructions, and population
  costs about 0.11% more retained / 0.14% more stable (54 timing observations).

The group-backed implementation is therefore rejected as the production choice.
The embedded design removes identifiable extra bookkeeping, but the completed
screen below shows that it still does not provide an acceptable benefit.

## Further release simplification, analysis only

The parent identified a further possible simplification; it is analyzed only,
not implemented and does not change the frozen `25c6e38a…` screen. Private pool
domain markers need identify only unmaterialized FREE fragments, not claimed
backing slabs. A claimed 4 KiB slab could initialize its ordinary block header
with `group = None`; ownership remains in the resource header and slab control
identity. Its existing ordinary release path would subtract 4 KiB of pool
reservation and return it to the shared buddy allocator. Global coalescing cannot
consume still-reserved private fragments because their domain marker differs.
Free private-fragment bytes would then never increase on any slab release, so
the same 60 KiB bound follows without an extra active-release helper or dispatch.
Pool-control retirement would still drain those private free heads.

No identified authority, initialization, accounting or buddy-state invariant
requires a materialized slab to retain the private domain marker. The tradeoff
is that spare fragments are not opportunistically coalesced out of the private
pool as live slabs disappear; they stay bounded until consumed or retired. The
embedded screen failed its controls, so this further variant is not scheduled.

## Sparse entry classes inside a large map

Whole-map sparse tests are insufficient. Hash derives the refill preference from
map-wide length, then passes it to both structural-node and entry allocations.
A map with 5,000 existing entries and a 100k estimate already requests 64 KiB;
a previously unseen variable-entry size class can therefore reserve that amount
for its first slab. The 60 KiB free-fragment proof is per class and does not make
this an efficient policy for many rare classes.

A separate native characterization probe is archived at
[`growth-policy/hash_sparse_size_class.rs`](../2026-10-17-round8/growth-policy/hash_sparse_size_class.rs),
SHA-256 `9e78747f2e5d15ef904a38d7b4b9403766ddfafffbd3fbdd30ab02dff14a1508`.
Its [single native run passed](../../archive/artifacts/2026-10-17-round8/growth-policy/sparse-size-class/summary.json).
It creates 5,000 empty bounded-byte values, then
replaces five existing keys with values occupying five previously unused entry
size classes, avoiding trie splits. Four fresh maps cover retained/stable and
zero/100k estimates; the five replacements are sequential within each map.
All 20 rows confirmed the predicted reservation behavior:

| Delta across five new entry classes, either placement | No estimate | 100k estimate |
|---|---:|---:|
| Pool reservation | 20,480 B | 327,680 B |
| Allocated bytes | 21,760 B | 21,760 B |
| Retained/stable backing capacity | 0 B | 0 B |

Each class materializes one 4 KiB slab plus a 256-byte control, but the hinted
policy reserves another 60 KiB per class: 300 KiB across the five classes.
Pool reservation and allocated bytes overlap; they must not be added. Every
replacement preserves length 5,000 and its exact value. All four dispose/reclaim
drains finish with no retired resources, pool reservation or private slots.
This native raw-Store VecMemory probe measures steady-state allocation deltas,
not IC instructions, peak/transient heap, rollback, reopening or upgrades. Zero
backing growth during the replacements does not establish capacity return on
retirement. The temporary canonical test was removed after the run, with source
manifests restored exactly.

Possible policy refinements, analysis only:

- Apply map-wide demand only to its fixed structural-node class. Leave varying
  entry classes on ordinary demand allocation. This requires no new per-slot or
  per-slab counters and avoids pretending map cardinality describes every value
  size class. It still needs measured benefit for node placement.
- Ramp a class through small, medium and large batches using a stage changed
  only on fresh refill. That starts rare classes small with very little metadata,
  but the stage describes historical demand; it is not a current live-occupancy
  counter after churn or clear.
- Track live backing-slab count per class, updated only when a slab is created or
  returned, and cap the next batch by that actual demand. This avoids per-slot
  work but reintroduces persistent metadata writes on allocation/release; any
  benefit must justify that cost, including correct mixed-policy initialization.

These were acceptance considerations, not authorization to add more production
variants. The embedded screen failed its core controls, so further policy
variants are not scheduled in this round.


## Embedded result and final selection

The [embedded direct-return core companion](../../archive/artifacts/2026-10-17-round8/growth-embedded/core-summary.md)
also completed 324 core timing observations and 66 interleaved observations.
Compared within its same Wasms, the hinted policy still fails the controls:

| Work at 100k entries | Retained | Stable |
|---|---:|---:|
| Ordinary population | about +0.07% | about +0.14% |
| Point hit/miss query | exact tie | exact tie |
| Clear step, budget 1,024 | +13.16% | +6.69% |
| Directed split | +18.49% | +17.39% |
| Eight-map interleaved population, 100k total | about +2.17% | about +2.66% |
| Eight-map get32 | +83.45% | about +0.15% |

The interleaved retained query still rises from 1,916,503 to 3,515,845
instructions and needs one more MiB of backing capacity. Removing group
bookkeeping improves some regressions but does not remove the placement tradeoff.
The exact IC charge responsible is not established by these counters. Retained
memory has a fixed backing base, so extra durable capacity does not relocate
that base or transient scratch; see the IC research note for that source audit.

Both implementations are therefore rejected, and the hint API is also excluded
from production instead of leaving an ineffective tuning knob. The first
embedded snapshot (`9be1ab95…`) was source-reviewed but not benchmarked; only its
narrow direct-return successor (`25c6e38a…`) ran the IC companion. No further
implementation variant is authorized in this round. The analysis-only options
above remain research questions rather than selected follow-up changes.

The sparse-class probe's original source (`e0112dcc…`) had two boolean assertions
around `HashMap::put`, which returns `()`. Independent source review caught this
before execution. The first correction (`a6f64cc9…`) changes those two calls to
`insert`, which returns the required insertion flag through the same allocation
path. A second preflight correction replaces the nonexistent `retire` method
with `dispose` and corrects the comment about raw bounded-byte encoding, which
has no length prefix. Neither preflight failure executed a test. The final
source SHA-256 is recorded above. This diagnostic does not change or reopen the
rejected production decision.
