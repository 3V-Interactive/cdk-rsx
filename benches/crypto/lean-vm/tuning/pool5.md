# Measure native leanVM pools at a fixed signature rate

Use [pool.py](pool.py) with `--rate` for pre-signed inputs. It starts fresh
fast-prover processes, warms each process, meters individual records and
checks every complete reply. [compare_pool.py](compare_pool.py) pairs
reports by filename. The [legacy matrix](../fixture/README.md#run-a-fixed-arrival-pool)
still takes `--period-ms` and `--jobs` and uses positional directories in
the comparator. Its 500-record rotation measures a different workload.

## Run matched trials

Use Linux with cgroup v2, a systemd user manager, glibc and Python 3.11+.
Build both [ordinary fast workers](../fixture/README.md#start-with-one-proof)
for this host. Clear allocator overrides. Set `BASE` and `CANDIDATE` to the
executables, `G` to the same compressed guest, and `C` to a read-only raw
signed corpus. Keep all four files unchanged. Record the SHA-256 pins
`BASE_SHA` and `CANDIDATE_SHA` from the builds before the run.

Select one logical CPU per physical core. The mask must contain exactly
`--processes × --threads` distinct cores. The driver partitions the sorted
mask into contiguous groups of that many threads and shares the mask with
its children. Pinning does not reserve the machine. Run one scope at a time
and adjust the example CPU numbers to the host topology.

From the repository root, this example uses the same inputs for each pair,
reverses arm order on the second pair and changes the slice between pairs.

```bash
set -euo pipefail
source tools/env.sh
T=benches/crypto/lean-vm/tuning
python3 -B -m unittest discover -s "$T"
D=$(mktemp -d "$PWD/tmp/lean-pool.XXXXXXXX")
mkdir "$D/base" "$D/candidate"

run_pool_trial() {
    local arm=$1 worker=$2 trial=$3 offset=$4
    systemd-run --user --scope --quiet -p MemoryMax=10240M -p MemorySwapMax=0 -- \
        taskset -c 0-7 python3 -B "$T/pool.py" "$worker" "$G" "$C" \
        --scheme xmss --size 256 --processes 2 --threads 4 --rate 875 \
        --seconds 600 --warmup 4 --offset "$offset" --policy retain \
        --budget-mib 10240 > "$D/$arm/$trial.json"
}
run_pool_trial base      "$BASE"      1 0
run_pool_trial candidate "$CANDIDATE" 1 0
run_pool_trial candidate "$CANDIDATE" 2 526080
run_pool_trial base      "$BASE"      2 526080
run_pool_trial base      "$BASE"      3 1052160
run_pool_trial candidate "$CANDIDATE" 3 1052160

python3 -B "$T/compare_pool.py" --disjoint \
    --arm base "$BASE_SHA" "$D/base" \
    --arm candidate "$CANDIDATE_SHA" "$D/candidate" > "$D/paired.csv"
```

For a single build, use one `--arm`. For shorter screens replace
`--seconds 600` with `--groups 12` to offer **12 groups in total**.
Test 1 × 8, 2 × 4 and 4 × 2 with the same eight CPUs, then use twelve
CPUs for 3 × 4. Keep each configuration under its own matching filename.
Choose `default` for standard glibc, `retain` for the worker's single-arena
retained heap or `compact` for standard glibc with `--low-memory`.
Both the driver and all workers share the required 10 GiB cap with swap
disabled. Each invocation needs a fresh scope for the kernel peak.

## Size the corpus

Use complete 1,966-byte XMSS or 5,718-byte SPHINCS records in
[worker format](../fixture/README.md#pipe-contract). `--offset` is the
zero-based starting **record**. The first `--warmup` groups are separate
from the timed work. The default is one per process. A nonzero warm-up
must cover every process. Use `--warmup 0` for a cold screen and label it
accordingly. No slice wraps. The JSON `next_offset` is the first unused
record. Separate independent files can each start at zero.

* For any size N from 1 through 500, allocate N times the sum of warm-up
  and timed group counts. Three timed groups alone need 768 records at
  N256 or 1,500 at N500.
* With `--seconds S`, the timed count is `ceil(S × rate / N)`. At 875/s
  for 600 seconds, 525,000 scheduled records fall before cutoff. The last
  of 2,051 groups takes another 56 records after cutoff. All 525,056 count
  towards drained work. Four warm-up groups bring each slice to 526,080
  and three slices to 1,578,240 records.
* For `--size burst --groups K`, offer K groups of 32, one group of 500
  per process, then K more of 32. `--bursts R` repeats this sequence on
  the same processes at the same continuous rate. Reserve
  `32 × warmup + R × (64 × K + 500 × processes)` records.

Before setup the driver streams a digest of the entire file and checks
the selected slice for repeated XMSS public key and leaf pairs or repeated
SPHINCS claims. It releases that identity set before proving. During timing
it reads each due record, hashes the forming group and retains only offsets,
digests and timing metadata for queued jobs. Dispatch reads the group again
without moving the arrival cursor. The client reconstructs the exact claims
and checks the complete reply. The ordered sink retains checked receipts
for out-of-order results. Memory for the plan and report grows with group
count. The driver never signs records. Ensure the generator uses disjoint
one-time leaves across all source files.

## Interpret the report

`--rate` is an integer from 1 through 1,000,000 across all processes. Record
i is due at `floor(i × 1,000,000 / rate)` microseconds from the timed start.
The producer continues when all workers are busy. It records actual read
times and catches up to the original schedule after delays. Inspect
`arrival_lag_max_us` in each row for the largest such delay. No modeled
fill time enters the measured latencies.

| JSON field | Meaning |
| --- | --- |
| `first_us`, `formed_us`, `formation_us` | Actual first and last record times and their difference |
| `arrival_us`, `queue_us` | Scheduled last record and delay from that deadline until the client starts the request |
| `service_us`, `hold_us` | Request through checked reply, then time through hashing and ordered delivery |
| `latency_us`, `first_latency_us` | Ordered delivery minus the scheduled last record or the actual first record, respectively |
| `scheduled_in_window`, `formed_in_window`, `arrived_in_window` | Scheduled full groups, actually formed groups and actual individual records by cutoff |
| `delivered_in_window`, `delivered_sig_in_window` | Ordered groups and their signatures delivered by cutoff |
| `completed`, `drain_us`, `unresolved`, `timeouts` | Total ordered groups, time past cutoff, planned groups still missing and timeout count |
| `group_cpu_s`, `work_cpu_s` | Cgroup CPU including the driver and summed worker CPU from Linux process ticks, both after warm-up through drain |
| `group_cpu_ms_per_sig`, `worker_cpu_ms_per_sig` | Each timed CPU cost divided by all timed signatures, including the final complete group |
| `cgroup_peak_bytes`, `drain_bytes`, `idle_bytes`, `after_release_bytes` | Kernel peak including setup and charged file cache, then charges after drain, after 200 ms idle and after clean exits |

The CSV gives nearest-rank p50, p95, p99 and maximum in milliseconds.
`cutoff_sig_s` uses only signatures delivered by cutoff. `delivered_sig_s`
uses all completed signatures over the longer of the window and time to
last ordered delivery. For a group count the window lasts one signature
interval beyond the final scheduled record, rounded up to microseconds.
Cold setup, warm-up, idle, release, signing, networking and IC calls are
outside timed CPU and latency.

`queue_bins` groups 100 ms samples into ten-second intervals through
cutoff, including a final partial interval. Depth counts groups due but
yet to start. Age measures the oldest such deadline. Each bin records
mean, maximum and ending depth and age. `queue_trend` fits ordinary
least-squares slopes of the bin means against bin end times, in groups/s
and microseconds/s. Fewer than two bins give no slope. Inspect the time
series alongside the slopes. Samples can miss short spikes.

The driver samples summed worker RSS about every 10 ms. Shared pages can
appear multiple times. For repeated bursts, `burst_samples` also records
RSS and cgroup charges immediately after the final ordered delivery of
each sequence. `outstanding` counts later dispatched jobs still awaiting
delivery. The CSV compares RSS at the first and last boundaries with zero
outstanding work and leaves the change blank if fewer than two qualify.

The comparator requires the same JSON filenames in every arm. It checks
worker pins, guest, corpus, slice, policy, limits, rate, affinity and
schedule. For each matching input it compares SHA-256 digests of the raw
records, exact claims and proof, response lengths, cycles, memory and
table heights, including warm-up. It rejects missing jobs, inconsistent
timing, timeouts and incomplete shutdown. A single arm can validate
accounting but needs a matching reference arm for independent proof-byte
comparison. `--disjoint` also rejects overlapping offsets in the same
corpus and repeated whole input groups within an arm. Omit it for
deliberate replays across screening configurations.

For sustained runs supply the original files as well. With `--disjoint`,
add one `--corpus FILE` per file. The comparator pins each digest, reads
each used group at its recorded offset, reconstructs the canonical claim
bytes and checks every XMSS key and leaf or SPHINCS key and message
across the whole arm, including warm-up. For example, for three independent
files sharing one candidate directory, use

```bash
python3 -B "$T/compare_pool.py" --disjoint \
  --corpus "$I/xmss-trial-1.bin" --corpus "$I/xmss-trial-2.bin" \
  --corpus "$I/xmss-trial-3.bin" \
  --arm candidate "$CANDIDATE_SHA" "$D/candidate" > "$D/replayed.csv"
```

This checks the supplied benchmark population. A real signer still needs
independent rollback protection and exclusive ownership of every leaf.
