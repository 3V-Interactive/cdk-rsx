# Merged Heavy16: instruction cutoff versus IC time slicing

The selected benchmark default is **timer-backed Reactor at 500M**, following
the [heartbeat comparison](../../2026-10-20-reactor-heartbeat/budget500m/README.md).
The no-cutoff experiment below uses **3.67% fewer instructions than 500M** and
**0.16% fewer than 1.5B**, but completes later than either. This is one run per
setting, not evidence of a universal optimum. Explicit `--budget=unlimited`
selects `u64::MAX` in the existing scheduler setting. No guest rebuild or schema
change was needed for these runtime settings.

| Complete workload, including ordinary maintenance | 500M threshold | 1.5B threshold | No Reactor cutoff |
|---|---:|---:|---:|
| Instructions | 387,047,832,983 | 373,417,518,523 | 372,832,180,081 |
| Included heap-page instructions | 70,438,560,000 | 55,584,320,000 | 53,822,880,000 |
| Residual after heap-page component | 316,609,272,983 | 317,833,198,523 | 319,009,300,081 |
| Cycle debit | 957,056,854,988 | 919,446,112,728 | 919,078,512,045 |
| Primary + maintenance rounds | 61 + 1 | 65 + 0 | 69 + 0 |
| Complete simulated time | 37.2 s | 39.0 s | 41.4 s |
| Endpoint messages / complete simulated second | 4,838.71 | 4,615.38 | 4,347.83 |
| Blocks / complete simulated second | 741.94 | 707.69 | 666.67 |
| Root receive-to-completion p50 / p95 / max | 19.8 / 26.4 / 30.0 s | 12.0 / 22.8 / 32.4 s | 13.8 / 24.6 / 35.4 s |
| Admission queue delay p50 / p95 / max | 0.6 / 1.2 / 2.4 s | 1.2 / 3.0 / 4.8 s | 1.2 / 3.6 / 5.4 s |
| Mean ingress instructions, all 18,000 requests | 1,127,883.06 | 1,069,529.04 | 1,043,149.40 |
| Mean ingress accessed / dirty 64 KiB regions | 8.0794 / 5.7509 | 7.5574 / 5.5427 | 7.3956 / 5.3737 |
| Physical application calls | 2,531 | 1,708 | 1,791 |
| Scheduler turns | 726 | 486 | 440 |
| Allocated Wasm bytes after drain, all 16 canisters | 655,753,216 | 644,415,488 | 632,356,864 |

Compared with 500M, disabling the cutoff reduces heap-page charges 23.59% and
physical application calls 29.24%, while the residual instructions rise 0.76%.
Against 1.5B, heap-page charges fall 3.17%, residual instructions rise 0.37%, and
physical calls rise 4.86%. Scheduling changes batch sizes and memory reuse, so
this does not isolate each effect. Repeated physical executions pay for pages
again; a DTS continuation belongs to the same execution. Residual includes
system calls and other metered work, not just CPU computation. Cycles are
separate from instruction limits. Logical Wasm capacity is not live payload or
resident RAM; stable capacity totals 1,048,576 bytes in each run.

All three settings complete exactly 18,000 submitted roots, 1,200 children,
594,000 visits, 202,800 attempts, 180,000 endpoint messages, 27,600 blocks and
360,000 accepted frames. No ingress rejection, trap or reoffered frame occurs.
The harness verifies 1,024 typed block samples and all 16 certified tips through
block 1,724. Workflow/transport queues drain and every canister reports zero
pending Store reclamation. The unlimited run records zero Reactor
instruction-budget yields. Batch limits, callback permits and driver readiness
remain unchanged; removing the instruction cutoff does not remove those limits.

Root latency starts when the request executes inside the canister: it includes
the durable admission queue but **excludes waiting in the IC ingress queue**.
All 18,000 roots are included. These are not client submission-to-completion
quantiles. A long sliced execution can delay later ingress entry; the current
harness does not persist a submission timestamp per request. The full completion
interval does include ingress processing. A shorter final interval does not
imply that the typical request finishes earlier.

## IC limits and what was measured

DTS was enabled, benchmarking instruction-limit overrides were disabled, and no
replica instruction overrides were supplied. The local application-subnet
configuration uses **2B instructions per slice and 40B per update message**.
There is also a 4B per-thread round budget. DTS suspends and resumes the same
message; it does not commit each slice, interleave another update into that
canister, or renew the message's total allowance. If metering detects exhausted total message
instructions, execution fails. Callbacks also support DTS, with a cleanup reserve affecting
their usable budget. See [IC source review](unlimited/ic-dts.md).

The host trace reports completed executions, not individual suspension/resume
events. An entry above the nominal slice size is not alone proof of a pause:
page charges can overshoot a metering checkpoint near completion. We therefore
report this as a run with **DTS enabled and no cooperative Reactor cutoff**,
without inventing a slice count. The existing server exposes no pause counter
through its public metrics routes. The no-cutoff choice is supported for this
measured workload; it is not a guarantee that arbitrarily large synchronous
work can finish within the IC's finite message budget.

## Reproduction and evidence

All three use Wasm
`325e1dbab236f5028cc44cd7c5530facf08edbdeb339c4e3e3f545523f4b16d4`
and PocketIC server
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
The same 16-canister, 30 × 600 ms arrival schedule submits 1,000 requests/s with
concurrency 4,096, 1,024 frames / 1,900,000 bytes per batch and 40 callback units.
Only the configured instruction threshold changes. The unlimited measurement
passed `--budget=18446744073709551615` before the equivalent CLI alias and
default were added. Its guarded host inputs stayed unchanged throughout the
161.76-second host run. Host wall time is not simulated IC completion time.
The threshold is cooperative: the largest 500M entry used 511,871,021
instructions, for example.

The [500M/1.5B audit](independent-review.json) and
[no-cutoff audit](independent-unlimited-review.json) verify raw trace hashes,
page-charge totals, completed work and cleanup closure. All ingress entries
still access and dirty exactly one mapped PageLog payload page; additional
whole-call pages are outside that queue payload. The mapping is supported by
source layout and observed rollover, not a separate pointer-tagging instrument.

Complete native traces count finished replicated updates, timers and callbacks,
including normal cleanup and publication. Setup, queries and later management
inspection are excluded. Throughput uses the full completion interval, including
maintenance, rather than only the primary interval or arrival window.

Run `python3 verify.py` to check all three raw trace archives, exact work,
identical artifact/server/configuration except budget, and complete cleanup.
It regenerates [summary.json](summary.json). The 1.5B input reuses the prior
packet without duplicating raw data. `500m/raw-location.json` and
`unlimited/raw-location.json` pin the other raw result and trace paths.
