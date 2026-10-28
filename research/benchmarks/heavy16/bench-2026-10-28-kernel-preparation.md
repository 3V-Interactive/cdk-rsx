# Kernel preparation — 28 October 2026

The selected allocator/kernel changes preserve Nyxus performance and make Hylix
slightly cheaper in instructions, faster to finish, and smaller in stable
capacity. Empty Hylix slabs can now serve other size classes. Store creation no
longer scans live directory entries, and Minima's Hylix image grows in bulk.
The [experiment](../../experiments/2026-10-27-kernel-preparation/README.md)
explains the implementation and rejected trials.

| Complete Heavy16 metric | Nyxus control → final | Hylix control → final |
| --- | ---: | ---: |
| Replicated instructions | 91,443,115,478 → 91,443,118,419 (+2,941) | 369,549,382,483 → 368,554,918,082 (−0.2691%) |
| Included heap page instructions | 47,635,120,000 → same | 51,906,080,000 → 53,246,880,000 (+2.58%) |
| Simulated duration | 29.4 s → same | 39.0 s → 36.6 s (−6.15%) |
| Root p95 latency | 12.6 s → same | 28.2 s → 26.4 s (−6.38%) |
| Workflow p95 latency | 11.4 s → same | 27.0 s → 25.2 s (−6.67%) |
| Physical peer calls | 2,434 → same | 2,009 → 2,160 (+7.52%) |
| Cycles | 364,593,142,956 → 364,593,148,838 | 915,498,714,840 → 914,959,909,099 (−0.0589%) |
| Grown fleet Wasm capacity | 269,484,032 B → same | 269,484,032 B → same |
| Grown fleet stable capacity | 0 B → same | 273,940,480 B → 245,039,104 B (−10.55%) |

Hylix's higher heap fees and call count are real tradeoffs. Its complete
instruction total still decreases; cycle cost is nearly flat. Subtracting heap
fees does not isolate CPU work: the remainder also contains stable-memory fees,
API work and copying. Capacity means grown memory, not live payload or RSS.
Latency summaries cover their recorded samples; they are not retained individual
latency distributions or a mainnet throughput claim.

Both arms complete the same 18,000 roots, 1,200 children, 594,000 steps,
202,800 task attempts, 180,000 endpoint messages, 27,600 dispatches and
360,000 Wire items. There are no rejected ingress, failed workflows, reoffered
frames or traps. Queues and physical slots drain; the auditor verifies 1,024
sampled canonical blocks.

## Selection and exact scope

The initial Hylix reuse implementation passed correctness but increased
instructions by 35.57%. Bounded decoded metadata and batched publication reduced
that regression to 21.97%. Both performance candidates were rejected. The final
version also reuses validated headers by full allocation identity, invalidating
them before free and updating them on resize. Misses retain canonical slab and
header checks; deallocation still validates through canonical allocation state.
The directory's compact root representation restores its 64-byte allocation
footprint without truncating slot or generation values.

Final SDK: `b0fb29b2b99a7ea7b86408a11d6d219c7a5d45da`.
Measured application source: harness
`f90b228eba1a33effbd6b37a6f408f963c849d5f`.
The unchanged controls are the final artifacts from the
[previous composition qualification](bench-2026-10-27-sdk-composition.md),
SDK `931f8c8087fa15cfeab56eb2f3979f7010e3f06d` and harness
`4c91209e5d87503079b728e98dfcabe0a194378e`.

Final Nyxus prepared Wasm is byte-identical to the already measured compact
directory candidate (`cefe6a3` SDK). Its complete executable SHA-256 is
`f18512904eb1128a03337827c5042a2b73002561b42fa7f74808f75533107cde`.
The original measurement remains labelled R2; final R3 reuses it through
[explicit byte-equivalence evidence](evidence/2026-10-28-kernel-preparation/performance/rrt-byte-equivalence.json).
It is not a new run or a relabelled source cohort. Hylix was measured directly
from the final R3 artifact. Public Wire JSON/TypeScript remain byte-identical
to the controls.

The compiler, flags, physical build paths, frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`,
topology and workload settings match: sixteen same-subnet canisters, thirty
600 ms arrival rounds at 1,000 roots/s, 500M turn budget, concurrency 4,096,
forty callbacks and 1,024-item / 1,900,000-byte batches. Totals include completed
replicated executions and ordinary maintenance. Discarded queries, aborted DTS
attempts and scheduler-only accounting are separate. Host wall time is not IC
latency. One matched simulator pair supports these observations.

## Correctness and evidence

The final SDK suite passes 1,013 tests, with ten existing ignored tests;
RRT/RRts pass 275/264 tests and the fixture workspace passes fifteen.
The instrumented Hylix cohort passes 86. Cases include cross-class reuse,
coalescing, stale-header imitation, counter sealing, partial IO failure,
read-only boundaries, cache collisions, callback loans and sparse addresses
near 500 GiB. Sparse native tests do not establish an actual 500-GiB install.
Minima's focused tests check one physical grow for a large fresh extent,
fragmented reuse and generation exhaustion; no Minima instruction speedup is
inferred from the Heavy16 workload, which uses plain Hylix backing.

All 33 final actual-target checks pass: populated composed Minima/Hylix KEEP,
owner-local conversion, stable-image query purity, rejected contracts,
update/late-upgrade rollback, Store retirement/refill through KEEP, and both
whole applications' drain/rejection/continuation/fresh-work checks. These are
matching-kernel wasm64 upgrades, not old-SDK migration or cross-compiler proof.

The benchmark source stays pinned to isolate SDK changes. Current native
workspaces additionally include the independently added Keccak dependency and
refreshed lockfiles; this report does not claim IC performance for those newer
crypto changes.

[Independent review](evidence/2026-10-28-kernel-preparation/reviews/final-evidence.md),
[comparison](evidence/2026-10-28-kernel-preparation/comparison.json) and
[capture index](evidence/2026-10-28-kernel-preparation/capture-index.json) preserve
original source/artifact identities, guarded receipts and rejected candidates.
Full binaries and raw traces remain at their recorded local paths; the compact
copies are not a standalone replay bundle. General kernel migration is not implemented, and no production freeze is
declared.
