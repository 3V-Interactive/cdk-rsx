# Round 5 · Faster native leanVM proof generation

13 December 2026 · Starting revision `8609de51f62194a95dd942ca7ee6b914d57503b6`

**Can eight physical CPU cores prove 875 leanXMSS signatures/s without a
growing queue?** Start with 256 signatures per proof. Give the worker
20% CPU headroom. The proposed budget is **7.31 CPU-ms per signature**,
or **1.87 CPU-seconds per 256-signature proof**, including source checks,
aggregation, serialization and both proof checks. This requires about
30% less CPU than the measured 10.4 CPU-ms. Even perfect use of all eight
cores only allows 9.14 CPU-ms. Four cores with the same reserve would
require 3.66 CPU-ms. Treat that as a stretch goal.

Focus on the **off-chain prover**. The [Round 4 IC results](experiments/2026-12-13-pq-ic4/README.md)
show real savings in verification. The [worker experiments](experiments/2026-12-13-pq-worker4/README.md)
already cover allocator retention, low-memory mode, indexed rejections,
fixed arrivals and idle release. Preserve those controls. The current
guest proves leanXMSS or leanSPHINCS signatures. Keep direct ML-DSA-44
separate. [Stateful signing](experiments/2026-12-13-pq-xmss4/README.md)
still requires exclusive custody and independent rollback protection.

## Where the CPU goes

I rebuilt the [fast worker](../../benches/crypto/lean-vm/fixture/README.md)
and replayed the same three signed sets through the prior worker and Round 4.
Each of four trials offered 30 groups of 256 at 875 signatures/s to
three four-thread processes with the retained glibc profile. The order
was prior, Round 4, Round 4, prior. The prior worker took 10.33 and
10.45 CPU-ms/signature. Round 4 took 10.38 and 10.42. The results overlap.
In both Round 4 trials, `aggregate` occupied **96% of worker service time**
and source checks about 0.3%. These fractions use elapsed time per job.

A separate diagnostic build subscribed to the pinned prover's existing
`tracing` spans. The following percentages use **process CPU time within
the outer Prove span**. Each row pools three warm calls on one four-thread
worker. Direct child spans are disjoint. The last column includes execution,
witness construction, constraints and work outside named children.

| Scheme | Signatures | CPU-s in Prove, mean | Keccak reduction | Initial commitment | PCS opening | Bus | Other |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| leanXMSS | 100 | 1.58 | 23.5% | 30.0% | 30.9% | 11.4% | 4.2% |
| leanXMSS | 256 | 2.56 | 35.3% | 26.3% | 21.0% | 12.4% | 5.0% |
| leanXMSS | 400 | 4.43 | 31.3% | 29.9% | 21.7% | 12.3% | 4.8% |
| leanXMSS | 500 | 4.75 | 36.0% | 27.4% | 20.5% | 11.2% | 4.9% |
| leanSPHINCS | 32 | 2.32 | 34.6% | 27.3% | 21.7% | 11.5% | 4.9% |
| leanSPHINCS | 100 | 7.61 | 32.0% | 29.4% | 22.6% | 11.5% | 4.5% |

At 256, the Keccak reduction, initial commitment and polynomial commitment
scheme (PCS) opening jointly account for **82.6%** of proving CPU. Halving
one 35% stage saves at most 17.5% overall. Work on multiple stages and
measure the combined build. Nested spans below are included in these totals.

## One more signature can change the proof shape

The same 13-signer XMSS fixture produced these results with a single
four-thread worker. For each of three signed sets, the order was 281,
282, 282, 281 after one warm-up. These are medians across six calls per
size. The elapsed column uses the ordinary binary. The CPU columns use the
instrumented binary.

| Signatures | Keccak rows | Padded rows | Aggregate elapsed | Commit CPU | PCS open CPU | Keccak reduction CPU |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 281 | 32,767 | 32,768 | 703 ms | 671 ms | 544 ms | 948 ms |
| 282 | 32,883 | 65,536 | 919 ms | 1,075 ms | 899 ms | 999 ms |

The Keccak table crossed a power of two in
`crates/verifier/src/layout.rs::table_log_heights`. Most of the additional
CPU appeared in **commitment and opening**. The increase in the Keccak
reduction itself was small. The exact boundary depends on guest and inputs.
Do not hardcode a global batch limit of 281. In a separate prefix sweep,
other tables grew at 94→95, 97→98, 265→266, 272→273 and 319→320. Several
of those changes produced little timing difference. Record the full layout.

## Fixed arrivals on the ordinary Round 4 binary

The driver offered 875 signed records/s regardless of worker availability.
Pool means processes × physical cores per process. Ready time runs from a
group's scheduled arrival to the first instant its proof and all earlier
proofs had completed and passed client checks. The final column adds
`(N − 1) / 875` seconds for the first record to fill a group at a uniform
rate. This is a modeled delay. The measured tests start with signed groups.

| Pool | N | Ready at cutoff / offered | CPU-ms/signature | Queue p95 ms | Ordered ready p95 ms | With fill ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 × 4 | 256 | 23 / 30 | 10.45 | 1,811 | 2,539 | 2,830 |
| 4 × 2 | 256 | 23 / 30 | 10.34 | 1,347 | 2,661 | 2,952 |
| 3 × 4 | 100 | 33 / 48 | 17.03 | 1,835 | 2,429 | 2,542 |
| 3 × 4 | 256 | 28 / 30 in both runs | 10.38–10.42 | <1 | 735–736 | 1,026–1,027 |
| 3 × 4 | 281 | 21 / 24 | 11.51 | 65 | 1,087 | 1,407 |
| 3 × 4 | 282 | 16 / 24 | 15.66 | 1,820 | 3,085 | 3,407 |
| 3 × 4 | 400 | 16 / 18 | 11.61 | <1 | 1,250 | 1,706 |
| 3 × 4 | 500 | 13 / 15 | 9.96 | <1 | 1,333 | 1,903 |

The cutoff is one interval after the last scheduled arrival. Jobs in service
can finish after it even with an empty queue. Both eight-core runs needed
over 2.3 s of drain. The two twelve-core N256 runs drained in about 0.39 s.
The N281 and N282 pool runs overlapped higher host load. Use the paired
single-worker experiment above to investigate the boundary. All 309 jobs
across the eleven pool trials, including two prior-worker controls, completed.
The workers checked 79,092 signature instances, including repeated inputs.
No work was unresolved. These short runs establish neither sustained
capacity nor network, signing or replicated-update latency.

Keep N400 in the suite. The [matched IC sweep](experiments/2026-12-13-pq-ic4/README.md#where-proofs-first-saved-instructions)
first saw median aggregate instruction savings against direct clean XMSS at
366 signatures on wasm32 and 368 on wasm64. N256 is a useful prover latency
target. Its lower latency alone does not establish a lower IC instruction cost.

## Work assignments

Prioritize A and B together for CPU savings. C explains sudden cost increases
and D checks whether gains survive under load. All four can run in parallel.
One integrator owns the upstream pin, shared harness and lockfile.
Paths below `crates/experimental_prover/` refer to upstream
leanVM `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`. Keep exploratory
backends isolated in the [private benchmark](../../benches/crypto/lean-vm/README.md).
Keep the checked CPU implementation as the control.

### A. Reduce commitment and opening cost

- Start in `pcs/src/whir.rs`, functions `commit_keeping` and
  `ligero_commit_ext`. At N256 the base NTT span used 25.8% of Prove CPU
  and extension commitment NTT spans used 9.8%. **Both include leaf hashing**
  through `tree.absorb` or `builder.absorb`. The Merkle span only times
  finishing the tree. First split transform, layout conversion, row hashing,
  upper levels and allocation with low-overhead counters.
- Compare cache-sized tiles and reusable buffers for the base and extension
  encoders. Measure bytes read and written, padding lanes, allocation counts,
  page faults and CPU per encoded row. Check the existing keep/rebuild options
  at N256 and either side of the table transition before adding another mode.
  Compare roots and all proof bytes, including zero-padded lanes.
- In `pcs/src/whir_lanes.rs`, measure projection during fold rounds (5.8%
  at N256). Test reusing projection buffers or combining adjacent passes
  only where transcript dependencies permit. Report opening and whole-job
  savings separately.

### B. Speed up Keccak reduction

- At N256, `Layer/Skip` accounted for 17.1% and `Layer/Product` for
  10.8% of Prove CPU. Begin with `keccak_gkr/src/prover.rs` functions
  `skip_sums`, `pack_products` and `pack_products_buckets`. Attribute
  weight generation, bucket filling, scratch initialization and parallel
  reductions. Check if adjacent layers can reuse storage without keeping
  state across requests.
- Compare cache blocking and task grain on the AVX2 bucket path. On a
  capable second host, qualify the existing GFNI product path separately.
  Record compiler flags, CPU features and selected kernel. Compare optimized
  work against the original on the **same host**.
- Test partial blocks, padding, minimum-size tables, odd tails and changing
  32/100/256/400/500 sets. Compare all layer outputs against the reference
  and require both complete proof verifiers to pass. Retain the stateless
  leanSPHINCS cases so work benefits both signature families.

### C. Explain and reduce padding costs

- Extend [the fixture](../../benches/crypto/lean-vm/fixture/src/main.rs)
  with optional per-proof diagnostics for actual and padded heights, memory
  log, stacked log, committed lanes, encoded bytes at each level, peak live
  workspace and bytes recomputed. Cross-check predictions against the actual
  prover. Keep counters off in release timings.
- Sweep around every measured transition above, especially 279–284.
  Alternate adjacent sizes on three or more independent signed sets.
  Test a bounded way to avoid materializing or revisiting known padding
  while producing exactly the same committed data, challenges and proof.
  Preserve the verifier's required layout.
- Publish a cost curve across N32–500. An optional caller-facing estimate
  must be cheaper than performing the proof. Leave when to flush, order
  preservation and deadlines to the application. Splitting a group must
  charge both complete proofs and both IC checks.

### D. Make speedups reproducible under load

- Add an opt-in phase report around the existing spans in
  `lean_vm_core/src/cpu/mod.rs`. Record elapsed and process CPU time per
  full span path. Distinguish inclusive and exclusive totals. Do not sum
  nested CPU values or overlapping child threads. Keep diagnostics off
  stdout and compare every profiled proof with an uninstrumented build.
- Extend [pool.py](../../benches/crypto/lean-vm/tuning/pool.py) to accept
  an aggregate signature rate, arbitrary supported N, and independent
  process/thread counts. The current 500-record input yields just one
  disjoint N256 window. Provide at least three, with 768 records for N256
  or 1,500 for N500. Use fresh signed inputs in sustained trials. Do not
  reuse a one-time leaf for different messages.
- Extend [compare_pool.py](../../benches/crypto/lean-vm/tuning/compare_pool.py)
  to pin one worker digest **per arm**. The current equality check across
  all directories prevents comparing two binaries. Keep strict identity
  checks for workload, guest, affinity, limits, rate and expected outputs.
  Reject missing jobs, changed claim sets, unmatched bytes and incomplete
  shutdowns. Include tests that intentionally alter each comparison field.

## Proposed acceptance tests

1. **Correctness first.** Preserve protocol 7, inverse-rate log 2, pinned guest
   IV, all signatures and claims, both complete local verification passes and
   the final deferred evaluation. Require byte-for-byte identical claims and
   proofs for every deterministic test input. Run the existing
   [worker rejection and recovery suite](../../benches/crypto/lean-vm/fixture/check_worker.py),
   both scalar and accelerated references, altered and duplicate records,
   malformed frames, wrong guest and false deferred claims. Never count
   cached proofs, dropped rows or partial batches as completed work.
2. **Screen on eight physical cores.** Test 1 × 8, 2 × 4 and 4 × 2 at
   the same 875 signatures/s. Use N256, then check N100, 281, 282, 400,
   500 and a 32→500→32 burst. Keep the 12-core control. Run retained and
   default heaps under identical 10 GiB process-group caps, swap disabled.
   Include a low-memory comparison for large jobs. Alternate baseline and
   candidate in reverse order. Time cold setup separately. Report peak
   charged memory, idle RSS, actual CPU, proof bytes and any regression.
3. **Qualify the combined build.** After a short warm-up, run three
   independent ten-minute fixed-arrival trials. Proposed goals for N256
   are ≤7.31 CPU-ms/signature over the whole checked pool, p95 ≤1 s from
   a full group's scheduled arrival through ordered delivery, and p95 ≤1.3 s
   including measured group formation. Track queue age and depth over
   time. Require no upward trend under steady demand, zero unresolved jobs
   after drain, no lost or reordered replies and no memory growth between
   equal bursts. Report p50/p95/p99, worst case, count delivered at cutoff,
   drain time and any timeouts separately. Include a sustained overload
   test and document the observed capacity if the goal is missed.
4. **Recheck downstream cost.** Use the [matched IC benchmark](../../benches/crypto/lean-vm/README.md)
   to verify representative outputs on both Wasm widths. Report whole
   instructions, committed pages, request bytes and one-time setup separately.
   Preserve the clean direct controls. Show individual changes and the
   combined result before recommending a new default.

## Evidence and how to repeat the screen

This is an external integration screen against local SDK sources, separate
from the SDK's own Round 4 qualification. It used the [documented release
build](../../benches/crypto/lean-vm/fixture/README.md#start-with-one-proof)
with the pinned nightly `7df81381d`, native CPU, thin LTO and one codegen
unit. Host was a shared Threadripper PRO 3975WX, Linux x86-64, glibc 2.42,
AVX2 and PCLMULQDQ, without GFNI. Affinity restricted worker threads
without reserving the machine. Each process had a 16 GiB address-space
limit. The proposed group-level cap above belongs to the next qualification.

- Benchmark tree `45e2ba627ba350f47a5e19a3757c42887cfee276`
- Guest SHA-256 `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1`
- Prior worker from `667860d3d` SHA-256 `3c8059132ce3452c6036230596c0ce48d9a38bba66881b3f9c06471a94f52315`
- Round 4 release worker SHA-256 `8da465ef29fe2db085d149d72b024a2291776bf3370fb91633d375a2375c45cf`
- Temporary diagnostic worker SHA-256 `5667f60245085dcfa3218ba6ddecb75399229142b23a4b8fd764553cbebfa73d`

The external driver used three pre-signed sets of 500 records per scheme
with 13 repeating keys. It rotated their prefixes, held the proof guest
constant and regenerated the proof for every job. Each pool process ran
a cold proof, rejected a duplicate and a bad signature, then passed a
recovery proof before timing. The driver read every claim and proof,
reconstructed the expected pairs, compared the proof against the reference
and sampled process CPU before and after the warm jobs. Group `i` was due
at `i × N / 875` seconds, starting at zero. Ordered ready time is the
running maximum of job completion times in input order. Report nearest-rank
percentiles. Signing, client networking and IC calls were outside this test.

For attribution, add a benchmark-only `tracing::Subscriber` to the worker.
On span entry push the name, monotonic timestamp and Linux
`CLOCK_PROCESS_CPUTIME_ID` onto a thread-local stack. On exit accumulate
both intervals by full path, then flush after `aggregate` returns. Divide
the sum of each phase's CPU across three signed sets by the corresponding
sum for `Prove`. The stage screen used one N256 warm-up followed by three
sets of XMSS 100/256/400/500 and leanSPHINCS 32/100. The ordinary and
instrumented workers matched every proof, claim, cycle count and table
height in that sequence, the 20-size prefix screen and the repeated
boundary test. Use the ordinary build for throughput decisions.

The exact external harness and inputs are outside this repository.
Use the [SDK generators](../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
for independent controls and add a repeating-key fixture alongside distinct
keys. Preserve the original signed records when comparing builds. Label
new fixtures and their own measured transitions explicitly.
