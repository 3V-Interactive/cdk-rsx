# Independent execution-region review

**PASS for trace, exact-work and drain accounting; experimental implementation.**
The isolated execution-region candidate reduces complete Heavy16 instructions
by **3.15%** against ordinary `af2eb51d`, with three more complete rounds and
higher observed latency. It is not selected for production integration: the
candidate retains an execution's allocation history and restricts generic owning
payloads. The successful Fourcans run does not qualify those changed lifetimes.

Frozen source `5d95731248f62117e91424c06ddbe70da2e5aecb`; canonical Wasm
`ebdce4677111ba9de39cec6c03b1da39cde21550804aec12f641d238b242377d`.
The 696-file source snapshot validates. Workflow graphs, captured Reactor,
admission and public transport contracts match af2. No diagnostic feature is
enabled. Canonical application build takes 299.9191s; run takes 158.5191s.

| Complete ordinary Heavy16 | af2 control | Execution regions |
| --- | ---: | ---: |
| Instructions | 386,486,115,834 | 374,323,860,037 |
| Included heap-page charges | 69,843,600,000 | 66,562,720,000 |
| Remaining instruction charges | 316,642,515,834 | 307,761,140,037 |
| Complete rounds / simulated time | 64 / 38.4s | 67 / 40.2s |
| Workflow latency p50 / p95 / max | 19.8 / 27.6 / 31.2s | 20.4 / 29.4 / 32.4s |
| Peer batches | 2,396 | 2,382 |
| Fleet logical Wasm capacity | 656,867,328 B | 647,430,144 B |
| Fleet logical stable capacity | 1,048,576 B | 1,048,576 B |

Instruction reduction is 12,162,255,797. Included heap charges fall 4.70% and
remaining charges fall 2.80%; the latter are not pure CPU. Grown Wasm capacity
falls 9,437,184 bytes (1.44%). Whole-run delivery throughput falls from 4,687.5/s
to 4,477.6/s. Capacity is not live payload or resident RAM, and these are single
matched runs with different message packing.

The [independent audit](region-audit.json) validates 44,460 raw rows, source/build/
run receipts, all trace hashes, per-file/fleet primary and complete totals,
tracking ranges, dirty subsets, every `80000*(access64+dirty64)` charge and tail
subtraction. The primary is 374,313,614,994 instructions over 66 rounds; the
ordinary tail adds 10,245,043 instructions in nine finished entries over one round.
All 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 deliveries,
360,000 accepted frames and 27,600 blocks complete. All 1,024 sampled blocks and
sixteen certified tips 1724 pass. There are no rejected starts, reoffered frames,
observed errors/traps, pending workflows/transport/callbacks/permits/runnable
state or Store debt; saved retry bytes match. Result SHA256:
`4d29c382702d5e7813538fb53f68b7df322d51bf76f5fe4b314721674a71c790`.

Final source preserves independent root/module ownership and uses a region's
saved slot/incarnation as the effective target of outside references. Internal
members have no counted graph edges. Bounded sweep detaches one member before
reusing its owner link for retirement. Native sources cover aliases, partial
sweep/reopen, stale reuse, cross-region rejection, destination-lifetime copying
and explicit target-abort cleanup. Actual region Wasm rollback/KEEP qualification
is not supplied by this ordinary performance run.

Two explicit omissions prevent treating this as an interchangeable Engine policy.
First, replaced values remain until the execution is forgotten; a looping active
execution can therefore accumulate bytes beyond the old node/data bounds. A
quiescent reclamation queue does not bound this live history. Second, D/E payloads
with pre-existing owning handles to independent resources or other regions reject;
Fourcans uses value DTOs, so it does not exercise this narrower input contract.
Neither omission is repaired by equal successful counts or the lower measured
capacity in this bounded workload.

Reproduce from the [archived build packet](region-build):

```sh
node research/experiments/2026-10-20-compute-reset/scheduler-audit.mjs \
  research/experiments/2026-10-19-page-locality/runs/rrt-execution-regions-500m-complete \
  research/experiments/2026-10-20-compute-reset/region-build
```

The serial region build omits the old parallel coordinator from its input
inventory. The audit explicitly checks that exact unused file's contents against
af2 and the frozen candidate commit; the archive preserves its post-build source
supplement separately. It is not an originally guarded build input. Missing
runtime inputs still fail audit. No original worktree or Cargo rebuild is needed
for historical replay. Finished-entry traces omit aborted DTS attempts and
scheduler-only accounting. The scheduler and region deltas are not additive.
