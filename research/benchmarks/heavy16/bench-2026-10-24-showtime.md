# Showtime SDK: complete Heavy16 and lifecycle qualification

Main runtime source `67ff7992` and its exact canonical image passed complete
actual-canister Heavy16 qualification. Against baseline `45d65cf5`, finished
replicated instructions increase by 6,118,300, **+0.006691%**, with identical
useful work, simulated latency, physical calls and logical memory capacity.
This is a small instruction increase, below the 0.5% comparison screen set
before measurement. The companion callback, timer and sparse memory32 gates
also passed.

The integration and actual-main builds produced different Wasm bytes. Each
image received its own complete run and audit; main's measured costs, page
counts, cycles, latency, executions, calls and capacity exactly match the
integration run. The [experiment record](../../experiments/2026-10-24-showtime-qualification/README.md)
and [portable receipt index](../../experiments/2026-10-24-showtime-qualification/evidence/index.json)
bind exact source/artifact identities and original receipt paths. The
[final qualification](../../experiments/2026-10-24-showtime-qualification/evidence/qualification-final.json)
and [actual-main comparison](../../experiments/2026-10-24-showtime-qualification/evidence/main-heavy16-comparison.json)
are preserved unchanged.

| Image | Source revision | Prepared Wasm SHA256 | Actual Heavy16 status |
| --- | --- | --- | --- |
| Baseline | `45d65cf59029da758f81ae0c5be5f003e1fac1fa` | `3a905f2a6dcc786c70818089a2da655ede1120364df83ea737478e97b8f6ccc3` | PASS |
| Integration | `e92bd87b56134cb425e1210cff67c46d3a251302` | `07af5609505b4e4b6494b02b904fb8df0a98386c181334aee0afa43e103a17bf` | PASS |
| Actual main | `67ff7992f6df427aad7dd74466d0f122766fe7e4` | `b8f7d3992a611f052a323ca0a8ccc4b2be2874e343c4fe2489594f8dc9a968ef` | PASS |

This is Nyxus RRT on wasm64: 16 canisters on one application subnet, 30 arrival
rounds at 1,000 requests/s and 600 ms/round, batch size 1,024, batch-byte limit
1,900,000, instruction budget 500,000,000, concurrency 4,096 and 40 callbacks.
The seven workflow graph sources are byte-identical. Builds use the pinned
`nightly-2026-10-15` compiler, canonical typed-root preparation, content
freshness, and PocketIC SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
All runs guard source inputs and audit the exact artifacts and complete traces.

| Complete run, including the normal maintenance tail | Baseline | Integration | Actual main |
| --- | ---: | ---: | ---: |
| Finished replicated Wasm instructions | 91,441,531,990 | 91,447,650,290 | 91,447,650,290 |
| Included heap page-access/dirty fees | 47,281,280,000 | 47,281,280,000 | 47,281,280,000 |
| Finished replicated executions | 25,091 | 25,091 | 25,091 |
| Physical transport calls | 2,434 | 2,434 | 2,434 |
| Primary + maintenance rounds | 48 + 1 | 48 + 1 | 48 + 1 |
| Complete simulated IC time | 29,400 ms | 29,400 ms | 29,400 ms |
| Fleet Wasm capacity after drain | 269,484,032 bytes | 269,484,032 bytes | 269,484,032 bytes |
| Fleet stable capacity after drain | 0 bytes | 0 bytes | 0 bytes |

Every run completed 18,000 root and 1,200 child workflows: **19,200 workflows,
594,000 steps, 202,800 task attempts, 180,000 processed endpoint messages,
360,000 Wire items and 27,600 block dispatches**. No ingress rejection, workload
trap or reoffered frame was recorded. The drained audit checks all 16 certified
tips through block 1,724 and decodes/verifies a 1,024-block canonical sample.
It does not claim to decode every one of the 27,600 blocks.

All recorded latency quantiles match exactly. Workflow admission-to-completion
p50/p95/maximum are 4,800/11,400/18,600 ms; root latency is
4,800/12,600/19,200 ms; admission queue delay is 600/600/1,200 ms. The instruction
increase comprises timer-executor entries (+3,335,528), `reactor_receive`
(+2,553,336), the callback aggregate (+228,796), and `start` (+640). Heap accessed
and dirty-region counts match. Observer instructions remain separate:
8,706,780,754 → 8,706,794,194 (+13,440).

The companion actual-canister gates supplement this workload evidence:

- **Callbacks:** 15 checks on source `67ff7992`, prepared Wasm
  `e063548943db9e6329dafc0610335f430789aadc7c91aad752537402d7d3d8b7`.
  They exercise real reply/reject classification, malformed and oversized ACK
  retries with exact saved bytes, callback cleanup and permit release, native
  response limits and local cycle preflight, uncertain-work reconciliation and
  drained KEEP. IC logs confirm Reactor/native-mapper/handler trap counts
  **1/1/2**.
- **Timers:** five checks on that same probe image cover cancellation,
  physical callback lifetime, KEEP and terminal cleanup. IC logs confirm one
  one-shot timer trap during executor polling and one terminal rejection.
  Both log wrappers run after the ordinary local runner completes and shuts
  down; their assertions also run in an externally managed session.
- **Memory32:** seven actual-canister checks on the corrected fixture image
  `1c9a0b10f7a228ead54c08459717a13e5b61cba2fc94fb7f55fac6ff98d9d8de`
  reach **65,535 pages, 4,294,901,760 bytes (4 GiB − 64 KiB)**. They verify
  high-address windows, capacity rejection, trap rollback, exact-image KEEP,
  transient retirement and shared-run reuse. The initial sentinel payload is
  only 384 bytes. This is sparse address-cap/ownership evidence; dense 4 GiB
  payload behavior, touched memory and RSS are outside its scope.

The original memory32 negative used an ordinary allocation/deallocation pair
whose result Rust permits the compiler to elide or treat as infallible. Its
failure remains recorded. The corrected probe calls the existing
`RuntimeAllocator` implementation directly, exposes its attempted address and
requires strict rejection with address zero; that gate passed without an SDK
allocator change.

All qualification-owned servers and state roots were closed and both build
leases released. The canonical PocketIC pin, warm targets, caches and the
user's viewer remain preserved. Selected receipt copies are portable; the
large raw captures, source archives and executable artifacts remain local.

The Heavy16 measurement covers finished replicated Wasm entries and the normal
maintenance tail. Its trace contract omits aborted DTS attempts and
scheduler-only accounting. Logical capacity is separate from live payload and
host RSS; simulated IC time is separate from host wall throughput and mainnet
performance. Concurrent isolated probe/build activity also prevents a matched
host-throughput claim. RRts/Hylix and HRRT Heavy16, SYS_UNKNOWN timing,
`call_perform` failure, cancellation before first poll, bounded delivery tails
and application financial uncertainty are unproved by these runs. The
[measurement guide](../../../docs/benchmarks.md) defines the general method.
