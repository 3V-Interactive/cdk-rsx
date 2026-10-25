# Descriptor reuse: provisional full eight-canister comparison

The isolated 64-entry descriptor-cache candidate completes the full matched
eight-canister workload in **195 rounds versus 217**, with **11.5754% fewer
complete returning-entry instructions**. Ordinary IC cycle debits fall 10.8970%.
This confirms the short screen's ranking at this workload size. The broader SDK
gate remains on hold: its owner reports quantized ordinary-heap regressions,
currently being investigated separately.

| Metric | Phase-four control | Descriptor cache |
| --- | ---: | ---: |
| Whole returning-entry instructions | 1,196,059,712,206 | 1,057,611,080,292 |
| Returning observed entries | 31,710 | 29,910 |
| Ordinary IC cycle debits | 2,627,581,502,115 | 2,341,253,111,435 |
| Feed plus drain rounds, ordinary /observer | 217 /217 | 195 /195 |
| Physical batches, ordinary /observer | 4,610 /4,610 | 3,996 /3,996 |
| Ordinary completion p50 | 111,600 ms | 99,600 ms |
| Ordinary completion p95 /maximum | 124,200 /127,200 ms | 111,600 /114,000 ms |

All four runs finish exactly 19,200 workflows, 594,000 visits, 202,800 task
attempts, 180,000 logical deliveries, 27,600 blocks and 360,000 wire frames.
There are no rejected submissions, traps, failed workflows/calls or remaining
workflow, event, transport, physical-call, callback or scheduler-permit tails.
Each run observes 512 canonical blocks through the unchanged block/certificate
checks. The independent ordinary-run review confirms the exact configuration,
work, attempts, tails and reported latency/batch values.

The existing ordinary and whole-entry observer Wasms are reused without
compilation. Runtime source remains `5388e6d2` alone on phase-four `e44b8efd`;
all 362 frozen build inputs still match after both full runs. There is no Cell
value-root or NativeMap change. Configuration, workload, 600 ms simulated rounds,
30 arrival rounds, budgets, concurrency, callback limits and full-drain checks
match the phase-four controls. All 11 ordinary and 12 observer harness inputs
match their respective controls. Existing tracked control archives are reused
by hash rather than regenerated.

Observer and ordinary completion rounds, batches and reported latency percentiles
are equal in each source variant. Candidate observer cycle debits are
2,341,267,124,470 versus ordinary 2,341,253,111,435; those are separate IC accounting
observations. The instruction sum covers complete returning entry bodies and
the matched small observer overhead, including callbacks. Entry sums and callback
closure verify, with zero cleanup callbacks. Fewer near-budget reactor turns and
transport batches change the workload's composition; the aggregate improvement
is not isolated attribution to one descriptor access. Host execution wall times
are recorded separately and do not establish maximum capacity.

The [packet](qualification/write-descriptor-cache-full8-ic-2026-10-19/receipt.json)
contains both candidate raws, exact commands/logs, source guard, control hashes,
independent short/ordinary/observer reviews and a replayable audit. The
[short-build packet](qualification/write-descriptor-cache-short-ic-2026-10-19/receipt.json)
retains artifact provenance, the original 328-input frozen interface and five
explicitly reviewed authority-only exceptions. The ordinary Wasm remains
`01c17aff9a0a41ea9b9fa9072b6eac04681706ce73574744079a68f084f3eac1`;
observer remains
`ef5c592d60f1dcec7720f8b7f68127ea3879d1236effd10682d2210468475f7d`.

This is provisional next-gate evidence. Fresh canonical DID equality, selected
combined performance/Chat gates and overall SDK nonregression remain required.
The independent warmed-cache lifecycle gate passes 17 checks, with owner source
and evidence commits `f388737c` and `7428e3f6`. Existing
unported rich history/inspection assertions remain a separate behavior-coverage
gap; this workload does not establish complete Motoko API parity.
