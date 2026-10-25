# Independent sketch/filter measured review

**Frozen PASS.** Selected Main `17c8cec7` versus qualified previous Main/b20da386. Root reports all four Main gates PASS; this independent review checks complete saved rows, requests, oracles, results, model validations and bounded profile summaries. Root owns full raw trace audits. No source edits or builds were made during this review.

## Final Main

All207 owned cases improve complete endpoint instructions. All6,624 owned saved business replies match exactly after excluding only body instruction counters; request dimensions, starts/counts,32 samples and stored accuracy/frequency/model validations match. Heap fees, accessed heap regions and dirty heap regions are unchanged in all207 cases. All37 supplementary request/oracle sets and1,184 normalized public replies also match, including cases outside this ownership. These are case counts, not a mixed-workload instruction sum or application throughput model.

| Family | Matched cases | Lower / equal / higher instructions |
| --- | ---: | ---: |
| BlockedBloomFilter | 75 | 75 / 0 / 0 |
| MinimaHll | 31 | 31 / 0 / 0 |
| CountMinSketch | 26 | 26 / 0 / 0 |
| BlockedCountingBloom | 32 | 32 / 0 / 0 |
| CuckooFilter | 19 | 19 / 0 / 0 |
| FrozenBinaryFuse | 24 | 24 / 0 / 0 |

| Critical complete endpoint | Before | Selected Main | Delta | Change |
| --- | ---: | ---: | ---: | ---: |
| hll-p12-estimate | 870,184 | 869,962 | -222 | -0.02551% |
| hll-p14-estimate | 1,241,937 | 1,241,403 | -534 | -0.04300% |
| hll-p16-estimate | 2,740,822 | 2,739,040 | -1,782 | -0.06502% |
| hll-p12-build-observe-merge-estimate-verify-drop-1 | 1,608,507.375 | 1,607,179.375 | -1,328 | -0.08256% |
| hll-p12-build-observe-merge-estimate-verify-drop-32 | 1,646,191.90625 | 1,635,194.71875 | -10,997.1875 | -0.66804% |
| count-min-merge | 2,201,075 | 1,924,210 | -276,865 | -12.57863% |
| countmin-build-sparsemerge-verify-drop-32 | 2,006,573.875 | 1,964,677.875 | -41,896 | -2.08794% |
| countmin-build-sparsemerge-verify-drop-512 | 4,551,447.875 | 3,931,151.875 | -620,296 | -13.62854% |
| counting-insert-1-batch | 904,346.40625 | 900,822.125 | -3,524.28125 | -0.38970% |
| counting-remove-1-batch | 904,353.40625 | 900,830.125 | -3,523.28125 | -0.38959% |
| cuckoo-buckets128-build-insert-full-verify-drop-192 | 1,604,665.875 | 1,551,094.3125 | -53,571.5625 | -3.33849% |
| cuckoo-buckets128-build-insert-full-verify-drop-480 | 2,921,020.6875 | 2,754,089.8125 | -166,930.875 | -5.71481% |
| cuckoo-buckets128-build-insert-full-verify-drop-640 | 9,540,563.78125 | 6,321,665.59375 | -3,218,898.1875 | -33.73908% |

CountMin dense hit/miss estimates, all scalar/sparse/dense/default adds, dense merge and sparse merge32/512 improve. Every counting-Bloom query/mutation, fuse scalar/grouped query, Cuckoo ordinary read/mutation and Cuckoo192/480/640 complete builder improves. Bloom production source was unchanged in the owned patch; its gains are shared-engine/hash/compiler composition, with no Bloom-specific rewrite claim.

## Rejected HLL unroll

Combined candidate0c2cd9ee passed correctness but had exactly four owned instruction regressions: P12/P14/P16 full estimates and the P12 single-key complete builder; all were computation changes with unchanged heap metrics. Candidate full estimates were875082/1276219/2886496 versus baseline870184/1241937/2740822 (+4898/+34282/+145674). P12 builder count1 was+8912. The candidate review preserves all207 rows and these failures in measured-review-candidate.json.

Root applied hll-reject.patch (SHA256 `aabd17c0e4668856ad9ffd6d1792bdae546a2f83a0f3e8aa3487e088874d4a45`): production hll.rs restored exactly to b20, with the added P8..16 independent-histogram/every-invalid-rank/four-position test adapted to public estimate over owned stable bytes. Frozen c was not edited; git apply --check passed. Final Main qualifies the restored loop with the new shared engine, without another experimental cohort. The final rows above show all four HLL regressions are reversed.

Actual WABT1.0.36 raw-code disassembly supplies a plausible mechanism, not full dynamic attribution: baseline P12 function152 starts0x00cc6d, histogram loop0x00cd55 (WAT20561..20620); candidate function155 starts0x00dc19, loop0x00dcff (WAT22243..22362). Baseline already auto-unrolls two lanes with i64.load8_u; explicit four-lane candidate code loads three lanes as i32, then emits i32.and255, i64.extend_i32_u and i64.and255 around checks/indexing, plus extra Result/error-local setup. Valid steady-loop syntactic opcodes are53 per2 registers versus113 per4, excluding structural markers and the skipped error exit. These opcode counts are NOT IC weighted charges. hll-p12-loop-analysis.json pins raw hashes, function locations and both loop fragments. No new profile run or unsupported P12 stack attribution was claimed.

## Coverage and limits

- Ownership covers six families: core51 cases (HLL27/Bloom24), sketches144, supplementary12. Public API/geometry coverage is bounded; every family was not rewritten and every API was not timed. Fuse construction/retry/replace remain native/reference/fault coverage here.
- The independent CountMin baseline has0 zero counters, minimum97, row sums399995 and matrix SHA256 `39a78a3797209192182213d08951f0c5854e88384e7cb98e82010f4d8ddfe6ab`. All six dense hit/miss estimate rows hash/read all four rows. Its bounded diagnostic retains four direct reads and112 stable-API instruction debit. These gains do not establish an early-zero benefit; pure sparse-negative estimate timing remains unmeasured.
- Cuckoo builder cases include preparation, all failed Full attempts, every admitted-key positive verification and Drop. All32 count480 baselines admit480; count640 eventually admits506..512. First Full below15/16 occupancy is distinct from final admitted occupancy. Exact BFS/order/max64 logical visits and Full byte immutability have native reference/fault coverage. No Cuckoo Full profile or causal per-patch cost isolation is claimed.
- Keep complete totals, body counters, heap tracking and capacity separately. No subtraction of setup/preparation/sorting/verification/Drop. Bounded profiles cover only their named cases; no full-stack/API attribution is inherited by P12 estimates, sparse CMS merge or Cuckoo640. No stable byte lengths are reconstructed from unrecorded event debits.
- Relative to older dd497158, P12 full estimate still rises861961→869962 (+8001,+0.92823%); the new-round prior-Main denominator870184→869962 improves. Retain both denominators instead of hiding that older regression.

## Frozen evidence

Final Main core Wasm SHA256: `9efdb6c57db8e0fff3079e73fe586dc631d0ddabb61c1347984324b4d15185ac`.

measured-review-main.json pins all before/after result files and every owned per-function metric; measured-review-candidate.json preserves the rejected cohort. hll-reject.patch and hll-p12-loop-analysis.json preserve rejection/source-code rationale. Full local raw/debug/source artifacts and their audit scope remain with the root operator.
