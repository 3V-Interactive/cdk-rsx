# Matched short worker comparisons

Each row compares **stock / ABC** on the same host at 875 offered XMSS
signatures/s. We ran stock, candidate, candidate, stock on independent
process groups. Each trial used one warm-up per worker. The two trials
for each build used the same signed slice. The [comparator](../../../../benches/crypto/lean-vm/tuning/compare_pool.py)
matched input, statement, proof, shape and shutdown for each pair.
Do not infer sustained capacity from these short runs. See the
[ten-minute results](README.md) for the actual backlog.

The pool is processes × physical cores per process. CPU is whole-cgroup
milliseconds per timed signature including drain. Ready p95 measures
ordered delivery from the scheduled full group in milliseconds. Peak is
charged cgroup memory including setup. Idle is sampled process RSS after
200 ms. Both are in MiB. Pairs are means of the two per-run statistics,
including the per-run p95. Groups is the number per trial. Proof size is
nearest-rank median bytes in one matching trial. Each claim list adds
17 + 72 × N bytes. Cold setup is outside the timing window.

## Eight-core comparison without the padding change

A separate ABBA comparison used only [A and B](stages.md), two retained
processes with four physical cores each on CPUs 16–23, two warm-ups and
30 timed groups per process pool. CPU fell from 12.005 and 12.078 to
11.276 and 11.267 ms/signature, a 6.4% reduction in the mean. Mean
ordered p95 fell from 4.487 to 3.447 s. Peak charge stayed near 1,303 MiB
and idle RSS near 1,294 MiB. The two stock trials delivered 20 and 18
groups by cutoff. Both AB trials delivered 20. All four completed 30.
Use this as evidence for another optimization pass. It still missed
both the latency and CPU budgets.

## Full combined worker

Default is stock glibc. Retain uses a single glibc arena with trimming and
mmap allocation disabled for the worker. Compact uses default glibc and
the prover's low-memory mode. All trials used 10 GiB cgroups without swap.
Thread masks were 16–23 for eight-core N256 runs, 0–11 for the twelve-core
control and 24–31 for the other sizes and memory pulses. Timings on
different CPU sets or in different parts of the run have different
background load.

All 72 trials completed 920 timed jobs covering 220,544 signature
instances across both builds, including deliberate replays. Setup took
1.96–3.59 s on stock and 2.02–3.13 s on ABC.

| N | Pool | Heap | Groups | CPU | Ready p95 | Peak | Idle | Proof B |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 256 | 1×8 | default | 12 | 15.16 / 14.08 | 5,755 / 6,274 | 745 / 742 | 254 / 251 | 186,448 |
| 256 | 1×8 | retain | 16 | 16.39 / 15.51 | 7,783 / 7,043 | 693 / 693 | 680 / 680 | 186,480 |
| 256 | 2×4 | default | 12 | 14.58 / 14.14 | 3,870 / 3,801 | 1,369 / 1,371 | 410 / 415 | 186,448 |
| 256 | 2×4 | retain | 18 | 11.97 / 11.23 | 2,903 / 2,383 | 1,302 / 1,304 | 1,294 / 1,295 | 186,480 |
| 256 | 4×2 | default | 12 | 13.81 / 14.13 | 3,401 / 3,817 | 2,598 / 2,606 | 756 / 736 | 185,936 |
| 256 | 4×2 | retain | 16 | 14.44 / 11.97 | 4,527 / 3,079 | 2,531 / 2,534 | 2,532 / 2,534 | 186,448 |
| 256 | 3×4 | default | 12 | 13.56 / 13.18 | 1,600 / 1,405 | 2,012 / 2,008 | 618 / 630 | 185,936 |
| 256 | 3×4 | retain | 18 | 11.69 / 11.20 | 1,074 / 903 | 1,948 / 1,948 | 1,939 / 1,942 | 186,448 |
| 100 | 2×4 | retain | 12 | 19.58 / 17.93 | 2,238 / 1,867 | 877 / 877 | 869 / 869 | 163,688 |
| 281 | 2×4 | retain | 8 | 12.86 / 11.74 | 2,387 / 2,104 | 1,340 / 1,341 | 1,332 / 1,333 | 191,336 |
| 282 | 2×4 | retain | 8 | 16.49 / 15.86 | 3,265 / 3,235 | 1,757 / 1,752 | 1,748 / 1,743 | 193,120 |
| 400 | 2×4 | retain | 8 | 13.65 / 12.81 | 3,167 / 2,757 | 2,080 / 2,078 | 2,069 / 2,068 | 203,456 |
| 500 | 2×4 | compact | 6 | 13.24 / 12.76 | 3,441 / 3,401 | 2,156 / 2,138 | 442 / 444 | 203,456 |
| 500 | 2×4 | default | 6 | 13.48 / 12.99 | 3,524 / 3,334 | 2,166 / 2,170 | 452 / 449 | 203,456 |
| 500 | 2×4 | retain | 6 | 11.63 / 10.84 | 2,381 / 2,016 | 2,144 / 2,137 | 2,133 / 2,126 | 203,456 |
| Burst | 1×8 | compact | 20 | 16.73 / 16.14 | 4,684 / 4,837 | 1,126 / 1,124 | 216 / 218 | 169,744 |
| Burst | 1×8 | default | 20 | 16.31 / 15.72 | 4,556 / 4,405 | 1,148 / 1,138 | 245 / 247 | 169,744 |
| Burst | 1×8 | retain | 20 | 14.95 / 14.35 | 3,264 / 3,101 | 1,109 / 1,103 | 1,096 / 1,090 | 169,744 |

At N256 the retained 2×4 pool used the least CPU of the eight-core
candidate configurations. We selected it for sustained testing.
The default 4×2 configuration regressed on CPU and latency. The default
1×8 case spent less CPU but took longer. For N500 the retained heap held
about 1.68 GiB more RSS than compact after draining. These XMSS groups
did not cross the upstream low-memory recomputation threshold.

The first N100, N281 and N282 series overlapped local test activity on
part of the same CPU mask. We repeated all three ABBA sets on CPUs 16–23
after those tests finished, with identical inputs and limits. All 112
additional jobs passed. Absolute costs changed substantially. The increase
in CPU between N281 and N282 repeated.

| N | Pool | Heap | Groups | CPU | Ready p95 | Peak | Idle | Proof B |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 2×4 | retain | 12 | 18.32 / 17.54 | 1,936 / 1,805 | 877 / 877 | 869 / 870 | 163,688 |
| 281 | 2×4 | retain | 8 | 10.76 / 10.26 | 1,331 / 1,196 | 1,340 / 1,341 | 1,332 / 1,333 | 191,336 |
| 282 | 2×4 | retain | 8 | 14.21 / 13.71 | 2,320 / 2,198 | 1,749 / 1,757 | 1,740 / 1,748 | 193,120 |

## Memory after repeated bursts

Each of four consecutive pulses offered two groups of 32, one of 500
and two of 32 on the same live worker. At each boundary zero later
requests had been dispatched. New records could already be waiting.
RSS differences below compare the fourth boundary with the first in
MiB. Columns separate the two runs of each arm.

| Heap | Stock 1 | Stock 2 | ABC 1 | ABC 2 |
| --- | ---: | ---: | ---: | ---: |
| Retain | +1.00 | 0.00 | +2.00 | 0.00 |
| Default | +7.47 | +7.89 | +7.77 | +6.28 |
| Compact | +2.72 | +7.28 | +8.34 | +5.00 |

**Strictly flat memory did not pass.** In the first ABC retained run,
RSS rose from 1,088.18 to 1,090.18 MiB in the second pulse and then
stayed flat. The second stayed at 1,090.16 MiB throughout. Corresponding
first-to-last cgroup charges went from 1,101.04 to 1,102.75 and
1,102.57 to 1,102.37 MiB. Four pulses cannot distinguish every allocator
high-water effect from gradual growth. Keep retention opt-in and enforce
an external memory limit.
