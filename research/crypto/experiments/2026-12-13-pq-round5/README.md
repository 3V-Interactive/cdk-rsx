# Round 5 · Native leanVM throughput at fixed arrivals

13 December 2026 · leanXMSS and leanSPHINCS · Local benchmark

**Eight physical cores missed 875 XMSS signatures/s at N256.** The combined
worker delivered 605–611 signatures/s during each ten-minute window.
Queues grew throughout all three trials. Even after including drain time,
the average completion rate was only 616–621 signatures/s. The pool spent
11.69–11.77 CPU-ms/signature against a budget of 7.31. Reaching that
budget requires another 37–38% reduction at these costs.

Keep the checked upstream worker as the default. The best **candidate for
further testing** combines the [PCS](../2026-12-13-pq-pcs5/README.md) and
[Keccak](../2026-12-13-pq-gkr5/README.md) patches. This pair used 6.4%
less CPU than stock in a separate eight-core N256 comparison. The
[padding experiment](../2026-12-13-pq-layout5/README.md) explains the
cost of crossing table boundaries and saved no measurable CPU overall.
The ten-minute qualification included all three changes, so it cannot
establish capacity for the two-patch worker.

**Keep proof generation off-chain.** [Installed verification](ic.md) on
both Wasm widths favored direct clean XMSS at N256. At N400 the proof
saved instructions and request bytes, while direct verification committed
much less heap. A caller that is close to its heap-delta limit needs to
account for that difference. These trials changed no SDK default, guest,
verification contract, signing API or production installation.

[Phase and layout findings](stages.md) · [Short comparisons](screen.md) ·
[IC costs and source closures](ic.md) · [Reproduction](reproduce.md)

## Three independent trials

The ordinary combined worker ran in two processes with four physical
cores each, a retained glibc arena per process and a 10 GiB cgroup
limit including the driver. Swap was disabled. The fixed clock offered
875 individual pre-signed records/s on each of three disjoint CPU masks
(16–23, 0–7, 8–15). The runs overlapped on a shared Threadripper PRO
3975WX with other activity. They shared memory bandwidth and cache
resources. The CPU sets gave each trial eight distinct cores without
reserving the host. This measures a loaded host, with three independent
files and processes, on one machine.

Every trial used 13 fresh pruned test keys from its own
[verified corpus](../2026-12-13-pq-inputs5/README.md). Each warmed up on
four groups, then processed 525,056 new records. At 600 seconds 525,000
records were due, enough for 2,050 full groups. The driver accepted 56 more
records to finish group 2,051. All **6,153 timed proofs covering 1,575,168
signatures** completed in order after drain. Zero timeouts, losses,
unresolved jobs or shutdown failures occurred. Whole CPU includes the
driver, input checks, fresh aggregation, serialization, both proof checks
and ordered delivery from the end of warm-up through drain.

| Trial | Pool / workers CPU-ms per sig | Groups by cutoff | Sig/s by cutoff | Drain s | Sig/s through drain | Queue depth | Oldest wait s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 11.73 / 11.65 | 1,432 | 610.99 | 247.99 | 619.2 | 616 | 180.16 |
| 2 | 11.77 / 11.69 | 1,419 | 605.44 | 251.74 | 616.4 | 629 | 183.96 |
| 3 | 11.69 / 11.61 | 1,432 | 610.99 | 246.12 | 620.5 | 616 | 180.16 |

The queue counts due groups waiting to start. It excludes requests in
service and groups still forming. Samples every 100 ms were summarized in
ten-second bins. Linear fits to bin means gave queue growth of 1.025,
1.066 and 1.044 groups/s. The oldest wait increased by 0.300, 0.312 and
0.305 seconds per elapsed second. At 2, 4, 6, 8 and 10 minutes the three
depths were respectively 99/128/130, 232/246/245, 346/355/355,
459/516/512 and 616/629/616. The deficit persisted well beyond setup.

## Ordered delivery

Times below are **seconds** across all 2,051 completed requests per
trial, including late completions. Nearest-rank percentiles. Full-group
time starts at the scheduled last record. First-record time starts at
the actual first record. Both end when the client has checked this reply
and all earlier ones. Targets were p95 ≤1.0 and ≤1.3 seconds respectively.
The driver measured actual record arrivals. No modeled fill time was added.

| Trial | Interval | p50 | p95 | p99 | Worst |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | Full group | 116.696 | 234.875 | 245.607 | 247.927 |
| 1 | First record | 116.987 | 235.166 | 245.898 | 248.219 |
| 2 | Full group | 136.584 | 242.098 | 249.993 | 251.768 |
| 2 | First record | 136.873 | 242.390 | 250.284 | 252.060 |
| 3 | Full group | 138.659 | 236.903 | 244.237 | 246.061 |
| 3 | First record | 138.951 | 237.195 | 244.528 | 246.352 |

Median formation took 291.42 ms in all three trials. Formation p95 was
292.19–292.30 ms and the largest individual arrival lag was 17.97 ms.
Median worker service was 787–791 ms, but p95 was 1.029–1.043 s even
before queueing. Queue p95 alone reached 233.93, 241.30 and 236.11 s.
Reducing the offered rate can also lengthen the wait to fill a group.

| Trial | Cold setup s | Warm-up s | Peak charged MiB | Idle worker RSS MiB | Median proof B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 2.120 | 1.548 | 1,311.9 | 1,296.4 | 186,672 |
| 2 | 2.073 | 1.554 | 1,315.4 | 1,299.3 | 186,704 |
| 3 | 2.170 | 1.593 | 1,314.3 | 1,297.8 | 186,736 |

Idle means 200 ms after drain with workers still alive. Each canonical
claim list was 18,449 bytes. The performance screen excludes signing,
networking and IC updates. The worker checked protocol 7, inverse-rate
log 2, the pinned guest, every expected claim and the deferred evaluation.
The [comparator](../../../../benches/crypto/lean-vm/tuning/compare_pool.py)
reread the original bytes, reconstructed the canonical lists, checked
each identity and excluded leaf reuse across trials including warm-ups.
Both verifiers ran on every job. The stock worker independently regenerated
the deterministic short comparisons and IC fixtures. The long trials used
a single worker build.

## Overload, lower arrivals and a wider pool

These supplementary runs used disjoint sections of the overload file,
four warm-up groups and the same retained heap, N256 and 10 GiB limit.
The last three rows replayed exactly the same 45-second workload in
the order ABC, stock, AB. These controls cover short intervals only.
Every reply matched across the three builds, including all warm-ups.

| Pool and worker | Offered sig/s | Seconds | Delivered by cutoff / total | CPU-ms/sig | Full p95 s | First p95 s | Drain s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2×4 ABC | 1,200 | 70 | 131 / 329 | 13.04 | 80.337 | 80.549 | 83.53 |
| 2×4 ABC | 420 | 90 | 146 / 148 | 11.31 | 0.829 | 1.436 | 0.99 |
| 4×4 ABC | 875 | 45 | 151 / 154 | 10.87 | 0.780 | 1.072 | 0.80 |
| 4×4 stock | 875 | 45 | 151 / 154 | 11.19 | 0.805 | 1.096 | 0.81 |
| 4×4 AB | 875 | 45 | 151 / 154 | 10.49 | 0.760 | 1.052 | 0.76 |

Overload left 195 groups waiting at cutoff. The oldest had waited 41.41 s.
That run completed 479 signatures/s by cutoff and 549/s through drain.
At 420/s no sampled backlog accumulated, but forming a group took 607 ms
at p95 and first-record delivery missed 1.3 s. Lowering the offered rate
alone therefore does not meet the latency requirement.

At 16 cores, all three trials ended with zero waiting groups and no
sampled queue growth. At cutoff the two remaining fully formed groups
were in service and the final group was still forming. Peak charges
were 2,595–2,596 MiB. All three builds met the two latency thresholds
in this short comparison. A 45-second observation cannot establish
ten-minute stability, and the extra cores change the resource budget.
The full independent ABC replay covered 6,784 timed jobs and 1,736,704
signatures across the six load trials, with no timeouts or missing
jobs. The larger total includes the three sustained runs above.

## Decision and next measurements

* Leave the stock worker, allocator and proof contract in place. The
  [memory pulse check](screen.md#memory-after-repeated-bursts) did not
  establish strictly flat RSS. Enforce a memory limit even with reuse.
* For a service evaluating 875/s today, the next capacity test is a
  longer 4×4 comparison of stock and AB with disjoint signed inputs.
  Check end-to-end application deadlines and actual queueing before
  choosing a deployment size. At eight cores the candidate needs
  substantially more CPU savings.
* The largest remaining spans at N256 are Keccak reduction, base commitment
  and PCS opening. Together they cost about 2.35 CPU-seconds of the
  2.84-second ABC Prove measurement. Reducing the whole checked job to
  1.87 CPU-seconds requires work across stages. The GFNI path still needs
  execution on capable hardware. No speed claim here relies on it.
* Keep stateful signing gated on [exclusive custody and rollback protection](../2026-12-13-pq-xmss4/README.md).
  The [direct ML-DSA work](../2026-12-13-pq-mldsa4/README.md) remains
  separate from this proof guest.

The integrated checks passed 37 native release tests, 21 Python tests
and 103 JavaScript tests including live local delta controls. The indexed
worker passed rejection and recovery with stable and fast backends.
Both Wasm widths rejected the false deferred value and accepted the
recursive and recovery proofs. This work qualifies experimental benchmark
paths only.
