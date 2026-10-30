# Tripwire message bytes — 29 October 2026

Accepted Stage C reduces complete Heavy16 instructions **2.4174%**, cycles
**6.3212%**, and request traffic by exactly **19,563,600 bytes** against frozen
Stage B. Complete work, latency, calls and grown memory match. The
[dated benchmark report](../../benchmarks/heavy16/bench-2026-10-29-tripwire-message-bytes.md)
contains the instruction, included page-cost, byte, cycle, source and artifact
tables. The earlier 600 ms maximum root-latency regression remains explicit.

| Complete workload and normal maintenance | Frozen Stage B | Stage C |
| --- | ---: | ---: |
| Instructions | 84,808,319,769 | 82,758,138,650 |
| Included heap-page instructions | 43,165,360,000 | 42,319,040,000 |
| Cycles charged | 374,359,683,538 | 350,695,721,300 |
| Peer request bytes, including methods | 48,324,028 | 28,760,428 |

The combined contract removes principal padding, redundant payload-span starts,
and absent reply metric slots. Request/Notify rows retain both exact principals
with lengths 0..29; generated fixed prefixes are 44/27 bytes plus those tails.
Reply/Expired/Event rows occupy 29/25/25 bytes. One complete row scan validates
monotone cumulative data ends and exact consumption, with per-segment starts
preserved through priority sorting. No per-frame index is allocated. The
512-byte frame admission allowance, authority, expiry and retry identities stay
unchanged.

Operation replies use a checked metric-presence tag, the selected 1/17-byte
prefix, exact caller bytes and the unchanged nested value. None omits both u64
metrics; Some retains their complete domains, including zero values. Successful
numeric readers keep their borrowed Nat path. The source-derived row/output
projections, 11,875,200 +7,688,400 bytes, exactly match the raw traffic reduction.
Instruction savings belong to the combined measurement, without per-component
attribution.

SDK4af also validates every stored cumulative end before a generated callback:
ends must be monotone and inside the exact payload. Selected field MAX limits,
boolean representation and fetched UTF-8 remain lazy. This adds no payload copy,
heap layout table, schema registry or unchecked reader.

Stage C is factory `9cdb5baeca2bca0060d2e93b7c80eb24c9fc5cfa`, SDK
`4af0ec83b12d107dfc9ac77462767faf2fe83959`, installed Wasm
`97de4c5bbc0982e4c0501a6f40c744d8e9b14439f062ccb0376adc795f51acf7`.
The measured server is frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Stage B remains factory `f756fca53a40f6271bf0b5d22ac0e1d1d769f6b1` and SDK
`4847007fcd6bd95c41b98a179f3affe77cf065d4`; its evidence and the original
packet controls remain in the [preceding experiment](../2026-10-29-tripwire-compact/README.md).

- [Actual artifact/source audit](reviews/stage-c-artifact-review.json),
  [complete trace audit](reviews/stage-c-trace-audit.json),
  [captured cost ledger](reviews/stage-c-cost.json) and
  [comparison receipt](reviews/stage-c-comparison.json). All 1648 compressed/raw
  shards verify and actual cycle events reconcile with zero residual. The
  [trace-index receipt](reviews/raw-indexes/stage-c-receipt.json) pins exact local
  shard paths and hashes.
- Compact [build manifest](evidence/c/manifest.json),
  [exact source](evidence/c/reactor_cell.source-archive.json.gz),
  [launch](evidence/c/launch.json), [process receipt](evidence/c/process-receipt.json),
  [complete capture](evidence/c/result-packet.json.gz) and
  [archive hash manifest](evidence/c/SHA256SUMS). The archive contains 27 compact
  source/build/run files; Wasm and native executables remain local.
- Rows: [native qualification](rows-native/qualification.json),
  [hash manifest](rows-native/SHA256SUMS) and
  [independent source review](reviews/byte-rows-source-review.json). Tests cover
  all 900 principal-length pairs on both business variants, exact byte vectors,
  malformed geometry before admission, segment reordering and lazy final copies.
- [Combined native gate](combined-native/summary.json) and
  [exact log](combined-native/cargo-test.log): 168 tests/docs pass on the composed
  9cdb/4af source. Individual component and canonical build/run source guards
  retain their separately recorded scopes.
- Outputs: [source and copy-count evidence](metrics/source-before-and-copy-counts.json)
  and [native output metadata](metrics/output-layout.json), including full caller
  widths, metric extremes and borrowed output tails. These component receipts
  describe the pre-combination SDK205 source; the actual capture pins SDK4af.
- Structural admission: [design and proof](../2026-10-29-tripwire-structure/README.md),
  [73 native tests +8 doctests](../2026-10-29-tripwire-structure/native/summary.json)
  and [independent source review](../2026-10-29-tripwire-structure/reviews/structural-admission-source-review.json).

The frozen Stage B Wire result is a historical reference, not a new matched
SDK4af Wire run: Stage C uses 11.2812% fewer instructions and 2.7167% fewer cycles,
with 1.4569× its peer bytes. All captures retain 18,000 roots, 1200 children,
594,000 steps, 202,800 attempts and 360,000 protocol items, with zero recorded
traps or reoffers. Root p50/p95/max remains 4800/12,600/19,800 ms; complete model
time is 29,400 ms and grown fleet Wasm/stable memory is 269,484,032/0 bytes.

Rejected cold executor outlining and shared writer f8 are absent. The separate
typed SourceWindow/Nested/List foundation and
[caller-order hardening follow-up](metrics/caller-order-hardening.json) are also
outside this frozen source and its measurements. Current IC source research,
mainnet capacity and live-payload memory are separate from the frozen simulator
and address high-water evidence used here.
