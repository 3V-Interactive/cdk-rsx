# Compact metadata with shared small segments and dense tree pools

This study compares three geometries in one new allocator kernel. `dense`,
`segmented` and `hybrid` all pay the same compact allocator metadata and preserve
the same retained/transient arena boundary. Dense uses full size-class slabs;
segmented uses shared small size-class segments; hybrid selects dense tree-node
pools and shared small segments for other allocations. Each comparison receives
one identical logical trace, including its physical execution boundaries.

These are synthetic heap access/dirty region charges, not total instructions,
IC throughput, latency or production allocator qualification. The controls
isolate geometry under the new common kernel. They do not measure a new benefit
from compact metadata, and changes from historical results also include hard
arena separation and the revised allocator representation.

The ledger's 2/4 GiB labels refer to **nominal occupied node/value slot capacity**
before allocator segment slack, metadata and arena padding. The evidence also
reports logical payload bytes and the realized per-policy memory. Bulk initial
population is represented symbolically, without allocating millions of Python
objects. Its setup execution is unmeasured; that excludes construction charges
and does not imply that the represented population or its metadata is free to
create. Measured growth and split work remains explicit.

The runtime overlay is a synthetic ingress/turn/reply sequence around the same
ledger work. It exercises retained workflow records and transient buffers; it
is not an exact RRT workload. Batch sizes are fixed work per physical call and
do not predict how much work a real instruction-budget scheduler would admit.

## Qualification matrix

The main comparison uses all three controls in each case, without a weighted
score across workload families:

| Stage | Matched cases | Purpose |
| --- | ---: | --- |
| Current RRT-shaped traces | 10 | Workflow-only, transport and mixed at offsets 0/4/60 KiB; another mixed key seed at 4 KiB. |
| Ledger reads/updates | 11 | 2/4 GiB × uniform/hot × batch 1/32 at 4 KiB; two extra offsets for 2 GiB uniform batch 32; a second 4 GiB hot key seed. |
| Ledger growth | 2 | Explicit inserts/splits and delete/refill work with fixed useful work across controls. |
| Ledger with runtime overlay | 2 | 2/4 GiB uniform batch 32, with distinct physical ingress, turn and reply entries. |

The completed main packet has 25 matched cases and 75 replays. A six-replay
smoke packet checks both family integrations before that matrix. Results are
reported per case, with mean/p50/p95/max access64, dirty64 and page charge,
including phase-specific distributions and sample counts. A smaller p95 sample
is not a latency confidence interval.

The default populated business maps realize these capacities before policy
segment slack and metadata. Node/value payload excludes headers and controls.

| Nominal target | Occupied slots | Node/value payload | Business objects | Map heights: balances / allowances / reservations |
| --- | ---: | ---: | ---: | --- |
| 2 GiB | 2,147,483,392 B | 1,290,670,528 B | 8,755,190 | 3 / 3 / 3 |
| 4 GiB | 4,294,967,040 B | 2,581,337,536 B | 17,510,457 | 4 / 3 / 3 |

The growth cases use full initial leaf and branch occupancy, 256 ledger commits
and 64 inserted reservation keys. Both actually split one leaf and one nonroot
internal branch. The churn case also deletes all 64 inserted values; it does
not claim node merging, since that operation is outside this generator.

## Results

All 81 replays passed logical equivalence and independent expected-work checks,
with source hashes unchanged. Evidence is [qualification.json](qualification.json),
[qualification.csv](qualification.csv), [smoke.json](smoke.json),
[smoke.csv](smoke.csv) and [verification.json](verification.json). The main packet
took about 72 seconds of Python experiment time. The source suite passed 60 tests;
the [independent IC review](ic-review.md) checked all packet arithmetic and matched
twelve independent physical-touch replays to their recorded rows.

Values below are **millions of modeled page-charge instructions** for complete
matched traces. They exclude initial construction. No universal winner follows
from these cases.

| RRT-shaped trace, seed 1, 4 KiB offset | Dense | Segmented | Hybrid | Reserved MiB: dense / segmented / hybrid |
| --- | ---: | ---: | ---: | --- |
| Workflow transitions | 156.16 | 45.76 | 45.76 | 0.4063 / 0.1328 / 0.1328 |
| Transport/ACKs | 181.44 | 76.32 | 76.32 | 1.3594 / 0.5156 / 0.5156 |
| Mixed workflow/reducer | 157.68 | 85.44 | 87.68 | 2.3594 / 1.5469 / 1.6719 |
| Small mixed smoke: 8 workflows, 32 records/canister | 22.40 | 6.72 | 12.00 | 0.6797 / 0.1563 / 0.2813 |

The small smoke is an adverse result for mandatory dense tree geometry. It is
preserved in the packet. Pure workflow and transport traces have no populated
tree, so hybrid and segmented agree. A dense tree declaration adds reserved
capacity and accesses for the small mixed map.

The standalone ledger cases all perform 256 commits per canister at a 4 KiB
offset. Batch 1 has 256 physical executions; batch 32 has eight. Batching changes
the workload's execution boundaries and is never credited as a placement gain.

| Ledger slots | Keys | Commits/call | Dense | Segmented | Hybrid |
| --- | --- | ---: | ---: | ---: | ---: |
| 2 GiB | Uniform | 1 | 273.68 | 235.12 | 253.20 |
| 2 GiB | Uniform | 32 | 119.68 | 118.56 | 119.04 |
| 2 GiB | Hot | 1 | 226.48 | 191.76 | 211.60 |
| 2 GiB | Hot | 32 | 48.32 | 51.20 | 50.00 |
| 4 GiB | Uniform | 1 | 277.44 | 238.80 | 256.96 |
| 4 GiB | Uniform | 32 | 126.40 | 126.80 | 125.76 |
| 4 GiB | Hot | 1 | 231.76 | 209.68 | 215.12 |
| 4 GiB | Hot | 32 | 64.88 | 66.72 | 65.92 |

The 4 GiB hot batch-32 seed-7 control changes that last ranking:
69.04 / 68.48 / 69.20M for dense / segmented / hybrid. Eight executions per
batch-32 trace make p95 equal to the maximum; these are small fixed samples.

| Additional 4 KiB-offset case | Dense | Segmented | Hybrid |
| --- | ---: | ---: | ---: |
| 4 GiB growth, uniform, full initial nodes | 94.48 | 95.20 | 94.56 |
| 4 GiB delete/refill, hot, full initial nodes | 58.08 | 57.52 | 57.84 |
| 2 GiB uniform ledger with runtime overlay | 147.20 | 140.32 | 141.44 |
| 4 GiB uniform ledger with runtime overlay | 153.92 | 149.20 | 148.16 |

Hybrid improves the 4 GiB uniform standalone and overlay traces. Segmented wins
several other cases; all-dense wins the seed-1 hot batched traces and the growth
case. The overlay includes eight ingress entries, eight business turns and eight
reply callbacks. Its additional work is present under every policy.

### Offsets and memory

| Mixed trace offset, seed 1 | Dense | Segmented | Hybrid |
| --- | ---: | ---: | ---: |
| 0 | 157.68 | 91.36 | 87.68 |
| 4 KiB | 157.68 | 85.44 | 87.68 |
| 60 KiB | 186.48 | 122.56 | 123.20 |

The offset reverses hybrid versus segmented. At 4 KiB their mixed maxima are
1.04M and 0.96M respectively. At 60 KiB hybrid has lower p95 (0.88M versus
0.96M), but higher maximum (1.20M versus 1.12M). Both tails and total matter.
For 2 GiB uniform batch 32, segmented/hybrid totals are 118.96/119.04M at offset
zero and 119.12/119.04M at 60 KiB, another small ranking reversal.

The following memory breakdown is for the 4 GiB uniform batch-32 case. Values
are MiB. All policies have 4,096 MiB of occupied slots and the same 1,367.056 MiB
of power-of-two class slack. The latter is not segment geometry waste.

| Policy | Data reserved | Metadata reserved | Total reserved | Alignment padding | Absolute Wasm logical size |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dense | 4096.125 | 2.020 | 4098.145 | 30.043 | 4384.188 |
| Segmented | 4096.008 | 29.914 | 4125.922 | 0.004 | 4381.938 |
| Hybrid | 4096.055 | 29.375 | 4125.430 | 2.711 | 4384.188 |

Dense reserves about 27.29 MiB less than hybrid, chiefly through fewer compact
descriptor rows (65,538 versus 960,315). Its interleaved metadata/data alignment
padding offsets that reservation saving: dense and hybrid reach the same rounded
Wasm logical size here. Segmented reaches a slightly smaller absolute size
despite reserving more metadata. The absolute size also includes the common
protected address prefix and gaps; it is not an observed resident-RAM measure.

The results support shared small segments as a competitive runtime control and
dense tree geometry as a selective declaration. Dense value-pool profiles and
small-first tree growth remain unmeasured follow-ups. This matrix does not select
them or a universal default.

## Runner guarantees and evidence

[../sim/run.py](../sim/run.py) provides the general family runner.
`run_compare.py` supplies the focused cases above. For every successful group,
the runner checks the full trace, logical final state, event totals and all
logical work counters across policies. It separately checks the generator's
independent expected work. Replay rejections remain explicit failed rows and
receive no favorable relative score.

Logical-state fingerprints are algebraic identity/write-history diagnostics,
not concrete payload bytes or a financial-correctness proof. Separate ledger
oracles check sparse/materialized tree behavior and byte-level mutations.

JSON packets retain configuration, realized workload description, model scope,
global/phase distributions, memory accounting, work, digests and exact source
hashes. CSV packets flatten those measurements. Python replay seconds describe
the experiment's runtime only. Sources are hashed before and after each packet;
a source change invalidates qualification instead of producing mixed receipts.

The original historical packets are separate evidence with their original
source receipts. This runner does not rewrite them or retain their policy APIs.

## Reproduce

Run from the repository root with standard-library Python:

```sh
python3 research/memory-layout/hybrid/run_compare.py --stage smoke
python3 research/memory-layout/hybrid/run_compare.py --stage all --out research/memory-layout/hybrid/qualification
```

The individual `current`, `ledger`, `growth` and `overlay` stages can also run
separately. The general runner lists each family's scenarios and accepts common
configuration overrides:

```sh
python3 research/memory-layout/sim/run.py --family ledger --list
python3 research/memory-layout/sim/run.py --family rrt --scenarios mixed-batched --set cleanup_batch=32 --out tmp/hybrid-mixed
python3 research/memory-layout/sim/run.py --family ledger --scenarios ledger-4g-uniform-batch32 --arena-offsets 0 4096 61440 --out tmp/hybrid-ledger
```
