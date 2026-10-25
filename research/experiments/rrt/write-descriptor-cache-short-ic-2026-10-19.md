# Descriptor admission reuse: provisional short IC screen

The isolated fixed-cache candidate finishes the matched short workload in **17
rounds versus 20**, with **12.39% fewer complete-entry instructions**. Root selected
the next qualification gates. This provisional screen is not a canonical build,
full-workload result, lifecycle gate or overall SDK nonregression claim.

Both ordinary and observed variants finish exactly 1,920 workflows, 59,400 visits,
18,000 logical deliveries, 2,760 blocks and 36,000 wire frames. All event, transport,
physical-call, scheduler-permit and callback tails are zero. There are no traps,
ingress rejections or failed workflows/calls. Existing ordinary canonical-block
and certificate checks pass.

| Metric | Phase-four control | Fixed descriptor cache |
| --- | ---: | ---: |
| Complete returning-entry instructions | 109,746,636,650 | 96,153,737,275 (−12.3857%) |
| Ordinary IC cycle charges | 243,800,592,020 | 215,850,080,116 (−11.4645%) |
| Feed plus drain rounds, ordinary/observer | 20 /20 | 17 /17 |
| Simulated workload milliseconds | 12,000 | 10,200 |
| Physical batches, ordinary/observer | 525 /525 | 471 /471 |
| Ordinary p50 completion milliseconds | 9,600 | 6,600 |
| Ordinary p95 /maximum milliseconds | 10,800 /10,800 | 7,800 /9,600 |
| Returning observed entries | 3,324 | 3,184 |

Counter0 covers complete returning entry bodies, including receive, timer,
self-call, reducer/block, workflow, ACK and callback work, plus the matched small
observer overhead. Ordinary cycle charges are separate IC accounting. Neither
native host timings nor cycle charges are relabeled as instruction counts. The
short scheduling trace does not establish full-workload ranking.

Source is frozen `5388e6d2`, applied alone to phase-four main `e44b8efd`; it includes
no Cell value-root or NativeMap change. The one lazy 64-entry descriptor cache
retains 18,432 bytes/alignment 8 and adds 8 inline bytes. The native and Wasm64 builds
both evaluate explicit layout assertions. Every cache hit retains the normal full
identity, owner, liveness and storage checks; end-of-scope finalization remains in
place. The unsafe Memory authority boundary is explicit. See the
[native and source review](write-descriptor-cache-2026-10-19.md).

The provisional builder skips native interface compilation and reuses the saved
canonical DID. All seven qualified phase-four control artifacts verify. The
original 328-input frozen manifest is preserved: 323 unchanged hashes remain,
with five exact root-reviewed runtime/test-only authority exceptions recorded
with old/new hashes and reasons. Endpoint, DTO, codec, serializer, JSON/generator,
Cargo and feature inputs remain frozen. All 362 candidate source guards stay
unchanged through compilation, preparation and execution. A selected candidate
still needs fresh canonical native DID equality.

The build took 356.635 seconds with 16 jobs, exclusive native-chat-target and both
Cargo content-freshness settings. Its target was released to the SDK gate owner.
Ordinary and observed candidate processes took 14.978 and 15.115 seconds; these
shared-host wall times are separate from simulated IC time and not an isolated
host speed comparison.

The ordinary artifact SHA-256 is
`01c17aff9a0a41ea9b9fa9072b6eac04681706ce73574744079a68f084f3eac1`;
observer SHA-256 is
`ef5c592d60f1dcec7720f8b7f68127ea3879d1236effd10682d2210468475f7d`.
The unchanged instrumenter preserves all original function bodies, data/memory,
table and import definitions. Its binary and 16 recorded harness/instrumenter
source hashes match the prior control review.

The [packet](qualification/write-descriptor-cache-short-ic-2026-10-19/receipt.json)
contains raw controls/candidates, artifact markers/manifests, source guards and
exceptions, verbose build provenance, exact commands, observer structural proof,
work/tail/count audits and comparison. Native evidence remains separate at
`b4b963e8`, with its missing indexed source archive added by `5664c844`. The later
[matched full-eight comparison](write-descriptor-cache-full8-ic-2026-10-19.md)
reuses the same ordinary and observer Wasms and confirms the ranking; broader
SDK qualification remains on hold.
