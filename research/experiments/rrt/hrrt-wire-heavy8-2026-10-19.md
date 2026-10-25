# Heap HRRT with Wire: matched heavy eight-canister result

Replacing internal Candid/CandidX with native `ic-wire` reduces HRRT's complete
returning-entry instructions by **37.93%**. Ordinary completion falls from 67 to
62 simulated rounds. Persistent RRT improves separately by **15.50%**; its
[report](ic-wire-heavy8-2026-10-19.md) preserves that comparison.

| Heavy Four8 | Before Wire | With Wire | Change |
| --- | ---: | ---: | ---: |
| HRRT whole-entry instructions | 314,069,012,312 | 194,932,653,844 | −37.93% |
| Ordinary feed + drain rounds | 67 | 62 | −5 rounds |
| Ordinary charged cycles | 807,919,309,677 | 557,849,018,287 | −30.95% |
| Physical peer batches | 1,011 | 1,268 | +257 batches |
| Admission-to-completion p95 | 24.0 s | 21.0 s | −3.0 s |
| Packaged ordinary Wasm file | 3,363,443 bytes | 2,630,846 bytes | −21.78% |
| Actual Bun-gzip installation bytes | 802,402 bytes | 660,117 bytes | −17.73% |

Fewer total instructions do not imply fewer messages: HRRT sends more physical
batches in this run. The unchanged 500-million-instruction turn budget now needs
no continuation self-call; work instead completes through existing timer and
callback entries. This is the complete codec change, not an isolated serializer
microbenchmark or an independent claim about each entry category.

| Same heavy workload | Complete instructions | Ordinary rounds | Deliveries/s | Blocks/s |
| --- | ---: | ---: | ---: | ---: |
| Persistent RRT with Wire | 548.10 billion | 114 | 2,632 | 404 |
| Heap HRRT with Wire | 194.93 billion | 62 | 4,839 | 742 |
| Motoko control | 192.09 billion | 54 | 5,556 | 852 |

HRRT is now **1.48% above Motoko in instructions**, but remains slower in
simulated completion and throughput. These are feed-plus-drain rates at 600 ms
per round, not mainnet TPS predictions. Motoko retains its original Candid and
CandidX bytes; the Rust internal byte-format change was explicitly requested.
Application work, topology and configured budgets match. Motoko reports its RTS
lifetime mutator-plus-GC counter; Rust sums complete successful returning-entry
Counter0 observations. Neither is a conversion from cycle debits or a claim to
include scheduler-only native work.

Both Rust arms finish exactly 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 deliveries, 27,600 blocks and 360,000 wire items. There are zero ingress
rejections, traps, retries or unresolved transport/callback tails. All 512 block
samples pass typed canonical decoding and independent parent/hash/certificate
checks. Each candidate's ordinary and observer placements agree; the independent
review recomputes all 120 per-canister entry-counter deltas and callback closure.

For HRRT, `start` contributes 88.10 billion instructions, receive 29.26 billion,
ordinary reply callbacks 28.28 billion and the timer executor 48.53 billion.
These include allocation, destruction, serialization, executor work and IC memory
tracking. They are not fixed per-call base charges. The eight canisters' aggregate
allocated Wasm length after drain is 279,773,184 bytes; stable memory is unused.
Allocated lengths are neither live payload bytes nor host RSS.

The measured HRRT runtime is `230e996d`, using the `codec-locality` feature;
the previous heap control is `070c67b0`. HRRT has ordinary heap state, **no
persistence or supported upgrades**, and no archive fleet or Reader. It is an
experimental comparison, not a replacement for persistent RRT. Public endpoints
still use Candid; Reactor frames, inner messages, SDK timer messages and Rechain
payloads use Wire. There is no old queued Candid reader or conversion.

The [compact evidence packet](qualification/hrrt-wire-heavy8-2026-10-19/receipt.json)
preserves all four exact raw runs, three independent reviews, build/observer
receipts and all 270 frozen source inputs. Binary artifacts remain externally
pinned rather than duplicated. The failed initial deep-path launch submitted no
IC work and stays separate from the authoritative `ordinary2` run.

The path-only `hrrt/` import at `250e5d0c` does not merge the experimental branch's
shared SDK history. Its own
[index](../../hrrt/qualification/icwire-heavy8/receipt.json) records the initial
comparison; the packet additionally accounts for the subsequent private archive
upgrade hook and one manifest EOF cleanup. All 14 differing guarded inputs are
listed. The only changed HRRT Rust input is the disabled diagnostic self-call
conversion; the private archive hook is outside the heap application. No new
benchmark result is claimed for the integrated checkout. Both imported workspaces
resolve full locked offline metadata. Chat, further lifecycle runs and broad SDK
benchmarks remain outside this heavy-only iteration.

The remaining persistent RRT gap is substantial: 407.27 billion instructions
occur in its Reactor continuation entries. Its ingress total is much closer to
heap HRRT. Heap HRRT does its turn work in timer and callback entries instead;
entry labels alone do not identify matching internal phases. This identifies
where to profile next; it does not attribute the difference to ownership or any
single Store operation.
