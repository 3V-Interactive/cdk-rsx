# Merged packed ingress and deferred cleanup: Heavy16

The merged implementation lowers mean single-request ingress instructions by
**24.85%** and complete Heavy16 instructions by **1.99%** against the previous
deferred-ingress vector. Both runs use the same **1.5 billion instruction Reactor
turn threshold** and complete the same business work. This compares the combined
PageLog, deferred Store cleanup and timer-recovery changes, not PageLog alone.

| Measurement | Previous deferred queue | Merged implementation |
|---|---:|---:|
| All 18,000 ingress entries, mean instructions | 1,423,248.79 | 1,069,529.04 |
| Mean ingress heap-page instructions, included above | 1,393,493.33 | 1,048,004.44 |
| Mean ingress accessed / dirty 64 KiB regions | 10.0224 / 7.3963 | 7.5574 / 5.5427 |
| Complete workload instructions | 380,981,619,659 | 373,417,518,523 |
| Included heap-page instructions | 59,219,200,000 | 55,584,320,000 |
| Residual after heap-page component | 321,762,419,659 | 317,833,198,523 |
| Complete cycle debit | 934,985,236,195 | 919,446,112,728 |
| Primary + maintenance rounds | 66 + 1 | 65 + 0 |
| Complete simulated time | 40.2 s | 39.0 s |
| Root receive-to-completion p50 / p95 / max | 12.0 / 23.4 / 33.6 s | 12.0 / 22.8 / 32.4 s |
| Queue-delay p50 / p95 / max | 1.2 / 3.6 / 9.6 s | 1.2 / 3.0 / 4.8 s |
| Allocated Wasm bytes after drain, all 16 canisters | 645,660,672 | 644,415,488 |

There is one measurement per artifact. Instructions include every completed
replicated update, timer and callback in the workload and its ordinary maintenance
tail. They exclude setup, queries, later management inspection and scheduler-only
accounting. The heap-page component is already part of instructions; the residual
also includes system-call and other metered costs, not just CPU computation.
Wasm capacity is not live payload or resident RAM. Stable capacity totals
1,048,576 bytes in each run.

Both runs submit 18,000 individual ingress requests, complete 19,200 workflows,
594,000 visits, 202,800 attempts, 180,000 endpoint messages and 27,600 blocks.
They offer and accept 360,000 frames, verify 1,024 typed block samples and all
16 certified tips through block 1,724, with no traps, rejections or unfinished
transport. The new run also explicitly observes **no pending Store reclamation
on all 16 canisters**. The older control did not expose that observation; its
ordinary maintenance tail is not proof of equivalent physical cleanup.

The independent review checked every one of the 18,000 ingress trace rows: each
accesses and dirties exactly one queue payload page, following its local request
ordinal divided by 371. Pages 36, 37, 38 and 39 each serve 371, 371, 371 and 12
requests per canister. This mapping combines the source geometry with observed
page transitions; it is not pointer-level instrumentation. The queue writes its
page-local count and one whole record on the same aligned page.
Whole ingress additionally accesses stack, SDK/runtime state and Store
authority; the table does not describe a one-page endpoint. See the
[layout review](../layout-review.md) and the separate lifecycle packet for
geometry, stale bindings, rollback and changed-binary KEEP qualification.

Configuration: one application subnet, 16 canisters, 30 arrival rounds at 600 ms,
1,000 roots/s, concurrency 4,096, 1,024 frames / 1,900,000 bytes per batch and 40
callback units. The cooperative 1.5B threshold is checked before the next driver
step and can be exceeded by that step; it is not an IC hard limit. PocketIC uses
the same pinned `1fc9e6f5…` server with complete native tracing. Host run time was
172.75 s, distinct from simulated time.

Control Wasm: `e7ce653406253061a016abe08aa7d079c09efe220c819cffb50277196276e8f4`.
Candidate Wasm: `325e1dbab236f5028cc44cd7c5530facf08edbdeb339c4e3e3f545523f4b16d4`.
The candidate's 690 source inputs match Git `f451c7fe` and remained unchanged
during its 153.15 s canonical build. Main's subsequent changes add documentation
and the collection's actual IC fixture, without changing the measured production
implementation.

[Independent IC audit](independent-review.json) verifies the source and artifact
hashes, all 16 raw traces, page charging, completed work and cleanup closure.

Run `python3 verify.py` to verify raw trace hashes and page accounting, compare
exact completed work and recompute [summary.json](summary.json). Raw result and
trace archives are referenced by path and hash from each `raw-location.json`;
they are committed once under the page-locality runs directory. Build receipts,
source hashes and the artifact manifest are in `build/`; binaries are not copied
into this packet.

One unimplemented follow-up is notifying admission readiness only when pending
work changes from zero to one. Current ingress calls `Lease::changed` after every
accepted request, revisiting scheduler state even while the driver is already
ready. Source review finds no work, fairness or retry dependency on those repeated
wakes: each driver step publishes current readiness. The diagnostic cached
`scheduler.ready` backlog could lag until that step; `queuedRequests` remains
exact. This idea has not been implemented or measured in these results.
