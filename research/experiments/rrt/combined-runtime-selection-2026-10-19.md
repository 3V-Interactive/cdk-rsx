# Select the combined runtime by complete-workload measurements

The selected source is `91db23333443401defd6c1fcf86d3695e06f7312`, merged by
`d5a32689`. It keeps optimized public Candid, adds one controlled bounded Wire
decoder, and selects the successful HRRT receive and admission changes. Persistent
RRT keeps its existing admission queue. The full combination was slower there;
we measured both components separately before choosing. No region allocator,
tracing replacement, old queued-byte converter or alternative decoder is added.

HRRT's 335 compiled inputs are byte-identical between the qualified combined
source `5c5ca0b7` and selected `91db2333`. RRT's selected artifact was freshly
built from `91db2333`. The [evidence packet](qualification/combined-runtime-2026-10-19/README.md)
preserves the exact sources, measurements, independent reviews and rejected cells.

## Selected complete heavy16 results

The control is the previously merged [optimized Candid runtime](optimized-candid-adoption-2026-10-19.md),
not the earlier stock-Candid experiments. Both runtimes use the same 16-canister
topology, seven workflow graphs, 30 arrival rounds at 1,000 roots/s, 600 ms rounds,
500M turn budget, concurrency 4,096, batch limit 1,024/1.9 MB and 40 callbacks.
Completion includes normal publication-tail rounds; no forced cleanup is added.

| Complete workload | Candid control | Selected combination | Change |
|---|---:|---:|---:|
| RRT instructions | 531,854,008,571 | 528,372,160,621 | −0.655% |
| RRT ordinary cycles | 1,252,184,855,820 | 1,244,167,836,886 | −0.640% |
| RRT ordinary primary + publication rounds | 86 + 2 | 84 + 2 | −2 rounds |
| RRT p50 / p95 / maximum latency | 32.4 / 45.0 / 48.0 s | 31.8 / 43.8 / 47.4 s | All improve |
| RRT post-tail logical Wasm bytes, fleet | 17,811,111,936 | 17,827,889,152 | +16 MiB |
| HRRT instructions | 158,386,064,097 | 149,790,695,594 | −5.427% |
| HRRT ordinary cycles | 502,226,541,408 | 484,114,070,808 | −3.606% |
| HRRT ordinary primary + publication rounds | 53 + 0 | 52 + 0 | −1 round |
| HRRT p50 / p95 / maximum latency | 4.8 / 14.4 / 22.8 s | 4.8 / 13.8 / 23.4 s | P95 improves; maximum worsens |
| HRRT post-tail logical Wasm bytes, fleet | 239,468,544 | 239,861,760 | +384 KiB |

| Matched runtime | Instructions | Complete simulated time | Endpoint deliveries/s | Blocks/s |
|---|---:|---:|---:|---:|
| Selected persistent RRT | 528.37B | 51.6 s | 3,488 | 535 |
| Selected heap-only HRRT | 149.79B | 31.2 s | 5,769 | 885 |
| Matched Motoko | 202.44B | 30.0 s | 6,000 | 920 |

Each arm completes 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000
endpoint deliveries, 27,600 blocks and 360,000 Wire frames. All 1,024 sampled
producer-byte/block checks pass; all sixteen certified tips finish at 1,724.
Domain, transport and callback-permit tails are empty, with no reported traps or
ingress failures. HRRT remains nonpersistent and does not support KEEP upgrades.
These are simulated PocketIC workload rates, not mainnet capacity estimates.

Instructions cover complete successful returning Wasm entries: generated wrappers,
allocation/drop, IC memory tracking and the small observer overhead. They exclude
queries, uncommitted traps and replica-only scheduling. Cycles come from ordinary
artifacts separately. Logical Wasm memory is committed/reserved IC capacity after
administrative inspection, not live objects, garbage volume or host RSS.

HRRT ordinary and observer placement matches exactly. Selected RRT has matching
aggregate rounds, batch count, latency and final per-canister state, but intermediate
round rows and primary certified prefixes differ. Its independent audit retains
those differences; both normal publication tails reach every required final tip.
Do not describe this RRT pair as identical execution placement.

## Why RRT does not take the admission change

These four cells share optimized Candid. The admission-only cell uses the preceding
published decoder as an experimental control; it is not a second product runtime.

| RRT cell | Frozen source | Complete instructions | Complete rounds | p50 / p95 / maximum |
|---|---|---:|---:|---:|
| Selected Candid control | `553d134d` | 531,854,008,571 | 88 | 32.4 / 45.0 / 48.0 s |
| Direct Wire only — selected | `91db2333` | 528,372,160,621 | 86 | 31.8 / 43.8 / 47.4 s |
| Immediate admission only | `14ac8f9c` | 525,688,625,519 | 87 | 33.0 / 45.0 / 48.0 s |
| Direct Wire + immediate admission | `5c5ca0b7` | 523,687,752,996 | 92 | 34.2 / 46.2 / 51.6 s |

The full combination minimizes instructions among these RRT cells, but finishes
four rounds later than the control and worsens every latency statistic. Direct
Wire alone improves instructions, completion and latency together. Admission-only
also grows fleet logical capacity by 31 MiB; the full combination grows it by
27 MiB. All cells complete the same required work. Differences in batching,
allocation history and budgeted scheduling interact; the measurements do not
isolate a single cause or justify summing component gains.

## What changed

The local `cdk-rsx-ic-wire` fork keeps the encoder, bounded visitor, byte/node/depth
limits, method identity, direction and complete consumption. It removes the
decoded-value reserialization comparison and permits borrowing through
`Deserialize<'de>`. Controlled producers still emit deterministic bytes, retained
requests keep their exact bytes, and host qualification checks sampled blocks.
Alternate valid encodings are accepted. There is no internal Candid fallback or
strict-decoder alternative. Fork licenses and original source hashes are retained.

HRRT borrows received routes and bodies during synchronous decoding. Accepted
messages acquire individual owned `Rc` values before the argument buffer dies;
no borrow crosses a callback or await and no whole batch stays pinned. Final
operation bytes now allocate outside the codec scope. This changes allocation
lifetime and placement as well as avoiding intermediate owners. Relative to the
Candid control, receive entries save about 8.247B instructions, public start saves
0.010B, timers save 0.815B and outgoing callbacks increase 0.510B. The complete
workload improves 8.595B. These are entry categories, not isolated semantic costs.

HRRT also immediately starts an eligible coordinated request when logical capacity
exists and its older FIFO is empty. Exact request/attempt/deadline identity is
published first; Reactor keeps physical permits and actual sends. Synchronous
errors use the current inline budget. Persistent RRT's original queued admission
remains in place. There are no Store layout, allocator, root-contract or ownership
changes in the selected runtime. Persistent head access and publication remain
separate future optimization work.

## Qualification and fixes

The combined source passed 10 bounded-Wire tests, 82 HRRT Reactor/Takt tests,
110 RRT Reactor/Takt tests and two borrowed-lifetime compile-fail examples. These
include the subsequently rejected RRT admission experiment; its nine new tests
are not part of selected RRT. Selected RRT restores the previously qualified
Reactor/Takt source, and its exact artifacts pass the complete heavy workload.

A native allocator test assumed an enormous valid allocation must return null.
The release optimizer removed the allocation and its null branch. A test-only
opacity correction (`1f79ac3c`, merged as `1daee8f5`) preserves the real call and
failure branch; all 14 CDK tests pass, including original-owner and byte-preservation
assertions. Disassembly and the failed run remain recorded. Production allocator
code is unchanged.

The populated SDK screen passes 96 measured intervals / 856 updates at sizes
100 and 100,000. Every complete sample matches the Candid control exactly,
including instructions, cycles, outcomes, state and memory. All 418 input hashes
match selected source. The unchanged codec lifecycle inputs also match selected
source: await, interleaved query/traps, allocation pressure, fallback, realloc,
drop and changed-binary KEEP pass. KEEP occurs after pending work drains; this
does not preserve an active future or HRRT's heap through upgrade.

The initial Takt lifecycle host used depth 2 to encode its expected scalar,
below Wire's existing minimum of 3. The encoder is byte-identical to upstream.
Host-only fix `4545c53c` (merged as `240d5aa9`) corrects that test budget, retaining
the original failure. All sixteen checks pass against the combined artifacts.
The exact selected-source Takt gate also passes all sixteen checks against four
fresh canonical variants, with 610 inputs unchanged and an independent audit.
That proof is recorded separately in the evidence packet; it is not inferred
from the earlier admission-enabled build.

Canonical builds use pinned `nightly-2026-10-15`, checksum/content Cargo freshness,
exclusive target leases and fresh native interfaces. Original-body proofs and
independent IC reviews cover the measured artifacts. Active standalone benchmark
and fixture locks resolve the local Wire fork without registry version changes;
native and wasm64 full locked offline metadata and the SDK build policy pass.
This is focused integration qualification, not a rerun of every Store or collection
API test. Historical formatting limitations remain in the Candid qualification.
