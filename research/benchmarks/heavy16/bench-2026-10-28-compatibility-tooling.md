# Persistence qualification tooling: Heavy16 guard

The current build preserves the recorded Nyxus and Hylix execution footprint:
complete instructions, heap-page fees, simulated duration, latency, calls and
grown capacity are unchanged. The SDK adds build-time qualification and custom
metadata, without a runtime registry or additional ordinary-call checks.

| Complete workload metric | Nyxus control | Nyxus current | Hylix control | Hylix current |
| --- | ---: | ---: | ---: | ---: |
| Instructions | 91,443,118,419 | 91,443,118,419 | 368,554,918,082 | 368,554,918,082 |
| Heap-page instructions | 47,635,120,000 | 47,635,120,000 | 53,246,880,000 | 53,246,880,000 |
| Simulated duration, ms | 29,400 | 29,400 | 36,600 | 36,600 |
| Root p95, ms | 12,600 | 12,600 | 26,400 | 26,400 |
| Workflow p95, ms | 11,400 | 11,400 | 25,200 | 25,200 |
| Physical calls | 2,434 | 2,434 | 2,160 | 2,160 |
| Grown fleet Wasm bytes | 269,484,032 | 269,484,032 | 269,484,032 | 269,484,032 |
| Grown fleet stable bytes | 0 | 0 | 245,039,104 | 245,039,104 |
| Cycles | 364,593,148,838 | 364,593,148,838 | 914,959,909,099 | 914,959,914,759 |

The Hylix cycle delta is +5,660 (+0.000000619%); its cause is not attributed here.
Instructions and cycle pricing are separate measurements.

Both runs complete the same 18,000 roots, 1,200 children, 594,000 steps,
202,800 attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire
items. There are no rejected admissions, traps or reoffers; 1,024 canonical
blocks are independently decoded and checked per run, and ordinary queues and
physical slots drain.

The maintained settings are 16 same-subnet canisters, 30 arrival rounds at
600 ms, 1,000 offered roots/s, a 500M turn budget, 4,096 concurrency, 40 callback
permits, and 1,024-item/1.9MB peer batches. Both artifacts use normal empty
features and the same frozen PocketIC executable as the retained controls.
Totals cover finished replicated execution plus ordinary maintenance; discarded
queries, aborted DTS attempts and scheduler-only charges are separate. Page
fees describe heap tracking, not all stable/API cost. Capacity is not RSS or
live payload. Throughput and latency use simulated IC time, not mainnet time.

Implementation source is SDK `84bfeb47f509230d073338d75b64bf7e91497359`.
The factory capture starts from `d840e6bb` with the selected SDK and current
lockfiles. Against the previous record, paths, lockfiles, build flags and
inactive crypto-hash additions also differ. These are actual current-build
results, not a binary-identity or isolated causal comparison. The
[previous kernel qualification](bench-2026-10-28-kernel-preparation.md) owns the
control identities, including its exact Nyxus executable reuse.

[Compact receipts](evidence/2026-10-28-compatibility-tooling/capture-index.json)
bind the canonical artifacts, reports, full-auditor verdicts and local raw trace
references. The qualification tool's separate
[experiment packet](../../experiments/2026-10-28-persistence-qualification/README.md)
records actual old/new KEEP, reverse writes, rejected contracts, traps and
portable approvals. Its synthetic pointer-cast approval is not enabled in the
product registry; these Heavy16 runs use the original production allocator code.
