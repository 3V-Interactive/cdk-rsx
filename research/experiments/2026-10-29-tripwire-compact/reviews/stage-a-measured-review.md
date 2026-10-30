# Stage A compact codec measurement

Stage A passes the complete trace/work/cycle audit. Against the original
Tripwire artifact it saves **3.7212% of instructions** and **5.2759% of cycles**.
Against original Wire it uses **7.0708% fewer instructions** while still costing
**7.8319% more cycles**. The original 114-byte rows, padded principals and
Response/Event origins remain unchanged in this stage.

One latency regression is explicit: worst root receipt-to-completion grows
from 19,200 to 19,800 ms, one 600 ms model round. Root p50/p95, all workflow
latency percentiles, queue delay, complete model time and grown memory match.
This is one matched capture per exact artifact; model time is not a mainnet
capacity prediction.

## Complete work and costs

| Complete primary plus normal maintenance | Original Tripwire | Stage A | Original Wire |
| --- | ---: | ---: | ---: |
| Instructions | 90,207,425,197 | 86,850,614,108 | 93,458,955,224 |
| Included heap-page instructions | 45,600,320,000 | 43,760,560,000 | 47,055,600,000 |
| Other instructions, by subtraction | 44,607,105,197 | 43,090,054,108 | 46,403,355,224 |
| Finished replicated entries | 25,051 | 25,073 | 25,091 |
| Execution cycles | 305,669,850,394 | 299,066,228,216 | 312,372,910,448 |
| Ingress cycles | 31,707,776,000 | 30,123,776,000 | 27,783,776,000 |
| Request transmission cycles | 82,146,135,000 | 68,271,500,000 | 28,419,882,000 |
| Settled reply transmission cycles | 111,096,000 | 33,696,000 | 48,254,000 |
| Total cycles | 419,634,857,394 | 397,495,200,216 | 368,624,822,448 |
| Reconciliation residual | 0 | 0 | 0 |

Stage A saves 3,356,811,089 instructions: 1,839,760,000 in included heap fees and
1,517,051,089 in other instructions. The heap difference is exactly 22,997 fewer
first-access/first-dirty events times the captured 80,000-instruction price.
These are combined artifact effects; the trace does not attribute each event to
one removed field, allocation or object.

All three captures complete exactly 18,000 roots, 1,200 children, 19,200 workflows,
594,000 graph steps, 202,800 attempts, 180,000 endpoint messages, 27,600 dispatches,
360,000 protocol items and 1024 verified canonical blocks. Stage A has no
recorded trap, rejected ingress, reoffered frame or finished-execution error.

| Matched property | Original Tripwire | Stage A | Original Wire |
| --- | ---: | ---: | ---: |
| Complete model time, ms | 29,400 | 29,400 | 29,400 |
| Root p50 / p95 / max, ms | 4,800 / 12,600 / 19,200 | 4,800 / 12,600 / 19,800 | 4,800 / 12,600 / 19,200 |
| Workflow p50 / p95 / max, ms | 4,800 / 11,400 / 18,600 | Same | Same |
| Queue p50 / p95 / max, ms | 600 / 600 / 1,200 | Same | Same |
| Peer calls | 2,422 | 2,428 | 2,434 |
| Calls including self calls | 3,274 | 3,284 | 3,292 |
| Grown fleet Wasm / stable bytes | 269,484,032 / 0 | Same | Same |

Grown Wasm bytes are the address high-water, not live retained payload or resident
RAM. Stage A's smaller bytes change the schedule slightly: six additional peer
calls, four additional self calls and 22 additional finished entries against
original Tripwire. No work was removed to obtain the instruction reduction.

## Exact byte and cycle reconciliation

| Charged traffic | Original Tripwire | Stage A | Original Wire |
| --- | ---: | ---: | ---: |
| Peer request bytes, including method names | 81,252,391 | 67,374,956 | 27,521,158 |
| Peer argument bytes, excluding method names | 81,216,061 | 67,338,536 | 27,484,648 |
| All request bytes, including self calls/methods | 81,294,895 | 67,417,660 | 27,563,962 |
| Actual reply bytes | 111,096 | 33,696 | 48,254 |
| Signed ingress bytes inferred from exact fees | 5,053,888 | 4,261,888 | 3,091,888 |

The entire 22,139,657,178-cycle saving against original Tripwire reconciles as:

| Cause | Stage A minus original Tripwire cycles |
| --- | ---: |
| Fewer executed instructions | -6,713,622,178 |
| 22 additional fixed execution fees | +110,000,000 |
| Ten additional call base fees | +2,600,000 |
| Fewer request/reply bytes | -13,954,635,000 |
| Fewer signed ingress bytes | -1,584,000,000 |
| Total | -22,139,657,178 |

Captured prices and complete charge rules are identical to the original frozen
server: Normal Application, 13 nodes/reference 13, 2 cycles/Wasm64 instruction,
5M/execution, 260k/call pair, 1000/request or actual reply byte and ingress
1.2M + 2000/signed-envelope byte. Response and execution maximum allowances are
prepayments, not final consumption. No storage/settings charge contributes.

The 360,000 unchanged 114-byte rows still require 41,040,000 argument bytes.
Those rows alone exceed original Wire's complete peer arguments. The remaining
byte/cycle gap belongs to the separately measured Stage B envelope work; no
control-origin or principal-compaction saving has entered Stage A.

## Exact artifacts and review scope

- Factory `98534b453104890c534132b38c8785d20baa0eb0`, SDK
  `4847007fcd6bd95c41b98a179f3affe77cf065d4`.
- Installed candidate Wasm
  `066e09fd6ba90b4bedd672b78da835ad0f92aff50ad659947e67e79e3b901537`.
- Frozen measured PocketIC
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- New result directory `/dev/shm/tripwire-compact-20261029/a-results`; controls
  remain under `/dev/shm/tripwire-packets-20261029/` and were not rebuilt.

This reviewer verified 24 artifact outputs, 20 canonical hashes, all 981 exact
archived/source-before/manifest/live source files, zero compatibility aliases,
raw policy identities and canonical inspect/compatibility/Wire extraction.
Actual generated native ingress/header metadata matches its reviewed host
records. Original row, retained origin/copy and transport owner/admission code
are unchanged in the captured source. Benchmark command, runner/auditor and
dependency hashes match controls; only vendored dependency receipt source-root
paths relocate.

The independent complete trace audit matches the harness audit over 44,252 raw
finished/discarded rows. The cost collector separately verifies all 1648 raw and
compressed shard hashes, sums actual cycle events and settles every refund with
zero residual. Scheduler capacity and discarded query costs stay separate.
Current IC source research is distinct from the measured binary. Callback,
storage and same-artifact recovery tests remain separate fixture-lane evidence.

[Artifact review](stage-a-artifact-review.json), [trace audit](stage-a-trace-audit.json),
[cost ledger](stage-a-cost.json), [comparison](stage-a-comparison.json) and
[source/native review](stage-a-source-review.md) retain exact identities and limits.
