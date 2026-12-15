# Native leanVM workers at fixed arrival rates

**Keep heap retention opt-in.** At 2,000 offered leanXMSS signatures/s
in groups of 100 on 32 cores, retaining glibc allocations raised throughput
from **862–874 to 1,120–1,189 signatures/s**. The p95 time to ordered
delivery fell from 7.98–8.19 s to 4.22–4.81 s. All three policies built
queues. At light load on 32 cores, groups of 32 took 254 ms at p95
with either default or retained glibc. Retention cost another 318 MiB
while idle there. After the mixed-size burst, the retained pool held
4,383 MiB until release.

For the 500-row leanSPHINCS burst, compact mode cut sampled peak RSS
from 6,334 to 3,108 MiB. Service for the large job took 7.72 s versus
7.55 s by default. This is a useful memory option for this population.
There was no corresponding reduction for 500 leanXMSS rows.

All **2,982 offered jobs** (209,472 signatures) completed across 66
trials. The pool delivered 1,673 by the end of their respective offer
windows and the remaining 1,309 during drain. Zero were unresolved.
All 11 distinct signed windows matched fresh baseline claims and proofs.

These short trials on a shared host do not establish sustainable capacity
or a latency guarantee. The one-minute system load average at trial
boundaries ranged from 10.3 to 25.0, including the experiment. Affinity
constrained workers without reserving cores. Another IC sweep overlapped
part of the work. We used CPUs 0–7, 0–15 and 0–31 in turn, running the
16-core pool before the 32-core pool to avoid CPUs 27–31 while the
other sweep ran. No local
proving throughput here includes an IC round trip. The changes are
confined to the native benchmark. The SDK runtime and its allocator
are unchanged.

## What each trial measured

The [native pool](../../../../benches/crypto/lean-vm/tuning/pool.py) used
one, two or four fast processes. Each had eight distinct physical cores
including its dispatcher. The driver shared those cores. The scope was
Linux x86-64 on a Ryzen Threadripper PRO 3975WX, kernel 6.12.119,
glibc 2.42, Python 3.12.16 and no swap. A fresh cgroup limited each trial
to **10 GiB** including setup, the driver, queued replies and all children.
The kernel's charged peak and the sum of child RSS have different scopes.
Shared pages can count repeatedly in RSS. Sampling every 10 ms during
work can miss brief peaks.

After all processes prepared their guests, a fixed schedule offered jobs
regardless of worker availability. The first job arrived at time zero.
With P processes, arrivals were spaced one period divided by P apart.
The driver rotated three disjoint sets of 32 or 100 signed rows by job
index. Each 500-row job used the full corpus. The keys were distinct,
with pruned test keys for XMSS. Each process checked every signature and
expected claim, regenerated
the protocol 7 proof at inverse-rate log 2, checked the serialized proof
with both upstream and local verifiers, and returned all claims and proof
bytes. The client reconstructed claims independently and consumed full
results in submission order. There was no warm-up proof. Signing,
group formation, IC verification, networking and deployment were outside
the measurements.

The [matrix](../../../../benches/crypto/lean-vm/tuning/pool-matrix.sh)
ran separate default glibc, retained single-arena glibc and compact
(default glibc with `--low-memory`) processes. It rotated the starting
policy across cases and repeated the two busy cases in reverse policy
order. Arrival-to-delivery time includes queueing, local pipe service and
waiting to hash each complete reply in order. Setup is separate. The offer
window lasts one arrival interval past the final offer. Throughput divides
all signatures by the longer of that window and time to last ordered
delivery. The percentiles use nearest rank.

Cold wall time ran from first process launch through readiness of the
last authenticated guest. Compilation and authentication overlap in each
process. Times give min–max across trials or individual guest preparations.

| Cores | Cold s | Setup CPU s | Compile ms | Authenticate ms | Close to exit ms |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | 1.91–2.05 | 2.10–2.28 | 1,904–2,049 | 224–255 | 31–164 |
| 16 | 1.87–2.79 | 4.14–5.35 | 1,859–2,786 | 224–372 | 31–164 |
| 32 | 1.93–2.15 | 8.44–9.22 | 1,893–2,146 | 227–270 | 31–214 |

The supervisor closed every pool after 200 ms idle and waited for clean
exit. No worker remained. The cgroup still charged 12.0–18.7 MiB with
the Python driver alive. The largest kernel peak was 6,523 MiB. The
next pool paid cold setup again. Across all trials the children used
4,592 CPU seconds for work and 4,929 including startup and teardown.

## Light load

Each process contributed eight jobs to the offer schedule. The periods
were 400 ms for groups of 32 and 800 ms for groups of 100. Values in
each cell follow **default / retained / compact** order. The cutoff counts
jobs delivered in order by the end of the offer window. Even at light
load the last reply can land outside that window. Each policy ran once
per cell. In an eight-job trial p95 is the slowest job.

| Cores | Rows | Offered sig/s | Jobs | At cutoff | p95 queue ms | p95 delivery ms | Idle MiB |
| ---: | ---: | ---: | ---: | --- | --- | --- | --- |
| 8 | 32 | 80 | 8 | 8 / 8 / 8 | 0.6 / 0.4 / 0.4 | 251 / 245 / 240 | 191 / 255 / 174 |
| 16 | 32 | 160 | 16 | 15 / 16 / 15 | 3.3 / 0.4 / 0.4 | 378 / 197 / 298 | 355 / 512 / 358 |
| 32 | 32 | 320 | 32 | 31 / 31 / 31 | 0.5 / 0.8 / 0.9 | 254 / 254 / 280 | 706 / 1,025 / 720 |
| 8 | 100 | 125 | 8 | 8 / 8 / 8 | 0.3 / 0.4 / 0.3 | 421 / 351 / 463 | 213 / 448 / 244 |
| 16 | 100 | 250 | 16 | 16 / 16 / 15 | 5.5 / 0.4 / 0.5 | 589 / 377 / 623 | 493 / 911 / 494 |
| 32 | 100 | 500 | 32 | 31 / 31 / 30 | 0.4 / 1.4 / 1.1 | 494 / 350 / 575 | 923 / 1,793 / 970 |

## Saturation

The 32-row case offered 24 jobs per process at a period of 100 ms,
or 320, 640 and 1,280 signatures/s. The 100-row case offered 32 jobs
per process at 200 ms, or 500, 1,000 and 2,000 signatures/s. Ranges
give the two individual runs for that policy. CPU seconds sum worker
user and system time from readiness through drain, sampled in clock
ticks. Idle RSS was sampled 200 ms after the last ordered delivery.

| Cores | Rows | Policy | Jobs | At cutoff | Delivered sig/s | p95 queue ms | p95 delivery ms | CPU s | Peak MiB | Idle MiB |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | 32 | Default | 24 | 11–13 | 170–184 | 1,630–1,977 | 1,788–2,140 | 20.6 | 289 | 183 |
| 8 | 32 | Retain | 24 | 15–16 | 204–213 | 1,090–1,266 | 1,241–1,409 | 19.0–19.4 | 256 | 256 |
| 8 | 32 | Compact | 24 | 13 | 182–185 | 1,587–1,676 | 1,745–1,840 | 20.6–20.7 | 284–286 | 184–187 |
| 16 | 32 | Default | 48 | 23–24 | 323–339 | 1,882–2,111 | 2,071–2,298 | 41.1–41.8 | 577–579 | 357–362 |
| 16 | 32 | Retain | 48 | 29–31 | 393–425 | 1,076–1,316 | 1,231–1,471 | 37.5–38.5 | 512–519 | 512–519 |
| 16 | 32 | Compact | 48 | 23–24 | 304–336 | 1,919–2,307 | 2,096–2,585 | 41.4–41.8 | 576–583 | 366–373 |
| 32 | 32 | Default | 96 | 45–49 | 616–668 | 1,940–2,304 | 2,135–2,506 | 84.1–84.9 | 1,136–1,138 | 723–730 |
| 32 | 32 | Retain | 96 | 59–60 | 796–811 | 1,175–1,277 | 1,336–1,423 | 77.1–78.3 | 1,025–1,040 | 1,025–1,040 |
| 32 | 32 | Compact | 96 | 44–45 | 599–612 | 2,313–2,327 | 2,528–2,565 | 84.2–84.6 | 1,149–1,156 | 724–734 |
| 8 | 100 | Default | 32 | 14 | 225–237 | 6,783–7,391 | 7,152–7,860 | 64.5 | 507–510 | 253–256 |
| 8 | 100 | Retain | 32 | 17–21 | 287–331 | 3,063–4,470 | 3,374–4,815 | 59.4–59.7 | 449–450 | 449–450 |
| 8 | 100 | Compact | 32 | 15–16 | 253–255 | 5,799–5,903 | 6,179–6,265 | 64.1–65.7 | 501–509 | 232–247 |
| 16 | 100 | Default | 64 | 27 | 454–461 | 6,788–7,219 | 7,222–7,623 | 128.8–132.4 | 1,016–1,023 | 485–496 |
| 16 | 100 | Retain | 64 | 39 | 599–638 | 3,260–3,977 | 3,569–4,284 | 118.9–122.4 | 898–912 | 898–912 |
| 16 | 100 | Compact | 64 | 26–27 | 420–447 | 7,190–8,284 | 7,648–8,642 | 129.1–130.8 | 1,029–1,037 | 492–502 |
| 32 | 100 | Default | 128 | 52–59 | 862–874 | 7,548–7,605 | 7,983–8,187 | 267.1–272.9 | 2,026–2,036 | 1,032–1,062 |
| 32 | 100 | Retain | 128 | 74 | 1,120–1,189 | 3,862–4,429 | 4,218–4,807 | 246.8–251.5 | 1,796–1,809 | 1,796–1,809 |
| 32 | 100 | Compact | 128 | 48–49 | 791–855 | 7,801–8,970 | 8,213–9,434 | 269.8–276.5 | 2,025–2,036 | 988–1,090 |

### Where time went on 32 cores

These are p50 / p95 milliseconds, pooling the two busy runs per policy
(192 jobs at 32 rows, 256 at 100). Source includes signature checks,
duplicates and independent claim construction. Prove covers aggregation.
Upstream includes decoding. Local includes execution and the deferred
opening. Hold includes ordered consumption after the client checks the
reply. Latency includes queueing and transport. Quantiles do not add.

| Rows | Policy | Source | Prove | Upstream | Local | Hold | Latency |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | Default | 0.17 / 0.35 | 161 / 230 | 16.45 / 17.15 | 8.72 / 9.19 | 0.28 / 52.58 | 1,251 / 2,376 |
| 32 | Retain | 0.43 / 0.53 | 122 / 151 | 16.70 / 17.57 | 8.90 / 9.37 | 0.27 / 13.62 | 782 / 1,380 |
| 32 | Compact | 0.18 / 0.39 | 170 / 244 | 16.47 / 17.29 | 8.76 / 9.40 | 0.28 / 43.77 | 1,361 / 2,528 |
| 100 | Default | 0.52 / 0.97 | 404 / 586 | 17.26 / 18.21 | 9.38 / 10.09 | 0.36 / 132.94 | 4,210 / 8,043 |
| 100 | Retain | 1.29 / 1.53 | 296 / 417 | 17.53 / 18.66 | 9.65 / 10.34 | 0.37 / 80.81 | 2,349 / 4,589 |
| 100 | Compact | 0.63 / 0.94 | 432 / 587 | 17.34 / 18.29 | 9.48 / 10.19 | 0.37 / 101.86 | 4,964 / 8,963 |

Retention reduced minor page faults during 128 jobs of 100 rows from
11.79–11.83 million to 240–244 thousand. Aggregate proving time fell
while the median source check increased by 0.77 ms. The queue accounted
for most of the delay at this arrival rate.

## Churn and release

Each XMSS process contributed six 32-row jobs, one 500-row job and six
more 32-row jobs at a 220 ms period. The single SPHINCS process used
three small jobs on either side at 900 ms. Each policy ran once.
The two small-job columns give p95 arrival to ordered delivery.
The large-job column gives the maximum service time, excluding queue
and ordered delivery. Drain is additional time after the offer window.
RSS shows the pool just before dispatching the first large job, the
sampled peak and the 200 ms idle sample. Each cgroup had the same cap.

| Scheme | Cores | Policy | Before ms | Large ms | After ms | Drain ms | CPU s | RSS MiB |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | --- |
| XMSS | 8 | Default | 217 | 1,110 | 1,055 | 590 | 16.7 | 180 / 1,082 / 270 |
| XMSS | 8 | Retain | 170 | 892 | 825 | 269 | 15.8 | 257 / 1,095 / 1,095 |
| XMSS | 8 | Compact | 197 | 1,108 | 1,050 | 588 | 17.1 | 175 / 1,096 / 211 |
| XMSS | 16 | Default | 347 | 1,607 | 1,608 | 1,343 | 32.8 | 465 / 2,142 / 536 |
| XMSS | 16 | Retain | 195 | 1,078 | 969 | 498 | 31.4 | 511 / 2,191 / 2,191 |
| XMSS | 16 | Compact | 508 | 1,466 | 1,615 | 1,391 | 34.8 | 423 / 2,131 / 539 |
| XMSS | 32 | Default | 312 | 1,915 | 1,891 | 1,428 | 69.3 | 803 / 4,082 / 1,019 |
| XMSS | 32 | Retain | 194 | 1,028 | 902 | 570 | 64.4 | 1,024 / 4,383 / 4,383 |
| XMSS | 32 | Compact | 240 | 1,637 | 1,483 | 1,157 | 68.6 | 891 / 4,325 / 1,021 |
| SPHINCS | 8 | Default | 582 | 7,548 | 7,338 | 5,740 | 65.0 | 205 / 6,334 / 477 |
| SPHINCS | 8 | Retain | 453 | 6,138 | 5,694 | 3,852 | 57.8 | 588 / 6,497 / 723 |
| SPHINCS | 8 | Compact | 599 | 7,715 | 7,410 | 6,321 | 66.1 | 218 / 3,108 / 347 |

The 32-core XMSS pool with default glibc delivered 26 of 52 jobs by the
cutoff. The retained pool delivered 38 and the compact pool 26. The
slowest wait between completion of a small job after the burst and
ordered delivery was 784 ms for default, 48 ms retained and 462 ms
compact. A worker finishing early cannot advance a gap in the ordered
stream.

## When low-memory mode changes the work

The [pinned codeword policy](../2026-12-13-pq-tuning3/README.md#why-low-memory-mode-makes-no-difference-here)
switches to rebuilding above 4 GiB by default or 1 GiB in compact mode
on this CPU. I checked the first signed window of each size using the
fresh, verified proof headers. After the 384-byte deferred claim, the
eight little-endian u128s give memory log, six row counts and rate log.
Upstream `verifier::layout::table_log_heights` on those counts and
`stacked_placements` with that memory log and bytecode log 19 yield
the stack log L and committed lanes. The level-zero codeword occupies
`8 × round_up(lanes, 8) × 2^(L − 6 + 2)` bytes.

| Scheme | N32 log / lanes / MiB | N100 | N500 |
| --- | ---: | ---: | ---: |
| leanXMSS | 21 / 56 / 56 | 23 / 33 / 160 | 24 / 56 / 448 |
| leanSPHINCS | 23 / 52 / 224 | 25 / 41 / 768 | 27 / 42 / 3,072 |

Only the SPHINCS 500-row control crosses the compact threshold.
Variation between compact and default on these XMSS inputs provides a
check on timing noise. Extrapolating the SPHINCS peak saving to XMSS
would overstate the benefit.

## Rejections and proof identity

With [indexed replies](../../../../benches/crypto/lean-vm/fixture/README.md#pipe-contract)
a complete bad job yields at most 16 issues (73 bytes including framing).
An invalid signature carries its original zero-based row. A duplicate
carries the first row and the repeated row. Invalid signatures still
participate in duplicate detection. One row can have both issues. An
overflow flag distinguishes exactly 16 issues from a longer list.
The worker checks all rows before deciding, produces no partial proof
and never logs a source record. Legacy mode keeps the eight-zero-byte
rejection. Both modes use identical success framing.

The [pipe checks](../../../../benches/crypto/lean-vm/fixture/check_worker.py)
used reverse-sorted inputs for both schemes with both stable and fast
provers. They exercised corruptions at the first, middle, last and
multiple positions, nonadjacent duplicates, a changed signature on a
duplicate, the exact limit and a 500-row overflow.
A valid job immediately followed every rejection, with identical proof
and claim bytes. Each stream terminated with the expected error on a
truncated final request. Native frame tests also covered invalid tags,
short headers, zero, 501, exact bounds and clean EOF.

Fresh control and candidate builds agreed byte for byte for both schemes
at 1, 32, 100 and 500, including the guest transport, claims, proofs,
two-child recursive result and a valid execution proof with a false
deferred value. Both complete verification paths rejected the false
value. Proof determinism in this fixture serves as a regression check.
It does not replace verification or establish safe stateful signing.

The release workspace passed 34 tests with the fast feature and the
stable-only fixture passed three. Fixture Clippy with warnings denied,
format checks and three Python scheduling and accounting tests passed.
The original allocator driver matched its pinned 100-row vectors against
legacy replies from both glibc policies. The indexed CLI also passed
its rejection check between cold and warm jobs.

An initial eight-core pilot completed its 15 worker trials but the shell
wrapper failed at exit because I edited the script during the run.
I excluded the pilot, committed the script, then repeated the complete
matrix in fresh scopes. On eight cores the reverse-order controls ran
first, then SPHINCS, then the main XMSS suite. The larger runs followed
the documented order. No sustained soak, mixed-scheme arrival stream,
browser, installed canister or public network test ran in this study.

## Source and reproduction

The baseline was unified commit `7359bf3930c85c28691a6cb66c030142d4579356`.
The worker change was `1b9dbcac2977b68952cd033d8a7f467f724fdda0`.
The qualified driver and comparison used `625fcf339bf0a355eb4e67711bb5b7eb5356f5a3`,
leanVM benchmark tree `151529565342039d4acd69a7ecf638dc60ccf527`,
SDK tree `4bc170cacedffdd28b900d7070a8afaa2029e967` and upstream
leanVM `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`. The nightly compiler
was `7df81381d027710708209f36b98d11b1c88f8d2e`. Both release builds
used the pinned environment, locked offline dependencies, native CPU,
thin LTO, one codegen unit, panic abort and eight build jobs.

| Object | SHA-256 |
| --- | --- |
| Private benchmark lock | `474bb325647f48ded13e975b3a0ef031474114fea12aadfb6db2839f241d73a0` |
| Baseline worker | `aed02d38de1754e443c509e155d1645740d3138418849d2b57dda5cad11f1d2f` |
| Measured worker | `0740fd0c5b2b420360883f6f5b668863cf615f3a3606a1741da6712518bc6b8d` |
| Compressed guest | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| XMSS 500 rows | `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff` |
| SPHINCS 500 rows | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| XMSS output list | `5b5a4b77911909c56ab6b7c3820f614e1159bd58ad4fe1d1f67edc555954b139` |
| SPHINCS output list | `1b5adc1577f86e030379e0eafec43988241f42ad7207cd1e3a587de3c76f8814` |

Follow the [worker build](../../../../benches/crypto/lean-vm/fixture/README.md#start-with-one-proof)
and [corpus generators](../../../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
in fresh directories, using eight Cargo jobs. Run the following in each
checkout. Use the same
compressed guest for the control and candidate. Compare the output
directories recursively, then run the [pool matrix and comparison](../../../../benches/crypto/lean-vm/fixture/README.md#run-a-fixed-arrival-pool)
with the candidate.

```bash
G="$D/first/guest.deflate"
for scheme in xmss sphincs; do
  corpus="$D/xmss.bin"
  if [[ $scheme == sphincs ]]; then corpus="$D/distinct"; fi
  taskset -c 0-7 "$F" --scheme "$scheme" --prover fast --guest "$G" \
    "$corpus" "$D/check-$scheme" 8 1 32 100 500 --diagnostics
  (cd "$D/check-$scheme" &&
    sha256sum {1,32,100,500}/{expected,proof}.bin recursive.bin false-value.bin | sha256sum)
done
```

On the baseline use its own `fixture/worker.py`, the same guest and each
500-row corpus with `--workers 8 --count 32 --batches 3` and
`--count 500 --batches 1`. Add `--count 100 --batches 3` for XMSS.
The set of distinct (raw, claims, proof) SHA-256 triples equalled the set
in the qualified trials. Sorting the unique triples lexicographically
and hashing one per line (lowercase hexadecimal, one space between
fields, LF after each line) gives
`9082a679bea036ce7ba1754c2fddf2c86ead3f4ac89dc87e3dff896de0d7931e`.

Candidate checks used the build environment above and the same fast
executable for the two real-pipe suites.

```bash
export RUSTFLAGS='-C target-cpu=native'
cargo metadata --manifest-path "$M" --format-version 1 --locked --offline --features fast-prover >"$D/meta.json"
cargo test --manifest-path "$M" --workspace --release --locked --offline --features fast-prover
cargo test --manifest-path "$M" -p lean-vm-fixture --release --locked --offline
cargo clippy --manifest-path "$M" -p lean-vm-fixture --release --locked --offline \
  --features fast-prover --all-targets --no-deps -- -D warnings
for prover in stable fast; do
  taskset -c 0-7 python3 -B "$B/fixture/check_worker.py" "$F" "$G" \
    "$D/distinct" "$D/xmss.bin" --prover "$prover"
done
taskset -c 0-7 python3 -B "$B/fixture/worker.py" "$F" xmss "$D/xmss.bin" \
  --guest "$G" --workers 8 --count 100 --batches 3 --check-rejection --retain-heap
taskset -c 0-7 python3 -B "$B/tuning/allocators.py" "$F" "$G" \
  "$D/distinct" "$D/xmss.bin" --paired --rounds 1 --warm 1
```
