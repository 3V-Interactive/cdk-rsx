# IC cost-model review

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed the initial [proposal](../whitepaper.md) and
[trace contract](../trace-spec.md). The proposed heap model and fixed-trace
comparison are sound as research assumptions. The small simulator now passes
independent accounting and replay checks below. This is not a production
allocator, lifecycle qualification or measured IC speedup.

The source and actual calibration basis remains the
[pinned IC/PocketIC review](../../page-profiling/README.md): PocketIC 16.0
(`fc21803c`) and 16.1 use the checked production tracker policy. There is no new
replica research or runtime experiment in this review.

## Required accounting boundaries

| Subject | Required interpretation |
| --- | --- |
| Address geometry | Use absolute byte addresses, including heap base, headers and alignment padding. The region is `address // 65536`, not an arena-relative segment number. Canisters have independent address spaces. |
| Sets and price | Maintain separate 4 KiB and 64 KiB read, accessed and dirty sets. Accessed is read/write union; writes imply access. Heap projection is `80000 * (A64 + D64)` per physical execution. First read after a write adds a read event, not another access fee. |
| Shared metadata | Payload, object headers, region controls and directory accesses share one heap set. Separately reported metadata sets overlap with payload sets and cannot be priced and added independently. |
| Execution reset | A new update, self-call, timer entry, reply/reject callback or cleanup resets tracking. A workflow step, ordinary function, future poll or DTS continuation does not. One contiguous `begin`/`end` must represent the entire physical execution, including its slices. |
| Setup | Unmeasured setup still occupies memory and establishes live objects/metadata. The next measured execution starts with cold tracking sets despite those bytes already existing. |
| Reuse | Freeing or reallocating an address does not clear its seen bits during the same execution. A different logical object at that address shares the already paid transition. |
| Committed coverage | The first model contains successful replicated executions only. Queries and failed attempts require distinct semantics; do not interpret them as ordinary committed executions. Simulation does not establish rollback or upgrade safety. |

These are logical access events and a pinned surcharge projection. Ordinary Wasm
instructions, allocator/search work, API copying, reference counting, cycle
pricing and scheduler dirty-copy allowances are additional costs. The observed
identical-address `memory.copy` counterexample also applies: a logical source
read plus destination write can overestimate real dirty charging. A simulated
page-charge improvement is not a measured Counter0 or throughput improvement.

Stable memory is explicitly outside this first simulator. If introduced later,
it needs its own address space and helper-aware model: a read whose requested
4 KiB pages are all unaccessed, **neither read nor written**, can bypass native
stable mapping charges. Its heap destination remains tracked. Applying the heap
formula to logical stable reads would be incorrect.

## Initialization and allocator work

Allocation size is not itself a write range. Newly grown Wasm memory is already
zero-filled; reserving or exposing it does not imply an application write to
every byte. A model may assume that constructing each logical object writes its
entire payload, but that must be an explicit common assumption, with initialized
bytes reported separately. The generator and placement engine must not both add
the same initialization. Zero-length operations remain empty.

Count the chosen physical algorithm's accesses on every measured allocation,
free and reuse: object-header fields, local occupancy/free controls, directory
lookup/update, and newly initialized metadata entries. A 16-byte header and
64-byte control are proposed geometry, not measurements of current Store.
Touching the first directory row is not a free operation, but it also does not
imply writing an entire reserved directory. Conversely, a policy that eagerly
clears or rebuilds a whole table must charge that range. Keep initial population,
later growth and repeated updates distinct.

The reviewed implementation now models bounded, linearly probed group and
capacity-bin tables, segment descriptors, available-list neighbor updates,
free-slot header reads and empty-segment reuse. These replaced initially implicit
Python bookkeeping. A shared 64 KiB directory is reserved but initialized only
in the rows used. The Python containers represent this proposed physical
algorithm; they do not establish its Wasm instruction cost or memory safety.

The `shared-packed` and `cohort-packed` pair uses the same 4/16 KiB subslabs and
64-byte backing control within aligned 64 KiB backings. Fifteen 4 KiB units fit
after that control; subslab starts themselves are not absolute 4 KiB boundaries.
Backing selection groups without the size-class stride, explicitly reads each
candidate's control, and records fit probes. Detaching a backing changes the
neighbor controls and head. Reassignment occurs only after all its subslabs are
empty. The scan has modeled memory traffic, not a proven constant CPU cost.

An explicit copy reads the source and writes the destination. Freeing need not
read or scrub every payload byte unless the modeled algorithm or trace actually
does so. Returning a region to a free pool does not shrink Wasm memory: retained
high-water capacity and reusable/free capacity need separate reporting.

## Comparing policies

All policies must replay identical logical objects, byte ranges, semantic work,
canisters and physical execution boundaries, with the same final live objects.
Keep an immutable trace or trace digest and identical seeds. Layout may change
addresses and its own physical bookkeeping, not when the workload runs or when a
retained message is freed. Work counters must not silently stand in for memory
operations. Workload-owned queue/index/resource controls and placement-owned
allocation metadata need distinct ownership to avoid omission or duplication.

The simulator's category rows are **overlapping per-category page-use unions**,
not the artifact profiler's exclusive first-owner attribution. The aggregate
heap projection uses the joint union once. Summing category projections would
double-count shared regions. Logical final-state hashes check modeled object
identity, extent and write/copy history; they are not an independent execution of
the application's business logic.

Absolute alignment, affinity packing and metadata reduction should be compared
separately. Report per-execution tails and memory high-water alongside aggregate
page projections. Budget-feedback runs require explicit assumed non-page costs
and belong in a separate sensitivity study. Neither fixed-trace savings nor a
simulated increase in steps per budget qualifies production fairness, deadlines,
workflow behavior, memory safety or KEEP.

## Independent reproduction

Ran the standard-library suite with bytecode writes disabled:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s research/memory-layout/sim -p 'test_*.py'
```

All 33 tests passed: 19 model tests and 14 workload tests. Source hashes were
unchanged across the run. Additional in-memory checks passed:

- 400 randomized read/write intervals, with page sets independently calculated
  by enumerating byte addresses at both granularities.
- A two-region read plus overlapping metadata read/write: joint `A64=2`,
  `D64=1`, projection 240,000, while category accessed counts sum to three.
  A new callback starts fresh sets.
- Six-policy replay of one 3,104-event trace: two canisters, eight workflows,
  seed 17, 78 measured executions, eight completions, 56 steps and 32 frames.
  Trace, work and modeled final state match for every policy; changing the common
  initialization setting to `none` preserves those identities.
- Both packed policies with 63 objects of 2,000 bytes: three backings, 15 fit
  probes, middle-backing removal touching both neighbors, no movement of live
  objects, and empty-backing reassignment without growth. Reserved capacity stays
  262,144 bytes including the directory.

The direct replay used `DEFAULTS` overridden with `canisters=2`, `workflows=8`,
`active_limit=3`, `admit_batch=2`, `steps_per_turn=8`, `reducer_records=32`,
`shards=2`. Trace digest:
`2c8735df03d146f79771161cbce762a5bc98288ebe340e57c1002c57c1c34f93`;
modeled final-state digest:
`2c44a20fc3f098a2ad8f96216cbdd0861b100ea508b7483707b7987b73bd2165`.

| Reviewed source | SHA-256 |
| --- | --- |
| `sim/model.py` | `e2792728fe9ed0e895f456f41406a93620e8da7409f08fc19a5c5302e160bcdc` |
| `sim/policies.py` | `66accb52f45e41ea0dfe1653da1866d9d3ef42dfd49094fc281f63f7c7e7a642` |
| `sim/run.py` | `bcfec2220d31b6810df6c48e3999c60bc01d64d6cf528cab94ce71524dc6a3be` |
| `sim/test_model.py` | `e3c9c016ea1651639e9ebabbc23397cf1d6a7ee3f3159aa66325cb6f48550dda` |
| `sim/test_workloads.py` | `7f3fafe60ca72ef1cdc0fa884b4f90355eac7e6ed01cdee07fa1717bfa9f2735` |
| `sim/workloads.py` | `f937d8921dd39df001640b2209714e36303ecd35db248e28c3b7021381970952` |

The full 33-test suite also passed on this final source, unchanged before/after.
The earlier arithmetic/packed stress checks used model `faceb453e`; the final
revision adds memory-reporting fields without changing placement or touch paths.

## Frozen result review

Independently checked all 88 rows in [core](../results/core.json),
[adverse](../results/adverse.json) and [offset](../results/offsets.json) results:
joint page-charge arithmetic, phase sums, per-canister memory totals and policy
trace/work/final-state equality. Replayed the following five seed-1 rows directly
from their saved configurations and compared **every replay output field** to
the stored result. During those replays, an independent boundary walker recounted
the page unions and raw metadata byte/range counters for all 2,104 measured
executions. Source and result bytes stayed unchanged.

| Synthetic scenario | Policy | A64 | D64 | Projected surcharge | Reserved bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| mixed-batched | dense | 1,436 | 1,375 | 224,880,000 | 2,621,440 |
| mixed-batched | shared-packed | 1,538 | 1,204 | 219,360,000 | 2,097,152 |
| mixed-batched | cohort-packed | 1,471 | 1,277 | 219,840,000 | 2,883,584 |
| reducer-uniform | dense | 1,070 | 1,010 | 166,400,000 | 5,373,952 |
| reducer-uniform | cohort-packed | 1,331 | 1,045 | 190,080,000 | 6,160,384 |

This does not support a universal affinity advantage. On this mixed trace the
cohort-packed pair has fewer accessed regions but more dirty regions, a slightly
higher projection and 37.5% more reserved memory than shared-packed. The same
cohort policy is worse than dense for the reducer trace. Absolute alignment,
small-subslab packing and cohort partitioning are distinct hypotheses. Reading
fewer regions alone is not the surcharge objective.

| Frozen result | SHA-256 |
| --- | --- |
| `results/core.json` | `8c134d5a6674b2e8c49b107d16907afac5850857ebf58e2c171d98db06c02e1c` |
| `results/adverse.json` | `1baa52ce99eb3ce759284330f76fb9c385cd880ccb3d56f934230576d615f535` |
| `results/offsets.json` | `93801c07f0d2d9af0c5553a78cbc2f19641dda023da9094219c59d8d766a1dda` |

No IC-accounting blocker remains within the stated heap-only, successful-entry,
fixed-trace scope. The model omits actual allocator instruction costs, retained
ownership checks and reclamation work, uses one proposed allocator for scratch
and retained objects, and cannot establish production address placement or
throughput. No Cargo, PocketIC, production edits or commits are part of this
review.
