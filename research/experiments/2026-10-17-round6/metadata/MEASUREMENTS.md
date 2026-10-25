# Ordinary scratch screen

The frozen scratch candidate was measured as
[`2026-10-17-052712`](../../../archive/benchmarks/results/2026-10-17-052712/merged/summary.csv)
against baseline
[`2026-10-17-045958`](../../../archive/benchmarks/results/2026-10-17-045958/merged/summary.csv).
There are 2,940 matched cases: 408 improve, 147 are unchanged and 2,385 regress.
All improvements are on stable storage. Every body delta equals its corresponding
inner-operation delta, placing the observed change inside the operation rather
than the scope-entry interval. The candidate has one trial; the frozen baseline
has three. The candidate was selected for final combined qualification; the standalone screen
does not itself qualify that later composition.

Selected measured body intervals:

| Collection | Placement | Records | Operation | Baseline | Candidate | Change |
| --- | --- | ---: | --- | ---: | ---: | ---: |
| RadixMap | Stable | 100 | Get 32 | 402,521 | 334,637 | −16.865% |
| NodeStore | Stable | 100 | Get 32 | 664,885 | 555,582 | −16.439% |
| Map | Stable | 100 | Get 32 | 667,307 | 558,004 | −16.380% |
| Map | Stable | 100,000 | Get 32 | 1,624,236 | 1,514,933 | −6.730% |
| RadixMap | Stable | 100,000 | Complete bounded clear | 17,721,486,407 | 17,132,570,481 | −3.323% |
| Set | Stable | 100,000 | Bounded half-overlap difference | 4,835,330,474 | 4,407,958,678 | −8.839% |
| Deque | Retained | 100,000 | Single get | 257,966 | 257,968 | +2 instructions |
| Deque | Retained | 100,000 | Get 32 | 1,397,783 | 1,397,816 | +33 instructions |
| Deque | Retained | 100,000 | Iterator prefix 32 | 112,308 | 112,341 | +33 instructions |
| Deque | Retained | 100,000 | Iterator page 32 | 262,484 | 262,486 | +2 instructions |
| Deque | Retained | 100,000 | Remaining count | 257,772 | 257,773 | +1 instruction |
| Deque | Retained | 100,000 | Complete fold | 50,603,149 | 50,703,150 | +100,001 instructions |

The largest stable regression is nine instructions, or 0.008442%. The largest
overall percentage regression is a retained AppendLog fold at 0.198010%.

StableMemory uses the generic copying method; RetainedMemory lends directly and
does not execute the changed scratch-length condition. Independent inspection of
the actual Deque Wasms found that the shared Hybrid lending helper gained an
explicit successful epilogue `return`, which costs one instruction on the pinned
IC implementation. The retained arm's executed operations otherwise match after
accounting for block nesting and relative branch labels. This explains the
retained sequence controls: one field projection plus one lend per value yields
`N + 1`, while a page read lends a chunk run instead of each value separately.

The stable branch avoids repeated tail initialization and includes a new prefix
slice-bound check. Its backing requests still have the same offsets and lengths.
The evidence does not establish removal of a fixed IC tracking-region charge.
The reproducible artifact inspection and normalized extracts are recorded in
[`scratch-codegen.json`](../wasm/scratch-codegen.json) and
[`scratch_codegen.py`](../wasm/scratch_codegen.py).

All 59,232 matched committed-memory summary rows are unchanged for before, after,
net and maximum observed committed snapshot. Those sampled measurements do not
establish unchanged temporary peaks or allocation traffic. The full measurement
receipt and native log are under
[`research/artifacts/2026-10-17-round6/scratch`](../../../archive/artifacts/2026-10-17-round6/scratch).
