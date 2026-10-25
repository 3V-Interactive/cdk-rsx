# Matched larger workload qualification

Run both implementations through `bench/chat-rsx` and `bench/fourcans-rsx`, using
the same pinned PocketIC16 server and normal replica limits. Complete the actor
correctness and small-load gates first. Record canonical Wasm, source/build,
server and active harness hashes in every result. Preserve failures and partial
drains; a finite arrival-window rate is not a sustainable throughput claim.

## Fourcans

Two topologies use 8 and 16 processing cells on one application subnet. Peers
wrap around the entire group. Both use the original weighted heavy mix: twelve
Fanout roots, one Relay, one Scheduled and one Child. Offer 1,000 root ingress
updates per simulated second for 30 rounds of 600 ms, then drain completely.

Use 1,024 frames/batch, 1,900,000 batch bytes, a 500M cooperative instruction
budget, 4,096 logical calls and 40 Reactor callback units. Native physical
handler capacity remains the source runtime's separate fixed setting. A matching
run has exactly 18,000 roots, 1,200 child workflows, 594,000 completed visits,
180,000 logical endpoint deliveries and 27,600 permanent blocks, regardless of
how many physical batches it needs. The original acceptance checks reconcile
each cell, verify canonical payloads and certified block hashes, assert exact
acknowledgement accounting, and inspect actual execution completion timestamps.

Example, from `rrt/bench/fourcans-rsx`:

```sh
TAKT_BUILD_DIR=/path/to/artifacts bun bench/benchmark.mjs \
  --build-manifest=/path/to/manifest.json --workload=heavy --canisters=8 \
  --rates=1000 --arrival-rounds=30 --round-ms=600 --batches=1024 \
  --budget=500000000 --concurrency=4096 --callbacks=40 --max-rounds=1000 \
  --results-dir=/path/inside/rrt/tmp/results
```

Repeat with 16 cells and with the other artifact. Report arrival-window
throughput with backlog at both boundaries, full-drain throughput, physical
batches, latency, cycle debits, memory and all correctness outcomes separately.

The separately labelled reduced-budget qualification uses 5M on both
implementations. The frozen source's original 1M failure and the 2M partial
attempt on PocketIC16 remain recorded, not replaced.

## Chat

Use the original 8 application subnets × 8 canisters, 100,000 populated users,
2,000 channels, seed 42, 128-byte message bodies and 95% channel / 5% DM mix.
Use 1,024 frames, 1.9MB batches, 500M cooperative instructions, 4,096 logical
calls and the historical 130 Reactor callback units. Send individual
authenticated user ingress updates; do not replace them with bulk application
requests. Retention and sender-copy rules remain unchanged.

First run 250 offered messages/s/subnet for 40 warmup and 80 measured rounds of
333 ms, then drain. This is 79,920 admissions across all 120 arrival rounds.
The historical 3,000/subnet target has 959,040 admissions; attempt it only after
the lower rate and resource capacity pass. Run both languages with identical
parameters, including an untimed populated setup and the same outside-interval
memory snapshots.

```sh
node bench/benchmark.mjs --users=100000 --subnets=8 --canisters-per-subnet=8 \
  --channels=2000 --rates-per-subnet=250 --round-ms=333 \
  --warmup-rounds=40 --measure-rounds=80 --max-drain-rounds=300 \
  --batch-items=1024 --batch-bytes=1900000 --instruction-budget=500000000 \
  --concurrency=4096 --callbacks=130 --payload-bytes=128 --seed=42 \
  --build-dir=/path/to/artifacts --results-dir=/path/inside/rrt/tmp/results
```

Population and load are distinct. Record users, memberships, channels and bytes
before load, and record retention evictions and sender DM copies in addition to
unique destination commits. Report finite-window qualification independently
from successful eventual drain.

## Resources and unavailable counters

Keep large sessions sequential while local disk is constrained. Stop and remove
their owned temporary state after results are saved. Logical Wasm allocation
includes the Rust runtime's reserved address prefix; it is not resident RAM or
live application bytes. Report Wasm artifact bytes separately from management
memory metrics. Do not infer full instruction totals from cycle debits or from
the Motoko-only RTS counters. See `workload-instruction-observation.md` for the
remaining asynchronous observer coverage gap.
