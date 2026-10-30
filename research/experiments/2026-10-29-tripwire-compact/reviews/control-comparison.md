# Frozen controls and Stage A/B cost report

The two original controls below are reused by exact artifact, not rebuilt.
`cost_breakdown.py` independently verifies all 1648 compressed/raw shard hashes
per control and reconciles their complete cycle charge with zero residual.
The 16 final inspection shards per cohort have cost recording disabled and no
cost events; they contribute no canister charge. Execution allowance ledger
prepayment/refund counts also include response reservations and must not be
mistaken for the number of charged executions.

| Complete metric | Original Tripwire | Original Wire | Stage A | Stage B Tripwire | Stage B Wire |
| --- | ---: | ---: | --- | --- | --- |
| Instructions | 90,207,425,197 | 93,458,955,224 | 86,850,614,108 | 84,808,319,769 | 93,281,376,994 |
| Included heap-page instructions | 45,600,320,000 | 47,055,600,000 | 43,760,560,000 | 43,165,360,000 | 48,283,200,000 |
| Other instructions by subtraction | 44,607,105,197 | 46,403,355,224 | 43,090,054,108 | 41,642,959,769 | 44,998,176,994 |
| Finished replicated entries | 25,051 | 25,091 | 25,073 | 25,073 | 25,091 |
| Execution cycles | 305,669,850,394 | 312,372,910,448 | 299,066,228,216 | 294,981,639,538 | 312,017,753,988 |
| Ingress cycles | 31,707,776,000 | 27,783,776,000 | 30,123,776,000 | 30,123,776,000 | 27,783,776,000 |
| Request transmission cycles | 82,146,135,000 | 28,419,882,000 | 68,271,500,000 | 49,220,572,000 | 20,639,482,000 |
| Settled actual reply cycles | 111,096,000 | 48,254,000 | 33,696,000 | 33,696,000 | 48,254,000 |
| Total cycles | 419,634,857,394 | 368,624,822,448 | 397,495,200,216 | 374,359,683,538 | 360,489,265,988 |
| Reconciliation residual | 0 | 0 | 0 | 0 | 0 |
| All charged request bytes including method names | 81,294,895 | 27,563,962 | 67,417,660 | 48,366,732 | 19,783,562 |
| Peer request bytes including method names | 81,252,391 | 27,521,158 | 67,374,956 | 48,324,028 | 19,740,758 |
| Peer argument bytes excluding method names | 81,216,061 | 27,484,648 | 67,338,536 | 48,287,608 | 19,704,248 |
| Actual reply bytes | 111,096 | 48,254 | 33,696 | 33,696 | 48,254 |
| Signed ingress bytes inferred from exact fees | 5,053,888 | 3,091,888 | 4,261,888 | 4,261,888 | 3,091,888 |
| Peer calls | 2,422 | 2,434 | 2,428 | 2,428 | 2,434 |
| Calls including self calls | 3,274 | 3,292 | 3,284 | 3,284 | 3,292 |
| Complete model time, ms | 29,400 | 29,400 | 29,400 | 29,400 | 29,400 |
| Root p50 / p95 / max, ms | 4,800 / 12,600 / 19,200 | Same | 4,800 / 12,600 / 19,800 | 4,800 / 12,600 / 19,800 | 4,800 / 12,600 / 19,200 |
| Workflow p50 / p95 / max, ms | 4,800 / 11,400 / 18,600 | Same | 4,800 / 11,400 / 18,600 | 4,800 / 11,400 / 18,600 | 4,800 / 11,400 / 18,600 |
| Queue p50 / p95 / max, ms | 600 / 600 / 1,200 | Same | 600 / 600 / 1,200 | 600 / 600 / 1,200 | 600 / 600 / 1,200 |
| Grown fleet Wasm bytes | 269,484,032 | 269,484,032 | 269,484,032 | 269,484,032 | 269,484,032 |
| Grown fleet stable bytes | 0 | 0 | 0 | 0 | 0 |

Both controls complete exactly 18,000 roots, 1,200 children, 19,200 workflows,
594,000 steps, 202,800 attempts, 180,000 endpoint messages, 27,600 dispatches,
360,000 protocol items and 1024 verified blocks. There are no recorded traps,
rejected ingress or reoffered frames. Every candidate must retain that complete
population and show its own audit.

Stage A deliberately keeps all 360,000 fixed 114-byte descriptor rows. Their
41,040,000 argument bytes alone exceed the original Wire peer argument total of
27,484,648 bytes. That is a source/work-count lower bound on the remaining
transport bytes, not a measured Stage A outcome. Stage B is the separately
measured envelope experiment that can remove those unused row fields.

The original Tripwire-minus-Wire cycle difference is exactly:

| Component | Delta cycles |
| --- | ---: |
| Instruction component | -6,503,060,054 |
| Forty fewer fixed execution fees | -200,000,000 |
| Eighteen fewer call base fees | -4,680,000 |
| Request/reply byte component | +53,793,775,000 |
| Ingress byte component | +3,924,000,000 |
| Total | +51,010,034,946 |

See [Tripwire JSON](control-tripwire-cost.json) and [Wire JSON](control-wire-cost.json)
for full receipts, captured rule/source identities, per-method request traffic,
function instruction groups, work, latency and memory. Model time is not host
wall throughput or a mainnet capacity prediction; grown memory is not live
payload or resident RAM. Current IC source and the measured 6a binary remain
separate as described in [review plan](review-plan.md).
