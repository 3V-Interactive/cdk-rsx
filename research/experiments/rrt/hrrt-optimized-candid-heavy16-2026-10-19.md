# Optimized public Candid on the complete HRRT heavy workload

The archived optimized Candid implementation improves the matched sixteen-canister
HRRT workload. It is a qualified adoption candidate; moving it into active SDK
dependencies and testing persistent RRT remain separate integration work.

The selected control already uses upstream Candid 0.10.38. The earlier
[size experiment](../../research/experiments/2026-10-17-candid-wasm-size/README.md)
had not changed production dependencies. Candidate
`d5bba17e1baeb71870d2a104a561d4d051f38030` selects that experiment's exact runtime
and derive sources from `ee0667f9c45e900da62ad4934123e78959b7a6ed`, without changing
application code, Wire, the allocator, scheduling or workload settings. All 42
vendor files match the archived revision. The only build-input changes relative
to the selected HRRT control are its manifest and lockfile.

| Complete workload metric | Upstream Candid control | Optimized Candid | Change |
| --- | ---: | ---: | ---: |
| Returning-entry instructions | 185,574,923,298 | 158,387,471,906 | −14.65% |
| Ordinary cycles charged | 554,473,040,958 | 502,357,495,306 | −9.40% |
| Simulated completion | 54 rounds / 32.4 s | 53 rounds / 31.8 s | −1 round |
| Endpoint deliveries/s | 5,555.56 | 5,660.38 | +1.89% |
| Blocks/s | 851.85 | 867.92 | +1.89% |
| Admission-to-completion p50 / p95 / maximum | 6 / 16.2 / 24 s | 4.8 / 14.4 / 22.8 s | All improve |
| Physical batches | 2,291 | 2,448 | +157 |
| Logical Wasm memory after completion, all 16 | 277,938,176 B | 239,534,080 B | −13.82% |
| Plain ordinary Wasm file | 2,634,349 B | 2,462,214 B | −6.53% |

Instructions sum the complete successful update, global-timer and SDK callback
entries, including the small observer overhead and IC memory-tracking charges.
They exclude queries, uncommitted trapped executions and replica-only work.
Cycles come from the separate ordinary run. Both candidate runs have identical
sampled placement, final state and completion; neither has a maintenance tail.
Logical memory is the allocated linear-memory extent, not live objects or RSS.
Initial logical Wasm allocation is identical at 23,068,672 bytes across all 16.
Rates use simulated 600 ms rounds, not host wall time or mainnet throughput.

The public `start` entries fall from 78.252B to 45.746B instructions (−41.54%).
Receive entries rise by 3.737B and reply callbacks by 1.645B, with more batches;
the complete workload still saves 27.187B. These are whole-entry changes, not
an isolated attribution to header caching. The candidate combines shared decoder
boundaries, compact type descriptors, immutable labels, primitive-element
handling and immutable header reuse. Internal Reactor messages and blocks still
use the unchanged Wire codec.

Both runs finish 18,000 roots and 1,200 children, 594,000 workflow visits,
202,800 attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 frames.
All 1,024 block samples and all 16 certified tips through block 1724 pass. There
are no traps, rejected admissions, pending callbacks or unfinished transport
work. The fresh public DID is byte-identical to the control. Canonical plain
building took 55.37 seconds; 315 archived/current/Git input hashes and the
observer's unchanged original bodies passed independent review.

The native SDK codec test also passes. Earlier codec conformance and quota
coverage is recorded in the source experiment; this heavy run does not replace
those tests or qualify arbitrary handwritten `CandidType` implementations.
Cached tuple schemas must be independent of mutable runtime state. Parsed-header
reuse is bounded and checks the current input and limits; values, cursor and
quotas are fresh per decode. Typed metadata can accumulate across compiled
schemas. No custom `CandidType` implementation occurs in this HRRT application.

Evidence is summarized in
[qualification/optimized-candid-heavy16-2026-10-19/summary.json](qualification/optimized-candid-heavy16-2026-10-19/summary.json).
Raw runs remain under `rrt/tmp/perf-round8/hrrt-historical-candid-tail-full-{ordinary,observer}-16`.
The independent review is
`rrt/tmp/perf-round8/hrrt-historical-candid-driver/independent-heavy16-review.json`,
SHA-256 `297adbc4a0e3d0afff606ca46140ae223e97ebc3aec37db50fdaa4617296eefb`.
Ordinary Wasm SHA-256 is
`f40a980fa5c68ec209dbb2dfc00a07a65ea21dfdbe4e254a5f2c3fd460fd140d`;
observer Wasm is
`658dc5892288155bf53fd1621226bbc706f253e12997d686f9036dc59b73d11d`.

The result supports adoption for HRRT. It does not establish persistent RRT
performance, safe Store upgrades or package usability outside the patched
experiment workspace. Those are the next integration checks. HRRT itself
continues to have no supported persistence or upgrades.
