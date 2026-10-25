# Packed region B-tree: actual16 screen, 2026-10-19

The combined experiment cuts complete observer instructions by **20.7494%** from
slab prototype 655, but still costs **51.5801% more** than the selected persistent RRT.
It remains unselected. All workload, callback, publication and collector-policy
checks passed; this is useful improvement evidence, not a main-runtime adoption.

Frozen source `b59109b68bef08c685638f78da3e7cfb5a64b41b` combines the 655 slab
region with descriptor-hit batching, one trusted local-index mutation loan,
degree-eight B-tree pages, and resumable initialized-prefix tracing. Values keep
separate slots and the exact Foreign bridge. Seven definitions, offered work,
Reactor limits and internal Wire protocol are unchanged. No old-layout reader is
present. This comparison attributes the result to the combination.

| Complete result | Selected Store | Slabs 655 | B-tree/access |
| --- | ---: | ---: | ---: |
| Observer instructions | 534,809,567,869 | 1,022,912,955,277 | 810,664,935,358 |
| Ordinary / observer rounds | 86 / 86 | 153 / 153 | 139 / 143 |
| Ordinary deliveries per simulated second | 3,488.37 | 1,960.78 | 2,158.27 |
| Ordinary p50 /p95 /max latency, seconds | 32.4 / 44.4 / 47.4 | 39 / 72 / 76.8 | 37.2 / 60 / 61.8 |
| Ordinary logical Wasm growth, bytes | 594,542,592 | 1,137,704,960 | 1,041,235,968 |

The selected row includes its separately measured one-round publication tail;
both experimental tails are zero. Latency measures admission to completion.
B-tree observer placement differs: 143 rounds, 2,997 batches and 37.8/60/62.4s
latency versus ordinary 139 rounds, 2,994 batches and 37.2/60/61.8s.128 common
round rows differ. Do not imply the instruction observation and ordinary timing
came from identical execution placement.

Each arm completes 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint deliveries, 27,600 blocks and 360,000 frames, with no traps.
The host validates 1,024 sampled canonical blocks and all 16 certified tips1724.
The unchanged load is 1,000 roots/s globally for 30 arrivals of 600ms, batch 1024,
500M instruction turns, concurrency 4096, 40 callback units and 1.9MB batches.
Maintenance uses ordinary 600ms rounds; no host-forced collection is appended.

Observer final stats are 147,104 allocated/not-fully-swept objects,
21,561,168 payload bytes and 2,162,846 reserved object slots; ordinary reports
147,116 / 21,568,176 / 2,162,868. These differ across arms; no exact allocation or layout
equivalence is claimed. Observer logical Wasm growth is1,039,138,816 bytes.
All 112 regions are Idle with `needs_collection=false`; 48 unused engine regions
retain subthreshold bootstrap debt,136,704 allocation-traffic bytes / 576 objects.
There are 128 completed cycles. Payload excludes headers, trace/catalog storage,
foreign lists and slab slack; reserved slots remain until anchor retirement.
Management memory inspection runs after both measured intervals. No complete
Store-retirement backlog or forced-all-garbage-zero assertion is made.

The canonical build passed in 348.43s with 583 unchanged source inputs and a fresh
native interface. Focused native checks passed 25 tests: 2 compiler, 17 Store and 6
collection cases, including owning values, foreign multiplicity, prefix count
rejection, interrupted budget-one tracing/reopen and initialized inactive bytes.
Independent artifact/source and actual16 counter reviews passed. Exact commands,
artifact/raw hashes and compact review references are in
[the comparison receipt](qualification/typed-region-btree-heavy16-2026-10-19/comparison.json).
This does not qualify FORMAT2 plus Prefix for actual IC KEEP/rollback.

One loan removes repeated dispatch/admission/control operations; repeated access
to the same tracked 64KiB region in one execution does not repay first-access or
dirty charges. Packing reduces separate nodes and traversal operations, but this
run does not isolate tracking-region savings. In-place edits still clear unused
page tails, fixed slots still have176-byte object headers, and dynamic generation,
liveness and extent checks remain. Allocation descriptor lookup is batched;
ordinary typed reads already omit descriptor/type-hash lookup. GC changes alone
do not explain or close the remaining gap. The next representation hypothesis is
compact direct typed access and metadata, not a collection-threshold adjustment.
