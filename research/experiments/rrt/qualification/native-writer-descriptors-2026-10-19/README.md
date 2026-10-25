# Native writers and internal descriptor reuse: held combined screen

Frozen 3778a84b combines writer 4684ef98 and internal-descriptor reuse e210258b on
selected 8b runtime, without compact values or widened Reactor bodies. It remains
**unselected**. Instruction/cycle gains coexist with ordinary throughput and tail
regressions; the observer also changes the candidate's full-run placement.

| Matched gate | Whole returning-entry instructions | Ordinary placement and latency |
|---|---|---|
| Short | 82,209,534,985→80,277,467,703 (−2.3502%) | 18→19 rounds; 470→457 batches; p50/p95/max 5.4/7.8/9.6→6.0/9.0/10.2s |
| Full8 | 900,225,108,868→890,060,741,386 (−1.1291%) | 174→176 rounds; 3545→3353 batches; p50/p95/max 89.4/98.4/101.4→88.8/98.4/103.8s |

Both gates perform the exact matched work with every queue drained and zero
errors, rejections or traps. Full8 includes 19,200 workflows, 594,000 visits,
180,000 deliveries, 27,600 blocks, 360,000 wire frames and 202,800 attempts. Ordinary
cycles fall 2.1461% short and 1.0378% full. In full8 the observer drains at 172 rounds/
3328 batches while the ordinary candidate takes 176/3353; both control modes take
174/3545. Therefore the observer's faster drain is not production throughput.
Counter0 totals include normal wrapper/transport work and observer overhead;
ordinary cycles remain distinct. Host wall is not an IC throughput measure.

The combined all-feature Store/Collections/derive native gate passes 924 tests/
doctests in 128 groups (one ignored), with 295 source inputs unchanged. Total wall
is 120.22 seconds: Cargo reports 116 seconds main compilation, with test execution
and doctest compilation in the remainder. The populated SDK 96-row screen passes
2,568 calls/288 intervals with exact actions, outcomes, state and all reported
memory. No instruction row regresses; heap/upstream rows are identical to
selected 306, retained/stable retain only the tiny standalone e210 improvements.
Every sample/counter/cycle also matches standalone e210. This screen does not
measure native workflow writer hot paths.

The standalone writer proof and emitted-code fixture are in 4684ef98 at
`ver1/research/experiments/native-write-gaps`. Its 15 byte/contract comparisons and
21 focused tests pass, with native Engine timing near parity. The full-extent
fact defaults false; unknown custom/plain Retained children still receive a full
preclear. Generated writers initialize padding, active fields and inactive tails
without changing layout, ABI, aliases or references. Independent source review
checks those proofs and exact composition with audited e210. No conclusion here
attributes the combined IC delta solely to the writer.

A fresh parallel canonical build took 152.40 seconds (native 98.19, Wasm 151.68),
with 566 frozen inputs unchanged and a fresh DID identical to the selected-pool
control. All heavy compiler workers exited and targets were released before
execution; controls were reused without rebuilding. The compact [receipt](receipt.json)
and archive preserve commands, exact inputs, unique raw measurements, source
patch, artifact hashes, source reviews and reproducers. No full 16, Chat or new
actual-IC lifecycle qualification was run for this held composition. Runtime
source remains isolated; no production branch was changed.
