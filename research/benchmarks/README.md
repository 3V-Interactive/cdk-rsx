# Benchmark reports

[Measurement rules](../../docs/benchmarks.md) and
[profiling](../../docs/profiling.md) explain how to produce and interpret results.
These links identify the latest adequate **recorded** evidence, not fresh
qualification of subsequent documentation, tooling or source changes.
Raw outputs are not versioned; retained summaries describe the original runs.

| Workload | Latest adequate record | Scope |
| --- | --- | --- |
| Ashroot structural overhead, all three engines | [Structural cost qualification](../experiments/2026-11-03-ashroot-overhead/qualification.md) | 35 public methods, 231 cases, independent direct layouts, prepared components, logical contracts and matched retained-entry/bulk-table-clear changes; explicit control/SDK limits |
| Ashroot ordinary operations, bulk clear and migrations | [Core simplification](../experiments/2026-11-03-ashroot-core/qualification.md) | Matched 1,000-row-per-table before/after, 3,996-row clear, twelve-image evolution, one 200k-source-row upgrade across DTS, source and size evidence |
| RRT Heavy16, optional Tripwire | [Bounded SIMD LZ4 encoder](bench-2026-10-30-lz4-simd.md) | Matched complete costs, unchanged work/latency/pages and current-image recovery; [previous clock/compression round](heavy16/bench-2026-10-30-tripwire-round4.md) retains the transport tradeoffs |
| Reusable LZ4 compression | [Encoder and decoder experiments](bench-2026-10-30-lz4-simd.md) | Staged bulk codec instructions, actual Wasm interoperability and rejected SIMD decoder paths |
| Generic LZ4 versus gzip | [Text, JSON, binary and Wasm](bench-2026-10-30-lz4-gzip.md) | Actual sizes and compress/decompress instructions, single and batch updates, matched streams and complete page/cycle audits |
| Garbled-circuit functions and private PRG | [Matched optimized functions](../crypto/benchmarks/2026-10-31-garbled-circuit-round3.md) | Actual IC gate/equality/seeded-secret/XOF costs; native and bytewise Wasm checks; standalone OT uses a separate Wasmtime fuel meter |
| RRT Heavy16, default Wire | [IC Wire 0.34.10 and the 2 MiB default](heavy16/bench-2026-12-15-wire-03410.md) | Matched 0.34.0 and 0.34.10 with Nyxus, completed workflows, instructions, memory and recovery |
| Wire limits and client compatibility | [Dense frames](bench-2026-12-15-wire-dense.md) and [20 installed applications](bench-2026-12-15-wire3410-apps.md) | Signed ingress, full wasm32 and wasm64 replies, old client limits and 180 byte-matched calls per image |
| RRT Heavy16, Rechain storage | [Rechain storage comparison](heavy16/bench-2026-12-15-rechain-review.md) | Matched main and PR Nyxus controls, opt-in direct Rechain recording and populated KEEP. The [Ashroot comparison](../experiments/2026-11-03-ashroot-core/qualification.md#sdk-heavy16-regression-controls) covers changing the wider storage engine. |
| Input preparation and persistent uploads | [Direct Tripwire initialization](bench-2026-10-29-tripwire-path.md) | 768 checksum-free input calls and 180 Nyxus/Hylix uploads; before/after zeroing, exact readback, same-artifact KEEP and rollback |
| Twenty argument/return scenarios | [Tripwire, IC Wire and SDK Candid](bench-2026-10-29-tripwire-20.md) | 540 complete physical updates, full response checks, selective/full reads and replies; four separately built Wasm images and preserved failed host runs |
| Large-request selective reads | [Tripwire first qualification](bench-2026-10-29-tripwire.md) | Same 1 MiB payload; 63 complete physical calls, exact source-copy proof, malformed inputs and scope tests; explicit tiny-read regression |
| Exact Minima stable graphs | [Layout and scratch refinements](graphs/minima-2026-10-23.md) | Three mutable layouts and frozen CSR/CSC; complete normal lifecycle checks, bounded large screens, exact per-artifact costs and rejected paths |
| Native Nyxus exact graph | [Three optimization rounds](graphs/nyxus-2026-10-23.md) | Exact useful-work comparisons at 10k vertices/100k edges, population tradeoffs and actual KEEP/rollback checks; frozen SDK source |
| Minima collections and sketches | [Cohort reuse and grouped frequency queries](forum/growth-2026-10-23.md) | 596 matched primary cases, no cost regressions; independent review, explicit profiler limits; [earlier rounds](minima/README.md) remain separately qualified |
| Complete Heavy16, Nyxus RRT | [SDK presence and error qualification](../experiments/2026-11-03-ashroot-core/qualification.md#sdk-heavy16-regression-controls) | Exact instructions, page charges, cycles, latency, calls and grown capacity; one fresh sample per arm |
| Complete Heavy16, Hylix RRts | [Explicit optional presence primitive](../experiments/2026-11-03-ashroot-core/qualification.md#sdk-heavy16-regression-controls) | Exact instructions, page charges, latency, calls and grown capacity; 684-cycle aggregate difference; two rejected broader changes retained |
| Complete Heavy16, heap HRRT | [Matched application hash transition](heavy16/bench-2026-10-26-hash-transition.md) | Unchanged timing with a small instruction increase; matched heap source/layout qualification |
| RRT processing and ingress placement | [Selected Main qualification](../experiments/2026-10-22-rrt-hotroot/README.md), [scheduler trial](../experiments/2026-10-22-rrt-exact-drivers/README.md) | Subsequent Nyxus-only Heavy16 qualification; exact work, ingress, latency and memory checks; rejected storage placements preserved; no shared SDK change |
| Populated Hylix Map mutation | [Mutation screen](../experiments/2026-10-21-hylix-map-mutation/results.md) | Separate probe artifacts; not final-MAIN qualification |
| Motoko Heavy16 comparison | [Matched Motoko comparison](../experiments/2026-10-20-motoko-current/README.md) | Recorded Motoko and RSX revisions; not a rolling upstream baseline |
| Harbor Forum application optimization | [Final application variants](forum/benchmark-apps-2026-10-22.md) | Full API dense/exact/borrowed composition qualified on original64; separate counts-only Bloom comparison and rejected layouts, with the SDK fixed |
| Harbor Forum incremental and approximate analytics | [Write/read tradeoffs](../experiments/2026-10-22-forum-app-layouts/analytics.md) | Four exploratory16 variants; exact summaries, HLL, Count-Min and DDSketch, with measured write amplification and accuracy |
| Harbor Forum moderation and anti-spam | [Roles, reports, AI review and costs](forum-moderation-2026-10-24.md) | Complete Small recovery, all 15 new Large operation rows, preserved late fixture failure and separate wide-ID recovery; unchanged SDK/RRT inputs |
| Harbor Forum with extensive analytics and archives | [Reading sessions, moderator review and matched optimization](forum/growth-2026-10-23.md) | Same-feature costs, exact receipts, approximate audiences/quantiles, privacy, KEEP and rollback; rejected layouts retained; [previous round](forum/useful-2026-10-22.md) remains frozen |
| Harbor Forum ordinary operations, four implementations | [Current SDK comparison](forum/benchmark-sdk-2026-10-22.md) | Fresh RSX Large measurements and Small conformance; unchanged 21 October controls; same 23-method business API, explicit codec/toolchain differences |
| Harbor Forum heavy analytics and maintenance, four implementations | [Current SDK comparison](forum/benchmark-sdk-2026-10-22.md) | Fresh RSX 100k-post audit, joins and durable summary writes; matched historical controls, snapshot/KEEP assertions and portable compact receipts |
| Harbor Forum tenfold population, ordinary and heavy operations | [One-million-post comparison](forum/benchmark-scale10-2026-10-21.md) | Same 23-method artifacts and matched 100k controls; four default 3 GiB cases plus separate Motoko 6 GiB diagnostic; snapshot storage and sampled upgrade checks |
| Ordinary SDK and upstream comparisons | [Historical report catalog](../archive/benchmarks/reports/README.md) | Earlier carriers and measurement generations; current collection operation matrices need new runs |
| Native byte traffic and locality | [Historical native guides](../archive/benchmarks/native-guides/README.md) | Offline screens of the recorded implementation, not complete canister instructions |

The [Heavy16 directory](heavy16/README.md) describes the workload and reports.
Write fresh run output and diagnostics to ignored `tmp/` or `playground/`
directories, then remove them after use. Record useful findings and limitations
in Markdown. The guarded Heavy16 launcher requires an explicit output directory.

Move superseded written reports to
[archive/benchmarks](../archive/benchmarks/README.md), updating links rather than
leaving duplicate report bodies. Historical offline publishers target that archive.
