# Tripwire message bytes and structural admission — 29 October 2026

The combined change reduces complete Heavy16 instructions **2.4174%**, charged
cycles **6.3212%**, and request bytes by exactly **19,563,600** against frozen
Stage B. Independent raw-event reconstruction has zero residual.

| Complete workload and normal maintenance | Stage B Tripwire | Stage C Tripwire |
| --- | ---: | ---: |
| Instructions | 84,808,319,769 | 82,758,138,650 |
| Included heap-page instructions | 43,165,360,000 | 42,319,040,000 |
| Included heap-page cycles | 86,330,720,000 | 84,638,080,000 |
| Other instructions by subtraction | 41,642,959,769 | 40,439,098,650 |
| Cycles charged | 374,359,683,538 | 350,695,721,300 |
| All request bytes, methods and self calls included | 48,366,732 | 28,803,132 |
| Peer request subset, methods included | 48,324,028 | 28,760,428 |
| Peer argument bytes | 48,287,608 | 28,724,008 |
| Actual reply bytes | 33,696 | 33,696 |
| Signed ingress bytes | 4,261,888 | 4,261,888 |

Page costs are already included in the totals. The 23,663,962,238-cycle saving
is exactly 4,100,362,238 fewer instruction cycles plus 19,563,600,000 fewer
request-byte cycles; fixed execution fees, call fees, ingress and replies match.
The measured byte reduction equals the source projection: 11,875,200 row bytes
and 7,688,400 output bytes. Instruction effects are measured for the combined
change, without attribution to each component.

Both captures complete 18,000 roots, 1200 children, 19,200 workflows, 594,000
steps, 202,800 attempts, 180,000 endpoint messages, 27,600 dispatches, 360,000
protocol items and 1024 verified canonical blocks. Traps, rejected ingress and
reoffered frames are zero. Peer/self-inclusive call counts remain 2428/3284.
Complete model time remains 29,400 ms. Root p50/p95/max remains
4800/12,600/19,800 ms; the earlier 600 ms maximum regression against the original
packet Tripwire and Wire controls remains. Workflow latency, queue latency and
grown fleet Wasm/stable memory also match: 269,484,032/0 bytes. Model time and
grown memory are not mainnet throughput or live-payload measurements.

Stage B is factory `f756fca53a40f6271bf0b5d22ac0e1d1d769f6b1`, SDK
`4847007fcd6bd95c41b98a179f3affe77cf065d4`. Stage C is factory
`9cdb5baeca2bca0060d2e93b7c80eb24c9fc5cfa`, SDK
`4af0ec83b12d107dfc9ac77462767faf2fe83959`, installed Wasm
`97de4c5bbc0982e4c0501a6f40c744d8e9b14439f062ccb0376adc795f51acf7`.
Both use frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Stage C preserves real principals, scalar domains and authority/expiry/retry
behavior, removes principal padding/redundant span starts/absent metric slots,
and adds generated global directory admission. It contains no rejected cold
control outlining, shared writer, in-development typed nested/list API, or later
caller-order hardening follow-up.

The [artifact/source audit](../../experiments/2026-10-29-tripwire-message-bytes/reviews/stage-c-artifact-review.json) verifies 24 outputs,
19 canonical hashes and 985 exact archived/source-before/manifest/live inputs;
compatibility aliases are zero and all 16 embedded policies retain raw IDs.
Actual ingress/header metadata matches Stage B byte for byte. The
[independent trace audit](../../experiments/2026-10-29-tripwire-message-bytes/reviews/stage-c-trace-audit.json),
[captured cost ledger](../../experiments/2026-10-29-tripwire-message-bytes/reviews/stage-c-cost.json),
[comparison receipt](../../experiments/2026-10-29-tripwire-message-bytes/reviews/stage-c-comparison.json) and
[exact completed trace index](../../experiments/2026-10-29-tripwire-message-bytes/reviews/raw-indexes/stage-c.completed-index.json.gz)
verify all 1648 compressed/raw shards. The index retains local shard paths and
hashes; current IC source research is separate from the measured binary.

As a historical reference, frozen Stage B Wire records 93,281,376,994 instructions
and 360,489,265,988 cycles. Stage C is 11.2812% lower in instructions and 2.7167%
lower in cycles, while sending 1.4569× its peer bytes. This is not a new matched
SDK4af Wire measurement.

The compact [manifest](../../experiments/2026-10-29-tripwire-message-bytes/evidence/c/manifest.json),
[exact source archive](../../experiments/2026-10-29-tripwire-message-bytes/evidence/c/reactor_cell.source-archive.json.gz),
[launch](../../experiments/2026-10-29-tripwire-message-bytes/evidence/c/launch.json),
[complete capture](../../experiments/2026-10-29-tripwire-message-bytes/evidence/c/result-packet.json.gz)
and [archive hash manifest](../../experiments/2026-10-29-tripwire-message-bytes/evidence/c/SHA256SUMS)
make the source/build/run identity reviewable without keeping binaries in the
repository. A [combined native gate](../../experiments/2026-10-29-tripwire-message-bytes/combined-native/summary.json)
passes 168 tests/docs. The [experiment index](../../experiments/2026-10-29-tripwire-message-bytes/README.md)
links row, reply-layout and structural native proofs. The
[preceding two-stage report](bench-2026-10-29-tripwire-compact.md) remains frozen.
