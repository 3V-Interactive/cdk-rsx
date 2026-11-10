# Final radix numeric and evidence audit: pass

26 October 2026. Independent read-only audit of
`/dev/shm/newstack-schnorr-radix-20261026/final`, the initial/intermediate result
receipts, `crypto/research/benchmarks/2026-10-26-schnorr-radix.md`, and the
experimental table in `crypto/best.md`. No build, runtime edit or measurement
server was run for this audit. This is not a formal cryptographic audit.

## Confirmed final measurements

| Complete call / counter | Instructions | Samples |
| --- | ---: | ---: |
| Matched ordinary aggregate update | 57,207,852 | 3 identical |
| Selected b16/t128, update W7 | 47,015,059 | 3 identical |
| Selected four-column query W6, all 105 inputs | 175,383,537 | 3 identical |
| Selected query proof phase, raw overlapping counter | 62,121,561 | 3 identical |
| Filter-only query, 105 inputs | 113,287,765 | 3 identical |
| Final artifact reference-column query W6 | 191,338,827 | 3 identical |
| Final artifact reference proof phase W6 | 78,076,920 | 3 identical |
| Offchain proof to fresh second canister update | 47,015,059 | 1 |

Proof length is 1,026 bytes. Selected update body is 42,865,182 instructions;
included page charges are 1,200,000. The current baseline's included page
charges are 1,120,000. Whole, body, page and phase views overlap.

Exact percentage calculations:

- Update: `(57,207,852-47,015,059)/57,207,852` = **17.8171223768%**.
- Same final artifact/query W6: whole query improves **8.3387623151%**;
  proof phase improves **20.4354359778%**.
- Initial matrix-first W7 reference 195,963,497 / 82,702,051 to final selected
  W6 175,383,537 / 62,121,561 gives **10.5019354702%** whole and
  **24.8851023054%** phase. This is explicitly a comparison across
  implementations and W7-to-W6 tuning, rather than an isolated kernel change.
- The selected query costs 62,095,772 more whole instructions than the
  filter-only query. A query plus selected update costs more total instructions
  than filter-only plus ordinary update; the report correctly explains this.

All 42 cells exist: b8/16/32, t128/160, W2..8. All six minima in the report
match the screen. The cheapest observed query is b32/t128/four-column/W7 at
173,504,504 instructions; its best update is 48,794,038, so the lower replicated
cost selects b16. Each nonselected screen cell has one sample. The streamed
experiment lost all 18 matched cells by 9,032,801 to 22,392,878 query instructions;
its source removal is consistent with the report.

## Exact evidence checks

Audited all **159** final trace captures: **98 real query executions and 61
updates**, one execution row per capture. Verified every compressed trace hash,
raw JSON hash, byte count, native instruction/page totals, availability flags,
memory completeness, module identity, state disposition, and corresponding
request/response Wire byte hash and length. All 98 query callers are distinct.
There are no dropped executions/instructions, truncated execution details,
runtime-cost truncations or incomplete totals.

Both profiled executions have **zero observer instruction delta**, complete
block/API/page ledgers, zero adjustment/unexplained instructions, and exact
reconciliation with whole-call instructions. Their origin maps are retained
without truncation. Source lines resolve for 554/600 sampled query points and
500/540 update points. Both bounded physical-stack captures are partial; the
report now states that qualification instead of claiming complete source or
call-stack attribution.

All **95** successful proof replies match the frozen independent Noble/OpenSSL
oracle hashes: 28 b8, 39 b16, 28 b32. Every reply records 105 independent checks,
zero aggregate filter attempts, the same 100 accepted complete records,
rejected indices 100..104 and no malformed-input errors. Checked proof hashes:

- b8: `b622ed509eeb7f61360a57a933c65a82fd4a6a638486f56b55272971621c957f`
- b16: `585f5e49fc6ca64900d88d98b6279e47b7420d60f7d18f1008523f0b75ce4d0e`
- b32: `b6a0844cf620acfaef560014c3239e3b2354367e90ee22b0c45756f40b467994`

All five final adversarial calls reject: altered point bytes, record order,
message, a well-formed invalid signature, and proof truncation. Parse errors and
well-formed false equations are correctly distinguished in the receipts.

The offchain call uses a distinct fresh canister. Its guest call history is
exactly noop then the certificate update, with zero prior queries. Its entire
20,533-byte request matches the query-backed update byte-for-byte, SHA256
`d1b05533d82d2ec2b01785c0ae02ba953fc3620f672e713e79797aef83a5ac2d`.
Whole instruction delta is exactly zero.

## Identities and closure

- Final Wasm: `b8af80d6b67a3bf777d9b1b299edb21e9b884e80538b346a3fb2bf2d38ba3fad`.
- Frozen PocketIC: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- Final corpus: `aa57012f09c05b6dca13daa8d0158c0530bf80a0789ac5ef5b8a6e57a78def49`.
- Built source commit: `aba90cfae5d75fb0ee506575441bb0406c062b48`.

Matrix-first, scalar-Horner, streamed and final sessions all record exit code 0
and the same frozen PocketIC identity. Final temporary state was removed and its
redundant owned executable was removed after shutdown. The report retains the
experimental Fiat–Shamir/outer-batch security qualification, host-time diagnostic
scope, explicit scratch-versus-peak-memory distinction and N100-only claim.

No numeric or evidence concern remains. The final source review, carry failure
and fix, and rejected streamed source review remain separate private notes.
