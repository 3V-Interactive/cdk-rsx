# Harbor Forum with the current SDK — 22 October 2026

[Full operation, page-fee, latency, memory and upgrade tables](evidence/sdk-2026-10-22/report.md)
compare the freshly measured RSX app with unchanged recorded Rust heap, Rust stable
structures and Motoko controls from 21 October. The population is 10,000 users,
64 categories, 10,000 topics, 100,000 posts and 300,000 likes. Business API,
operation samples, returned digests and final logical state match.

| Complete workload, M instructions | Rust heap | Rust stable structures | Motoko | RSX Nyxus |
| --- | ---: | ---: | ---: | ---: |
| Five-call discussion interaction | 53.764 | 18.995 | 30.121 | 10.807 |
| Content audit | 121.128 | 533.366 | 1,687.105 | 155.019 |
| Topic reconciliation | 45.728 | 114.240 | 947.031 | 36.413 |
| Author rollup | 78.996 | 223.213 | 2,093.188 | 74.104 |

RSX uses fewer complete instructions in 24 of 25 ordinary phases and two of
three heavy operations. Stable structures wins category creation; ordinary heap
wins the content audit. Against the previous RSX SDK, 22 measured sequences
improve and seven regress, including all three heavy operations. Their exact
costs remain in the full tables rather than being hidden by the other controls.

This compares complete applications and compilers: RSX uses wasm64 and bounded
Wire, upstream Rust uses wasm32 and Candid, and Motoko uses Candid/EOP. Heap state
is deliberately lost on upgrade; the three persistent implementations retain it.
Cross-date host RPC timings are weaker evidence than matched instructions.

The accepted SDK is Main `d69f9fce`, with the exact measured c5 source relationship
recorded in [the source mapping](evidence/sdk-2026-10-22/accepted-source-mapping.json).
[Compact receipts](evidence/sdk-2026-10-22/new-receipts.json.gz) preserve 1,782 new
execution summaries and matched outputs; the
[portable verifier](evidence/sdk-2026-10-22/verify-receipts.py) also checks 7,116
existing historical/prior-RSX rows without Wasm, caches or the SDK worktree.
The full raw replay and rebuilding still require the ignored original artifacts.
This application run is independent of the [SDK qualification](../sdk-runtime-2026-10-22.md).
