# Rechain V3 record hooks: matched Heavy16 qualification

The V3 artifact passes the complete ordinary Nyxus Heavy16 workload. It costs
**3.22% more replicated instructions**, with unchanged simulated progress,
latency, calls and grown memory capacity. This is measured overhead for the new
record/header contract, not a throughput improvement.

| Complete workload metric | Recorded V2 baseline | V3 candidate | Change |
| --- | ---: | ---: | ---: |
| Replicated instructions | 91,443,118,419 | 94,384,309,408 | +3.22% |
| Included heap-page instructions | 47,635,120,000 | 47,464,000,000 | -0.36% |
| Charged cycles | 364,593,148,838 | 370,475,530,816 | +1.61% |
| Simulated duration, ms | 29,400 | 29,400 | unchanged |
| Primary / complete rounds | 48 / 49 | 48 / 49 | unchanged |
| Root p95, ms | 12,600 | 12,600 | unchanged |
| Workflow p95, ms | 11,400 | 11,400 | unchanged |
| Physical cross-canister calls | 2,434 | 2,434 | unchanged |
| Grown fleet Wasm bytes | 269,484,032 | 269,484,032 | unchanged |
| Grown fleet stable bytes | 0 | 0 | unchanged |

Both runs complete exactly 18,000 roots, 1,200 children, 19,200 workflows,
594,000 graph steps, 202,800 task attempts, 180,000 endpoint deliveries,
27,600 business dispatches and 360,000 Wire items. Neither rejects an admission,
traps or reoffers a frame. All ordinary queues/physical slots drain; the final
block of every canister is certified. The typed verifier checks 1,024 sampled
canonical action bodies, while Node independently checks V3 body/header BLAKE3
and IC certificate trees. Work counters at rounds 10, 20, 30 and 40 also match
exactly. These graph steps and dispatches are not DEX order actions.

The settings remain 16 same-subnet canisters, 30 arrival rounds of 600ms,
1,000 offered roots/s, 500M turn budget, concurrency 4,096, 40 callback permits,
1,024-item/1.9MB peer batches, ordinary replica limits and DTS. Both use the same
PocketIC executable and complete native memory tracing. The V3 chain uses the
default identity record transform and public disclosure policy; this does not
measure high-volume blinded/private hooks, archives or Reader replay on the IC.

## Separate query and replicated accounting

The complete V3 trace has 25,091 replicated entries: 21,292 updates cost
78,067,703,278 instructions, 3,292 reply callbacks cost 15,987,288,839, and
507 global timers cost 329,317,291. Their sum is the replicated total above.
Heap-page instructions are already included and must not be added again.

Separately, **19,181 nonreplicated queries cost 8,871,033,289 instructions**,
versus 8,719,716,313 in the baseline (+1.74%). The primary interval alone has
762 queries / 377,155,310 instructions, identical to the baseline; later
readback/certification observations explain the broader query interval. There
are zero inspect executions in the recorded window. These query/inspection
figures are excluded from replicated totals and cycles comparison.

The primary replicated sum is 94,382,334,288 over 48 rounds, averaging
1,966,298,631 finished-entry instructions per round across the fleet. The
replica-profile endpoint is unavailable in this run, so an exact peak round
budget is not reported. Finished entries omit aborted DTS attempts and
scheduler-only accounting. Memory figures are grown logical capacity, not live
payload or RSS. Simulated latency/throughput are not mainnet predictions.

## Exact sources and closure

| Input | Identity |
| --- | --- |
| V2 artifact | `870bd05c00d98bb29c09634be687e2d2a381c9d6ea7c7882a2f3ba9a580ab4c3` |
| V3 artifact | `e43ac3a97b15cec41e0aeb2a741bb2e9aafcf671903d42ee3c3d9680ddce9abd` |
| Shared PocketIC | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| SDK source | `84bfeb47f509230d073338d75b64bf7e91497359` |
| Candidate source closure | `f65f90d61ed8451db76526e17957a97544069b808f756d42d6ab36b7fb5d752d` |
| Candidate result | `db32e2c3645adf3d82fe3c41e478c93536453d5d8745b732984a537844914b8e` |
| Candidate audit | `a1db7241aa4285e72aa1ee5e4601a5f8855931ab03fdeb23e5598dce8a655531` |

The candidate freezes factory base `bfd3d926037cd00b2ba6f3183a58615ba190d010`
plus captured changes in a separate source copy; it is not a claim that this
base commit alone contains the feature. Canonical build and host-run guards
both report unchanged inputs. The full copied-source receipt additionally
binds 4,414 files / 75,872,032 bytes with copy digest
`1648d75defcaa0c131aa5202f2a2eaf409e59b37d427050d1520910081ff82d1`.
The historical baseline retains its own
[pinned V2 audit](evidence/2026-10-28-compatibility-tooling/rrt/heavy16-audit.json)
and parser; no compatibility branch was added to current RRT.

An owned supervisor used a fresh RAM-backed PocketIC, journaled exact HTTP
request/response bodies, and deferred instance deletion until the official
auditor passed. Its explicit wall bound was 600s. The ordinary runner completed
in 512.29s; the supervisor exited successfully in about 524s. Only then was the
instance deleted, PocketIC joined with exit 0, and every owned worker verified
gone. [Closure](evidence/2026-10-29-rechain-record-hooks/ownership/closed.json)
and [release approval](evidence/2026-10-29-rechain-record-hooks/ownership/release-approved.json)
preserve the exact owner PIDs/start times and auditor hash. No failed world was
erased. Actual `/storage` reports `ram_backed:true` under `/dev/shm`.

The previous host duration was 478.97s. RAM mode, the HTTP journal/proxy and
concurrent host build work differ, so this is not a disk/RAM speed comparison.
The full qualification exceeded the two-minute optimization-loop target; no
work or ordinary limits were reduced to fit it. This passing workload does not
qualify Showtime's 20k useful order actions/s, approximately 2s execution,
50k resting orders, browser mesh or 10k-user acceptance requirements.

[Compact evidence](evidence/2026-10-29-rechain-record-hooks/capture-index.json)
binds reports, canonical metadata, ownership and trace indices.
[Comparison](evidence/2026-10-29-rechain-record-hooks/comparison.json) and
[API totals](evidence/2026-10-29-rechain-record-hooks/api-totals.json) preserve
exact calculations. Executable bodies, raw trace shards, frozen source and the
1.27GB HTTP journal remain at the hash-pinned
[local references](evidence/2026-10-29-rechain-record-hooks/local-references.json);
this compact packet is not a standalone reproducible build/trace archive.
