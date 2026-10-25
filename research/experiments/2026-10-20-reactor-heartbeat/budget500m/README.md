# Heartbeat with a 500M turn cutoff

The requested **500,000,000 instruction soft cutoff** was passed to the same
heartbeat Wasm at installation. No recompilation or source change was needed.
This is still the separate heartbeat experiment, not a change to main's
scheduler or benchmark defaults.

At 500M, heartbeat used **4.16% more instructions and 18.84% more simulated
time** than heartbeat at 1.5B. Against the matched timer 500M control it saved
**0.31% instructions**, but took **32.26% longer**. Retain this evidence as a
scheduling tradeoff; reducing the cutoff did not improve this workload.

| Complete Heavy16 | Timer 500M | Heartbeat 500M | Heartbeat 1.5B |
|---|---:|---:|---:|
| Instructions | 387.048B | 385.831B | 370.417B |
| Included heap-page instructions | 70.439B | 68.705B | 53.075B |
| Remaining instructions | 316.609B | 317.127B | 317.342B |
| Replicated executions | 25,332 | 25,488 | 22,331 |
| Complete rounds | 62 | 82 | 69 |
| Complete simulated time | 37.2 s | 49.2 s | 41.4 s |
| Endpoint messages/s | 4,838.71 | 3,658.54 | 4,347.83 |
| Blocks/s | 741.94 | 560.98 | 666.67 |
| Root receipt-to-completion p50 / p95 / max | 19.8 / 26.4 / 30.0 s | 33.6 / 40.8 / 42.0 s | 16.8 / 24.6 / 34.8 s |
| Durable queue delay p50 / p95 / max | 0.6 / 1.2 / 2.4 s | 0.6 / 1.2 / 1.2 s | 0.6 / 3.6 / 3.6 s |
| Peer batch calls | 2,531 | 3,392 | 1,933 |
| Scheduler turns | 726 | 695 | 448 |
| Mean whole ingress instructions | 1,127,883 | 1,055,981 | 1,038,021 |
| Wasm capacity after drain, all 16 | 625.38 MiB | 597.44 MiB | 652.38 MiB |
| Stable capacity after drain, all 16 | 1.00 MiB | 1.00 MiB | 1.00 MiB |
| Observed cycles, separately | 957.057B | 955.395B | 908.317B |

All runs perform the same work: 18,000 individual ingress requests, 19,200
root/child workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint
messages, 27,600 blocks and 360,000 wire frames. There are no rejections,
observed traps or reoffered frames. Typed block sampling and all sixteen
certified tips pass. All workflow, transport, callback and observed reclamation
queues drain. The 500M heartbeat maintenance tail costs 15.24M instructions
across sixteen entries and is included above.

The smaller heartbeat budget produces 704 heartbeat entries, compared with 465
at 1.5B. Peer batches rise to 3,392 from 1,933. Included page charges rise by
15.63B, accounting for the increase in total instructions; the non-page
remainder falls slightly. Smaller turns create more independently charged
entries and change batching/scheduling. These observations do not establish an
isolated per-message scheduler fee. IC heartbeat eligibility also limits when
the next turn can run; it is not an immediate self-call continuation.
The largest finished heartbeat used 505,336,103 instructions, reflecting the
cooperative cutoff plus completion work rather than a hard 500M execution cap.

The benchmark still uses ordinary IC limits and DTS, not enlarged instruction
allowances. It offers 1,000 root requests/s for thirty 600 ms rounds, with the
same 16-canister topology, batch size/bytes, callbacks and concurrency as the
[1.5B experiment](../README.md). The table includes complete replicated entries
through cleanup and excludes setup and read-only diagnostic queries. Page
charges are included in instructions. Root latency excludes the IC ingress
queue. Capacity is grown memory, not live bytes. These are single matched runs,
not statistical averages over repeats. The host process took 156.73 seconds;
that is not the simulated workload time.

Candidate Wasm remains
`e18ec43f207b6199d901a330c1a89ad1098dacf880a29121c2ef2a878c018555`,
source `d52a47897b58b1b2f4145ee74cdf679e31737c27` on
`experiment/reactor-heartbeat-1500m`. The branch name records the original
experiment, not a hardcoded cutoff. Both heartbeat runs use the same qualified
build and pinned PocketIC server `1fc9e6f5…`; build/native checks were not rerun
for a runtime parameter. No new trap-injection or KEEP upgrade test is claimed.
The existing warmed idle result remains a separate 1.5B measurement.

[Raw locations and exact invocation](candidate), [summary](summary.json), and
[independent review](ic-review.md) preserve the evidence. Recompute with:

```sh
python3 research/experiments/2026-10-20-reactor-heartbeat/budget500m/verify.py
```

The live viewer is on **port 8090**, instance **17**, while the shared server
remains running.
