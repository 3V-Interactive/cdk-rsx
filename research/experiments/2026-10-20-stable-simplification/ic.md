# Stable instruction cost: independent IC and lifecycle review

Selected main `2718742cd50e5e5ee940e5bc4bbf55438b95c82f`, canonical Wasm
`b230329b62bbe742f5362a390f09ccb228d09a46ab40ab5ee795d23fc7f8e0fa`, passes
independent raw, artifact and lifecycle review. Complete Heavy16 uses
**745,060,274,341 instructions / 123 rounds**, **34.234767% below** the round-start
stable control and **7.077967×** the qualified retained control. The remaining
gap is substantial; stable/retained parity is not established.

This reviewer performed read-only source/artifact analysis and report edits:
no builds, new PocketIC instances, shared-server operations or neighboring-IC
repository edits. Detailed lane packets remain linked from the
[integrated report](integrated.md); these findings do not replace their exact pins.

## Selected artifact and evidence scope

The [build manifest](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/selected/build/manifest.json),
[complete audit](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/selected/heavy16/heavy16-audit.json)
and [completed raw trace index](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/selected/heavy16/memory-trace/1000load-1024batch/completed/index.json)
independently rehash: **593 archived source inputs, all 18 outputs and 49,515
raw rows**. Raw/gzip hashes, complete/per-function sums, every heap page-fee
equation, public Wire, exact work, drained queues and retry-byte checks agree.
The result SHA-256 is
`f91c8206d8b2fbc14ffb2e0be4da1612b983438a5e2a4dd3047597bead0237ef`.

All runs perform 18,000 root plus 1,200 child workflows, 594,000 visits,
202,800 attempts, 180,000 endpoint messages, 360,000 frames, 27,600 blocks and
1,024 canonical typed block checks across seven unchanged graphs. Selected has
zero traps, rejections or reoffers. Complete totals include ordinary certified
publication/maintenance and discard observer queries; aborted DTS attempts and
scheduler-only accounting are absent.

Selected heap page fees are **49,298,000,000**; grown fleet heap/stable capacity
is **269,484,032 / 288,620,544 bytes**, and admission-to-completion latency
p50/p95/maximum is **53.4/67.2/69.6s**. Capacity is not live allocation or RSS.
The 1,146 whole Reactor turns include Store finalization: p50 501,254,117,
p95 503,942,949, maximum **506,101,725**; 1,130 exceed the unchanged soft 500M
budget. Receive has 3,900 messages, p95 61,446,190 and maximum 120,149,450.
These results do not establish a hard 500M message cap.

All [five same-artifact lifecycle checks](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/selected/lifecycle/result.json)
pass, including pending KEEP rejection without state loss, original wait
continuation, drained KEEP and fresh work. The executed script hash matches the
reviewed harness. The [SDK native log](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/selected/sdk-native.log)
contains **142 passed tests/docs across 22 cohorts, zero failed or ignored**.
The non-helper RRts source previously passed 182 native tests plus five docs;
selected archive comparison against A differs in exactly three intended files:
Record construction and the two SDK regression-test files. The full selected
application workload/lifecycle covers its nonempty records again. The new
zero-size Record branch has native/source proof, not a new actual-IC endpoint.

The retained [regression audit](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/retained-heavy16/heavy16-audit.json)
at `c5750e15` / Wasm `5d5fb059` independently rehashes 44,272 rows, 660 archived
inputs and 18 outputs; [lifecycle5](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/retained-lifecycle/result.json)
also passes. Its **105,264,735,031 / 49 rounds** is only **2,922,836
(0.00277673%)** above original retained `42b8da18` / 105,261,812,195, with
unchanged heap fees, capacity, latency and function counts. This is the qualified
frozen shared-SDK control, not a retained rebuild after every stable-only change.

## Matched selection history

Every row below independently passes its raw totals, source/output, exact-work
and Wire checks. Whole-source results include prerequisites; isolated savings
cannot be added. Round-start stable `839eeb49` costs 1,132,909,046,630 / 179;
its qualification and original retained comparison are in the
[prior integrated report](../2026-10-20-store-next/integrated.md).

| Candidate / Wasm prefix | Complete instructions | Rounds | Audit |
| --- | ---: | ---: | --- |
| Full-zero encoding, rejected `331f2b22` | 1,180,223,946,503 | 190 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/records-workspace-heavy16/heavy16-audit.json) |
| Prefix-zero encoding `dc354eb3` | 1,117,589,940,842 | 177 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/workspace-prefix-heavy16/heavy16-audit.json) |
| Identity + projections `3329c4b9` | 988,557,099,288 | 162 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/identity/heavy16/heavy16-audit.json) |
| Queue `17c37256` | 1,127,003,694,396 | 179 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/queue/heavy16/heavy16-audit.json) |
| Bytes + prerequisites `77ec1b8c` | 1,069,865,439,113 | 176 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes/heavy16/heavy16-audit.json) |
| Packed bytes, rejected `6a0c5016` | 1,074,480,392,112 | 168 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes-compact/heavy16/heavy16-audit.json) |
| Combined + frame buffer `0f7f0d31` | 887,044,844,143 | 145 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/combined-cache-heavy16/heavy16-audit.json) |
| Combined + boxed caches `7fafad8f` | 811,102,442,569 | 136 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/carrier-layout/heavy16/heavy16-audit.json) |
| Combined + Arena prefix `0e09b0a5` | 857,787,771,991 | 138 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/arena-prefix/heavy16/heavy16-audit.json) |
| Combined + node vector `0d301fad` | 857,395,964,473 | 149 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/nodes/heavy16/heavy16-audit.json) |
| Box + Arena control `83a9b616` | 782,170,673,574 | 126 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/combined/heavy16/heavy16-audit.json) |
| Box + Arena + nodes `4c991a43` | 765,351,838,091 | 120 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/nodes-combined/heavy16/heavy16-audit.json) |
| Receive batching `949bc8a1` | 761,359,564,380 | 127 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/receive-batch/heavy16/heavy16-audit.json) |
| Node edit helper alone `3283e9e7` | 779,845,643,055 | 128 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/node-only/heavy16/heavy16-audit.json) |
| Final A `34391bb9` | 745,060,274,341 | 123 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/final/heavy16/heavy16-audit.json) |
| Worktree B, historical `020e46fb` | 741,332,147,099 | 123 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/heavy16/heavy16-audit.json) |
| Main B, historical `b90a4111` | 745,986,739,892 | 122 | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/promoted/heavy16/heavy16-audit.json) |
| Selected main, empty-owner fix `b230329b` | **745,060,274,341** | **123** | [raw](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/selected/heavy16/heavy16-audit.json) |

Full-zero encoding regresses despite 711.76M fewer heap-fee instructions.
Packed bytes save 53,149,696 stable bytes but regress **4,614,952,999
(0.431358%)** against wide bytes; reject that candidate, retaining its separate
zero-element-size constructor assertion. Queue saves 0.5213% complete cost while
Reactor-turn cost is essentially unchanged. These results support measuring
complete net cost, including scratch and metadata.

On exact `c5750e15`, boxed caches save **8.561281%**, Arena prefix **3.298263%**
and node vectors **3.342433%** separately. On the combined Box/Arena control,
nodes save **2.150277%** and receive batching **2.660686%** separately.
Changed callback table labels are mapped when comparing function costs; they
are not treated as added/removed work. Node-only's isolated 0.297254% saving
was retained for combination because instruction reduction is the objective.

B's helper saves **0.500379%** against A in its worktree, but main B costs
**0.124348% more than A**. All 594 normalized archived inputs, compiler,
target/flags/profiles/features and packager hash match between the B builds;
absolute build roots and raw/final Wasm bytes differ. The cause was not isolated.
The helper is removed from selected main. Selected fixes empty records and
reproduces A's exact complete/function totals, work, capacities and latency.
Neither historical B result is assigned to the selected binary.

## Ownership, codecs and the empty-owner correction

| Mechanism reviewed | Required and preserved boundary |
| --- | --- |
| Typed snapshots and owner identities | Block identity reads/retains nothing. Optional owners and Data/Error variant tags remain distinct. Transient aliases preserve existing owner lifetimes; actual durable sharing adds one edge. Guards end before displaced owners retire, including unpublished temporary owners. |
| Queue windows and encoded moves | Windows obey initialized prefix/wrap and byte/item bounds under an uninterrupted provider shared loan. Accepted owners leave the queue before exclusive retirement; refill revalidates. No stale per-iterator payload cache. Overlap copies use the correct direction. |
| Saved bytes and requests | Materialization retains fresh generation/extent checks and one typed cache. Exact saved key/attempt/body/route/expiry is reused. Private prepared aliases are consumed synchronously; public/native async tickets materialize owned DTOs. Rejected extra shares and acknowledgements retire exactly their own edge. |
| Field tokens and module buffer | Compile-derived codec/native field offsets preserve types and privacy. Every module access acquires its original native loan first. First buffered access decodes whole T; collection row projections decode selected fields. Dirty module publication occurs once at frame end. |
| Buffer lifetime | Boxed entries survive table growth. Removal proves no cached borrow, invalidates before free/reuse, and consumes current dirty T for retirement/conversion. Pending owners retire before remaining dirty entries flush. Queries stay clean; ordinary Err still finalizes. No populated cache survives frame/await/restore/KEEP. |
| Boxed cold carriers | OnceCell<Box<T>> changes transient size, not stable codec/edge/lifetime. Actual Node native size falls to 576 bytes from 1,440–1,608 while its then-encoded width remains 432. Added Box allocation and heap fees are included. |
| Prefix initialization | MaybeUninit backing is bounded; write_bytes initializes exactly the used prefix before forming a slice. No array/tail reference or assume_init is formed. Header/generation/extent checks and raw read spans remain. |

Late review found `Record::new` allocated `T::SIZE`; zero returned Block::NULL.
Independent `Record<()>` modules then collided at `(Block, TypeId)` despite
distinct native module loans. The lane preserved a pre-fix Borrowed failure.
Source `1388fb32`, selected as `9d8ce45f`, fixes only construction: allocate
`max(SIZE,1)` and initialize `[0]` for `SIZE == 0`, using ordinary bytes otherwise.
Codec width remains 0 for (); each actual owner now has a unique generation-bearing
allocation. Cell already had the same minimum-allocation invariant and is
production-unchanged. There is no legacy NULL-owner reader or upgrade adapter.

The [empty-owner report](empty-owners.md) scopes native tests for independent
concurrent writers, same-owner exclusion, old Drop/into_value while another
module is read-held, real conversion/stale references, generation-changing
reuse, zero padding, fresh frame/open and balanced frees. This reviewer checked
the fix and assertions; root authorized no new empty-owner Wasm fixture.
Earlier workload/rollback receipts retain their nonempty-contract scope.

Receive review also checks the concrete platform meter includes target_family
wasm, hence wasm64. The earlier WIP wasm32-only branch was corrected before
candidate freeze. The [actual budget gate](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/receive-batch/budget-ic/result.json)
independently rehashes the saved real Rust DTO helper, runner and all 18 request/
reply pairs. Budget 1 admits 0 twice; 500M admits 1,024; 20M stops at 112, then 13
exact decoded-suffix retries reach 1,024. An older retry clamps ack to 1 without
readmission. Heavy16 receive maxima alone could not qualify this branch.

## Recovery qualification

The frame-buffer SDK's earlier [verification receipt](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/cache-gates/verification.json)
independently rehashes twelve artifact manifests, 3,864 source/output references
(476 unique files), executed runners and migration traces at probe 2515d239;
shared SDK source matches `c5750e15`. SDK 3, root 4, stable 10k 7 and million-row
conversion 1 checks pass.
Million conversion uses 3,198,604,082 bracketed / 3,219,517,694 complete instructions
in two default install slices, preserving the 331,643,072-byte frontier and KEEP.
It samples nine keys plus counts/carriers; million-row rollback is not claimed.

A fresh small-only [digest run](/srv/shared/code/icrustmem/rrt/tmp/stable-round3/cache-gates/rollback-digests/result.json)
checks eight complete stable before/after hashes for queries, forgotten guards,
late retirement and V1/V2 KEEP, alongside native attachment/counter state and
fresh writes. The client exposes no retained-heap dump: these are not full heap
digests. The first failure is preserved; corrected runner expectations require
the exact earlier Context.finish Borrowed/Stable trap, without a fallback.
These frozen probe contracts and the selected Fourcans lifecycle are separate.

The [IC upgrade specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
preserves stable memory, preserves Wasm memory with KEEP and rolls back trapped
pre/post-upgrades atomically; other Wasm state is recreated. Frozen codec/layout
authority, no-loans boundaries and native retained anchors remain necessary.
General pending asynchronous upgrade or heap independence is not qualified.

## Cost model and remaining opportunity

Read-only IC checkout ee8086a9773725fd1058832a9400297cf0990112 contains local
heap tracing; it explains source behavior, not the recovered build revision of
the measured server. All twelve [source pins](../2026-10-20-stable-runtime/ic-source-pins.json)
rehash. The server is pinned PocketIC 16.1.0 SHA256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`,
client 0.16.1/core 6.1.0. The prior [cost model](../2026-10-20-stable-runtime/ic-costs.md)
separates source explanation from binary calibration.

Nonempty stable read/write pays 20+n per call. Native heap/stable access and first
dirty fees use 64 KiB regions; stable first-read bookkeeping uses 4 KiB pages.
An untouched whole source range can use the direct first-read helper; a separate
header read can make an overlapping payload map the source, losing an 80k region
advantage while saving only 36 explicit instructions for a 16-byte header call.
The pinned [replacement source](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L613)
checks the whole range. Scratch initialization/copies and heap fees remain real.

For each canister i, charge every final stable 64 KiB region access+dirty on every
finished Reactor turn: `sum_i N_i * ceil(C_i / 65536) * 160000`. Stable capacity cannot
shrink inside these ordinary workloads. The deliberately loose bound gives:

| Artifact | Reactor-turn instructions | Measured heap fees | Stable fee ceiling | Remainder lower bound |
| --- | ---: | ---: | ---: | ---: |
| Starting stable | 896,505,471,832 | 4,723,680,000 | 89,035,840,000 | 802,745,951,832 (89.54%) |
| Selected main | 570,995,221,979 | 3,580,400,000 | 50,471,840,000 | 516,942,981,979 (90.53%) |

That remainder is outside these native mapping/dirty fee classes, not pure
computation: API 20+n, copies, allocation/zeroing, codecs and algorithms remain.
The old [64-workflow profile](profile.md) partitions 52 captured turns exactly,
with zero drops and all fifteen traffic counters matching control, but increases
its own turn cost 24.8382%. Added clock charges alone explain 391.012M of 643.509M
under the calibrated model; other observer work remains. Inclusive method spans
overlap; no old category percentage is transferred to selected Heavy16.

An unmeasured next opportunity is an operation-scoped validated block/span view,
with narrower Map key/value planes; see [exact current geometry](next-layout.md).
Current Arena high-offset reads can recopy the allocation prefix. An Arena-private
read view can validate once only while one uninterrupted actual provider shared
loan excludes mutation/free/resize, then check each subspan. A mutable view needs
an actual owner/allocation loan and must forbid allocator invalidation until drop.
ContextLoan, copied Block and frame epoch do not pin allocations. Preserve fused
first validation/window reads; splitting header/payload can lose the bypass above.
This is not a generic unchecked Storage API, frame-wide validation cache, durable
heap substitute or performance forecast. No further experiment is claimed.
