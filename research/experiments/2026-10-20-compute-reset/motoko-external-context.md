# Independent Motoko comparison context

The latest completed matching Motoko Heavy16 found in the read-only campaigns is
`d2a3e491` from `/srv/shared/code/rrt-perf4-20261020/evidence/combined-heavy`,
measured at 2026-10-20 10:06:53 UTC. It uses **118,380,625,057 instructions** and
49 rounds. Current qualified RRT `1c6cb9d1` uses **115,088,475,392**, or **2.781%
less**, also in 49 rounds. Keep frozen `4b161464` as the separately labeled
controlled reference. The [audit receipt](motoko-external-context.json) retains
the earlier observations and adds exact latest paths, hashes and qualification.
No neighboring files, processes, builds or runs were changed.

| Matched complete-work observation | Current RRT | Latest external Motoko | Frozen controlled Motoko |
| --- | ---: | ---: | ---: |
| Wasm | `1c6cb9d1` | `d2a3e491` | `4b161464` |
| Finished replicated instructions | 115,088,475,392 | 118,380,625,057 | 144,741,895,464 |
| Included page instructions | 65,656,640,000 | 66,394,800,000 | 73,756,800,000 |
| Complete rounds | 49 | 49 | 47 |
| Admission-to-completion p50 / p95 / maximum | 4.8 /11.4 /18.6s | 4.8 /11.4 /19.2s | 4.8 /10.8 /19.8s |
| Fleet grown Wasm capacity | 257 MiB | 3072 MiB | 3072 MiB |

The latest Motoko result's additional submission-to-admission distribution is
1.200000044 /1.200000044 /1.800000044s; submission-to-root-completion is
6.000000044 /12.600000044 /20.400000044s. These cover all 18,000 roots and include
IC ingress scheduling. RRT's receipt-to-admission and receipt-to-root-completion
fields exclude the IC ingress queue and are different clocks. The table uses
the matching admission-to-completion distribution for all 19,200 workflows;
it was independently reconstructed from every saved execution timestamp pair.
The 44ns tail in the external submission distributions is below the recorded
JavaScript millisecond-to-nanosecond conversion precision, not measured
submicrosecond latency. Heap capacity is neither live payload nor resident RAM.
Latest Motoko RTS heap bytes are 770,318,248 including uncollected garbage;
stable-memory capacity is not recorded by this result.

Latest `d2` qualification checks all 16 raw/gzip trace hashes, 32,022 finished
rows, range bounds, dirty subsets and exact 80,000-times-access-plus-dirty
accounting. Replicated entries total 30,772; 1,250 observer queries are excluded.
The page component is included once, and RTS lifetime instruction totals are a
different metric. All 49 diagnostic rounds contain exactly one explicit tick.
Matched settings remain 16 same-subnet canisters, thirty 600ms arrival rounds,
1,000 roots/s, 500M budget, concurrency 4096, callbacks 40, batch 1024/1.9MB, normal
replica limits and DTS. The public and internal wire is ICWire.

Independently checked final work is 19,200 workflows, 594,000 visits, 202,800
attempts, 180,000 deliveries, 360,000 accepted/offered frames and 27,600 blocks.
There are no ingress/deferred rejections, traps, reoffers or duplicate frames;
workflow waits, transport queues, physical calls, permits and ready work drain.
All sixteen saved certified tips are 1724. The harness reports 1,024 typed block
sample checks; this review verifies their report/source evidence and final
publication snapshots rather than reconstructing absent individual block bytes.
The trace stops after operational drain before final inspection; this read-only
review adds no maintenance ticks.

The source audit verifies all 104 archived application/library inputs and all
37 selected changed-source pins against the clean selected `icwire-api` forks.
Measured heads are compiler `4a61b8ac`, plugins `3dd5eaba`, Takt `c4e1b82c`,
Reactor `048844da` and Rechain `fc595802`. Current Takt `58cef19e` differs only
in research reports, with measured production source unchanged. These selected
forks are distinct from the standalone `/srv/shared/code/takt` checkout.
Compiler SHA `181de990…` and RTS SHA `169fc03c…` match the measured build.
The newer changes include compact integer arithmetic, an object-field probe,
typed ICWire projections, native Map extrema, scalar Takt capture/addressed-reply
lookup, Reactor budget/loop access and the Rechain prepared-commit FIFO. They are
source/compiler changes, not a rerun of `6453098c`. Newer dirty codec-level
experiments were found but have no completed matching Heavy16 result.

Fourteen completed matching perf4 reports were inventoried; none reports fewer
instructions than `d2`. Its public-Candid counterpart `2429145b` reports
125,605,188,389/48 rounds, and the compiler-field ICWire lane `96b60326` reports
123,387,006,126/47. The fresh perf4 baseline `0e985f51` reports 127,384,763,390,
but one saved certified tip is 1721 rather than 1724 despite its passing host
status. It is not complete-publication-qualified by our criterion and does not
replace the frozen control.

The previous perf3 observations remain historical context:

| Observation | Wasm | Instructions | Rounds |
| --- | --- | ---: | ---: |
| Baseline, public ICWire | `beb2a809` | 131,454,382,535 | 47 |
| Baseline, public Candid | `5d976549` | 138,725,725,367 | 48 |
| Combined, public ICWire | `6453098c` | 119,726,838,457 | 49 |
| Combined, public Candid | `4a04419b` | 127,528,498,257 | 48 |
| Address-equality candidate, ICWire | `1af075c9` | 123,801,082,763 | 47 |

All five earlier runs passed the recorded work/trace checks with sixteen tips 1724.
They use earlier compiler/plugin/library revisions; the perf3 baseline changes
21/104 source files relative to frozen `4b16`, and its combined lane additionally
changes engine/runtime/coordination and generated targets. Latest comparisons
use the new measured source above. Measurement/source qualification is not a
complete proof of compiler semantics, changed-Wasm upgrades or failure recovery.
The external host/codec adapter differs and replica profiling is disabled;
observer queries are excluded in both runtimes. RRT's separate native,
actual-IC lifecycle and callback qualification remains in its own receipts.
