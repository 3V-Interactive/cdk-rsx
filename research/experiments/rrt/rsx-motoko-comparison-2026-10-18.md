# First matched RSX/Motoko results

The first Rust Fourcans heavy smoke passes the same business, transport,
canonical-block, certificate and execution-latency checks as the fresh Motoko
control. Both drain in 13 simulated rounds. Rust currently uses more physical
batches and cycles in this small case. The larger eight- and sixteen-cell runs
also pass their checks, but expose a substantial stable-placement performance
gap. These results do not establish maximum throughput or full port qualification.

**Placement:** both current Rust applications construct their persistent modules
with `Storage::Stable`. Application and protocol payloads use stable collections;
Store metadata is retained and runtime indexes are transient heap structures.
Motoko uses its heap/EOP representation. This is not a retained-data RSX trial,
and the performance difference must not be attributed to the Rust language.
Stable-allocation ratios alone are not overall memory-efficiency ratios: the
implementations put their payloads in different memories, and logical reserved
lengths are not live payload or physically resident bytes.
The [placement experiment](rsx-placement-comparison-2026-10-18.md) uses the same
frozen source snapshot as these stable binaries, changing placement alone before
considering specialized native retained collections. Later mainline fixes belong
to a separately identified pair.

## Fourcans: four cells, one heavy mix

One application subnet; 60 root workflows plus four children; 1,980 graph visits;
600 logical endpoint deliveries; 92 permanent business blocks. Both use the same
PocketIC16 server, 600 ms rounds, 64 frames/batch, 1.9MB batch-byte limit, 1B
cooperative instruction budget, 512 logical calls and 40 Reactor callback units.
All 92 canonical blocks are checked in this small case, along with published
certified tips, all 64 execution latencies, exact counters and drained queues.

| Metric | Fresh Motoko | Rust RSX |
| --- | ---: | ---: |
| Completed roots + children | 60 + 4 | 60 + 4 |
| Completed graph visits / endpoint deliveries | 1,980 / 600 | 1,980 / 600 |
| Business blocks | 92 | 92 |
| Total rounds / simulated time | 13 / 7.8 s | 13 / 7.8 s |
| Physical Reactor batch calls | 72 | 80 |
| Observed cycle debit | 6,609,791,606 | 14,416,462,302 |
| Completion latency p50 / p95 | 2.4 s / 7.2 s | 3.0 s / 7.2 s |
| Raw Wasm artifact | 4,205,827 B | 6,336,538 B |
| Logical Wasm after drain, all four cells | 39,059,456 B | 4,308,860,928 B |
| Logical stable after drain, all four cells | 37,748,736 B | 9,699,328 B |
| Failures / traps / pending work after drain | 0 / 0 / 0 | 0 / 0 / 0 |

Rust's logical Wasm allocation includes a 1GiB runtime address reservation per
canister. That is not 4GiB of live application data or resident RAM. Memory
snapshots occur outside measured load. Cycles are observed charging, not
instructions: Rust uses approximately 2.18× the cycles here, but no matching
whole-workload Rust instruction total is available yet. Timed workflow waits
also constrain this tiny run, so equal rounds do not establish equal capacity.

Raw results:
[Motoko](qualification/fourcans-motoko-final-small.json.gz),
[Rust](qualification/fourcans-rsx-first-small.json.gz).
Rust Wasm SHA-256:
`befd8f2fe910cb3cc9f10029a07a39b386bff9a06fc99c6408812bc1c9ef6d01`.
The [source snapshot metadata](matched-large-2026-10-18/rsx-first-baseline-source.json)
pins 566 local SDK/RRT files. It was captured after the Fourcans build and during
the chat build while those sources were frozen; it is not a retroactive claim
that the builder captured every input. External dependency bytes and outputs
are excluded; lockfiles are included. The compressed snapshot SHA-256 is
`d67b5364b554467392a299003d83e0b62e855103c5d0cf294e608ea1f3174466`.

Full Inspector graph/history parity and its dependent source tests remain
pending. Passing this benchmark does not mark those features implemented.
Five unchanged source actor checks that do not require the pending Inspector
pass: heavy mix accounting, sixteen-cell ingress distribution, continuous
arrivals, eight-cell graph execution, and unauthorized child-peer admission.
The other nine source cases were explicitly unrun in that selection, not
silently considered passing. The separately labelled 5M reduced-budget workload
also passes: Rust takes 21 × 100 ms rounds versus the Motoko control's 23, with
all 240 visits, expected receipts/counts and zero remaining permits. This small
case does not override the large-workload result below.

## Fourcans: eight cells, 18,000 roots

Both implementations pass the full matched heavy workload: 18,000 roots plus
1,200 children, 594,000 visits, 180,000 logical endpoint deliveries and 27,600
blocks. All 19,200 workflows succeed; all final queues drain with zero traps or
rejected admissions. The first stable RSX baseline is **7.44× slower** in
full-drain simulated time. This larger case exposes a substantial gap hidden by
the small smoke's fixed workflow waits.

| Metric | Fresh Motoko | First RSX stable baseline |
| --- | ---: | ---: |
| Full-drain logical endpoint deliveries/s | **5,555.56** | **746.27** |
| Total rounds / simulated time | 54 / 32.4 s | 402 / 241.2 s |
| Physical Reactor batch calls | 1,317 | 8,994 |
| Observed cycle debit | 590,236,335,972 | 4,283,553,810,217 |
| Completion latency p50 / p95 | 7.2 s / 15.6 s | 92.4 s / 210.6 s |
| Logical Wasm allocation after drain, all eight cells | 2,113,994,752 B | 8,726,773,760 B |
| Logical stable allocation after drain, all eight cells | 75,497,472 B | 781,713,408 B |
| Failed workflows / traps / final pending work | 0 / 0 / 0 | 0 / 0 / 0 |

The limits match: one subnet; 1,000 offered root ingress/s for 30 × 600 ms
arrival rounds; 1,024 frames/batch; 1.9MB batch bytes; 500M cooperative
instructions; 4,096 logical calls; 40 Reactor callback units. Both arrival
windows accumulate backlog, and the table includes the entire drain.

A separate read-only diagnostic snapshot during the Rust run found 2,825
instruction-budget yields across 2,833 scheduler turns, with no call failures
or duplicate frames. Those queries added no ticks or management calls and
straddled one existing benchmark round; they are not an atomic per-round
profile. They show the cooperative budget is frequently exhausted, but do not
identify which code consumes it. No full Rust instruction count is inferred.

Raw results: [Motoko](matched-large-2026-10-18/motoko-fourcans-8.json.gz),
[first stable Rust](matched-large-2026-10-18/rsx-stable-first-fourcans-8.json.gz),
[live diagnostic](qualification/fourcans-rsx-live-diagnostic.json.gz).
The Rust artifact is the same `befd8f2f…` binary and frozen source snapshot as
the small case above. Later fixes and placement experiments must be separately
identified and compared against their own matching stable build.

## Fourcans: sixteen cells, the same 18,000 roots

The second large pair preserves the same total workload and limits, spreading
the work over sixteen cells on one subnet. Both again complete all 19,200
workflows, 594,000 visits, 180,000 endpoint deliveries and 27,600 blocks. The
first stable RSX baseline takes **6.48×** the full-drain simulated time.

| Metric | Fresh Motoko | First RSX stable baseline |
| --- | ---: | ---: |
| Full-drain logical endpoint deliveries/s | **6,000.00** | **925.93** |
| Total rounds / simulated time | 50 / 30.0 s | 324 / 194.4 s |
| Physical Reactor batch calls | 2,133 | 9,793 |
| Observed cycle debit | 632,367,520,776 | 4,278,391,851,222 |
| Completion latency p50 / p95 | 5.4 s / 12.6 s | 75.0 s / 164.4 s |
| Logical Wasm allocation after drain, all sixteen cells | 3,221,225,472 B | 17,336,107,008 B |
| Logical stable allocation after drain, all sixteen cells | 150,994,944 B | 816,840,704 B |
| Failed workflows / traps / final pending work | 0 / 0 / 0 | 0 / 0 / 0 |

Rust's logical Wasm total includes sixteen 1GiB runtime address reservations;
it is not a measure of live application bytes. The source and Rust arrival
windows both accumulate backlog. Their full-drain results above include the
subsequent recovery, rather than reporting an overloaded window as sustainable
throughput. Rust records 3,267 instruction-budget yields in 3,499 scheduler turns;
those counts are not a full-workload instruction measurement.

Raw results: [Motoko](matched-large-2026-10-18/motoko-fourcans-16.json.gz),
[first stable Rust](matched-large-2026-10-18/rsx-stable-first-fourcans-16.json.gz).
The Rust binary and source snapshot match the eight-cell and smoke runs.

## Chat small load, four cells over two subnets

Both runs populate 256 users, 16 channels and 757 memberships, then admit 66
messages: 62 channel posts and four DMs, with four additional sender copies.
Every destination commit and workflow completes, all retained-content checks
pass, and queues drain without failures or traps. This two-round arrival window
is intentionally too short to qualify sustained throughput.

| Metric | Fresh Motoko | Rust RSX, stable placement |
| --- | ---: | ---: |
| Unique destination commits / completed workflows | 66 / 66 | 66 / 66 |
| Total drain rounds | 6 | 7 |
| Physical Reactor batches | 20 | 19 |
| Observed cycle debit | 1,986,745,856 | 2,189,063,936 |

The earlier Rust artifact took nine rounds and 22 batches; the current artifact
improves that small-run shape. This alone does not identify which change caused
the improvement or establish throughput capacity. The full chat source suite
passes its first fourteen checks, including real retention eviction, but its
last API inspection currently fails because Rechain's two boolean settings
fields use snake_case instead of the source wire names. The assertion remains
unchanged and a wire fix/rebuild is pending.

Raw evidence: [current Rust chat](qualification/chat-rsx-final-small.json.gz)
and [fresh Motoko chat](current-control-smoke-2026-10-18/chat-common-harness.json.gz).

## Chat: 100,000 users, sixty-four cells over eight subnets

Both implementations pass the populated workload at an offered **2,000 sends/s**
(250 per subnet): 100,000 users, 2,000 channels, 300,182 memberships, 128-byte
messages and the same seeded 95% channel/5% DM mix. The load has 40 warmup and
80 measured rounds of 333 ms, followed by complete drain. Both qualify under
the original finite-window criteria; this rate does not establish saturation
capacity. The original historical high-rate point of 3,000/s/subnet has not yet
been rerun for this pair.

| Metric | Fresh Motoko | First RSX stable baseline |
| --- | ---: | ---: |
| Unique commits / completed workflows | 79,920 / 79,920 | 79,920 / 79,920 |
| Measured-window unique commits/s | 1,999.32 | 1,996.77 |
| Total rounds / simulated time, including drain | 127 / 42.291 s | 129 / 42.957 s |
| Drain rounds after arrivals stop | 7 | 9 |
| Measured backlog, start → end | 1,912 → 1,891 | 2,806 → 2,829 |
| Physical Reactor batch calls | 110,179 | 114,754 |
| Observed cycle debit | 5,861,785,483,520 | 6,083,545,048,320 |
| Measured mean commit latency | 754.42 ms | 834.64 ms |
| Measured p95 latency histogram upper bound | 2,400 ms | 2,400 ms |
| Logical Wasm allocation after drain, all sixty-four cells | 12,614,369,280 B | 69,003,640,832 B |
| Logical stable allocation after drain, all sixty-four cells | 25,165,824 B | 773,849,088 B |
| Raw Wasm artifact | 3,214,752 B | 4,376,744 B |
| Rejections / failures / traps / final pending work | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |

RSX uses 3.78% more observed cycles in this pair. Its logical Wasm size includes
sixty-four 1GiB address reservations, and neither allocation column measures
live payload or resident RAM. The measured latencies run from workflow admission
to destination commit, excluding ingress queue wait; the p95 entries are coarse
histogram bounds, not exact quantiles. No comparable complete Rust instruction
total is available.

Both runs verify exactly 75,924 channel messages, 3,996 DMs and 3,996 sender
copies, including 9,037 history evictions. All 257 sampled outcomes are accounted
for: 233 retained payloads are checked byte-for-byte and 24 are correctly outside
retention. All 159 sampled history windows obey their bounds. The separate
14/15 source API qualification gap described above remains in this frozen
artifact; this benchmark pass does not erase it.

Raw results: [Motoko](matched-large-2026-10-18/motoko-chat-100k-250.json.gz),
[first stable Rust](matched-large-2026-10-18/rsx-stable-first-chat-100k-250.json.gz).
Rust Wasm SHA-256:
`c48b8e5582b55bc0c55b134fc59bcede5ef27addcb9b6470ca488cb2248f0664`.
Its frozen source snapshot is the same baseline identified above.
The exact chat runner source is archived beside each result as
`*.harness.json.gz`; the [archive index](qualification/chat-harness-archive-index.json)
verifies those snapshots against the original run's recorded hashes. Fourcans
results embed their captured runner source directly.
