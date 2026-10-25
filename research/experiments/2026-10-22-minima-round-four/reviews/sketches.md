# Actual Main round-four sketch/filter review

**Frozen independent PASS.** Selected actual Main `53f7b15f` versus previous round-three Main (`17c8cec7`, final source `ea1bf9f5`) and frozen R4 candidate `fea7cd12`. All relevant actor gates passed: core 159 rows/17 diagnostics/5 lifecycle stages; sketches 150/9/4; supplementary 37/6. Root owns complete raw/source/artifact audits; this review independently compares saved rows and the two named CountMin profiles. All three actual Main sessions completed with exit 0 and removed their temporary directories. No source edits, builds, servers or child agents were used in this review.

All 207 owned metric summaries and all 6,624 saved replies, including body counters, equal frozen C exactly. All 37 supplementary metric summaries and full saved replies equal C too. Against round-three Main, all 207 owned cases have identical requests, validation/oracle data and 6,624 normalized public replies (only body instruction counters excluded). Instructions are lower in 199 cases, equal in 8 Bloom baseline cases, higher in 0. Heap fees and accessed/dirty heap-region metrics are unchanged in every owned case. All 37 supplementary request/oracle sets and 1,184 replies also match. These are case counts, not a mixed-workload throughput aggregate.

| Family | Cases | Lower / equal / higher |
| --- | ---: | ---: |
| BlockedBloomFilter | 75 | 67 / 8 / 0 |
| MinimaHll | 31 | 31 / 0 / 0 |
| CountMinSketch | 26 | 26 / 0 / 0 |
| BlockedCountingBloom | 32 | 32 / 0 / 0 |
| CuckooFilter | 19 | 19 / 0 / 0 |
| FrozenBinaryFuse | 24 | 24 / 0 / 0 |

| Complete endpoint | Before | Main | Delta | Change |
| --- | ---: | ---: | ---: | ---: |
| hll-p12-estimate | 869,962 | 829,489 | -40,473 | -4.65227% |
| hll-p14-estimate | 1,241,403 | 1,105,465 | -135,938 | -10.95035% |
| hll-p16-estimate | 2,739,040 | 2,209,320 | -529,720 | -19.33962% |
| hll-p8-build-observe-merge-estimate-verify-drop-1 | 1,231,310.375 | 1,230,950.375 | -360 | -0.02924% |
| hll-p8-build-observe-merge-estimate-verify-drop-32 | 1,254,170.78125 | 1,249,434.53125 | -4,736.25 | -0.37764% |
| hll-p12-build-observe-merge-estimate-verify-drop-1 | 1,607,179.375 | 1,525,995.375 | -81,184 | -5.05133% |
| hll-p12-build-observe-merge-estimate-verify-drop-32 | 1,635,194.71875 | 1,549,548.96875 | -85,645.75 | -5.23765% |
| count-min-add-1-scalar | 898,112 | 897,536 | -576 | -0.06413% |
| count-min-add-1000-scalar | 3,561,729 | 2,985,729 | -576,000 | -16.17192% |
| count-min-add-32-dense | 1,572,379 | 1,433,971 | -138,408 | -8.80246% |
| count-min-add-1000-dense | 1,991,186 | 1,842,130 | -149,056 | -7.48579% |
| count-min-merge | 1,924,210 | 1,784,020 | -140,190 | -7.28559% |
| countmin-build-sparsemerge-verify-drop-32 | 1,964,677.875 | 1,880,421.09375 | -84,256.78125 | -4.28858% |
| countmin-build-sparsemerge-verify-drop-512 | 3,931,151.875 | 3,432,175.09375 | -498,976.78125 | -12.69289% |

The actual Main build preserves both selected owned commits. Its compiled CountMin/HLL source hashes exactly match the independently tested native source. No owned instruction or heap regression appears versus either denominator. HLL full estimates improve 4.65%/10.95%/19.34% at P12/P14/P16 with the same 720k heap fees. P8 uses the unchanged partial-register estimator; both P8 and P12 complete builders improve. The larger histogram adds 760 source bytes of stack, but none of these measured paths adds charged heap regions. Relative to the older dd checkpoint, P12 also improves 861,961→829,489 (−3.76722%); the primary denominator above remains round-three Main.

CountMin all 26 estimate, scalar/sparse/dense/default add and dense/sparse merge cases improve. Dense 32..1000 adds improve 7.49–8.80%; dense merge improves 7.28559%; sparse-merge complete builders 32/512 improve 4.28858%/12.69289%. Dense paths and merge retain 1,040,000 heap fees; scalar paths and sparse 32/128/256 rows retain 720,000. Allocation, initialization, preparation, verification and Drop stay included wherever the endpoint performs them.

Provider statistics remain truthful. The native gate directly observes full-span writes 16→1 at the same 65,536 bytes/16 logical pages, and a mixed partial-span case 3 calls/40 bytes/5 pages without overwriting gaps. Global overflow preflight, read order and scratch bounds remain tested. Actual bounded CountMin scalar profiles show estimate 4 stable-API events/4 direct reads/112 stable-API instructions/0 stable-region fees; add 8 events/4 direct reads/224 stable-API instructions/160k stable-region fees. Those ledgers and 720k heap fees are unchanged; static charges fall 9,760→9,472 and10,581→10,005. These two profiles do not dynamically qualify dense coalesced provider calls or byte lengths.

Limits: no per-patch causal isolation, no new full-stack HLL estimate/builder or dense CountMin merge profile, no inferred stable bytes from instruction debits, and no new early-zero timing (the existing dense frequency model contains no zero counters). Source changes remove CountMin matrix decode/re-encode passes and use a wider per-page-validated HLL histogram; the measured instruction reductions are the complete selected-Main effects. Bloom, CountingBloom, Cuckoo and Fuse owned production files are unchanged this round. All their bounded cases improve or tie; unmeasured APIs/geometries are not qualified.

`measured-review-main.json` pins all three cohorts’ result/row/profile/shutdown files, records all 207 per-function comparisons and all 37 supplementary oracle checks, and retains both scalar ledgers. Versus round-three Main, supplementary instructions are lower in 34 cases, equal in 3 and higher in 0; all heap metrics remain unchanged. `measured-review-candidate.json` and `measured-review.md` remain frozen with the experimental selection evidence. The native receipt and source review cover safety and truthful provider stats; root retains complete raw traces and exact build qualification.
