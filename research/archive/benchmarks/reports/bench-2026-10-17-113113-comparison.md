# Hash32 inline-leaf geometry screen

**358 cases improve, 37 tie and 127 regress in both instruction intervals**, against accepted `cf3cede` / `055802`. The complete 522-case HashMap/HashSet catalog covers 100, 10,000 and 100,000 entries in both placements. One exploratory candidate trial is compared with three control trials; repeatability is unestablished. Root is choosing between 16/32/64; the object-ABI successor and final qualification remain pending.

The candidate keeps branch fanout 16, with leaf capacity 32 and 776-byte nodes. These scalar primitive-inline measurements do not establish general object/reference-bearing performance.

At 100k entries, cells show **055802 control body/inner → candidate body/inner instructions**. Batch rows contain 32 operations in one update; full iteration is one update. Clear totals 98 bounded updates; population totals 196.

| Collection / operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 421,018/335,744 → 260,146/174,872 | 186,180/100,684 → 186,843/101,223 |
| Map: single miss | 340,209/254,935 → 260,759/175,485 | 185,228/99,732 → 187,456/101,836 |
| Map: single new put | 682,510/596,748 → 438,326/352,564 | 766,826/680,728 → 443,492/357,384 |
| Map: single existing put | 591,994/506,232 → 436,140/350,378 | 437,429/351,331 → 442,382/356,274 |
| Map: get 32 hits | 6,648,328/6,563,199 → 2,307,350/2,222,221 | 892,485/807,010 → 902,611/817,140 |
| Map: insert 32 new | 7,559,651/7,473,677 → 6,086,659/6,001,042 | 6,732,050/6,645,698 → 6,337,951/6,251,992 |
| Map: prefix 32 | 2,731,927/2,646,533 → 416,456/330,938 | 2,674,496/2,588,880 → 262,336/176,451 |
| Map: full iteration | 395,776,050/395,690,776 → 129,242,993/129,157,719 | 454,763,765/454,678,155 → 135,633,935/135,548,315 |
| Map: full clear | 6,611,587,802/6,603,151,178 → 586,872,431/578,467,766 | 6,589,490,110/6,581,030,536 → 597,362,057/588,923,504 |
| Map: population | 6,327,246,085/6,310,345,718 → 3,784,809,517/3,767,984,833 | 6,466,418,728/6,449,447,767 → 4,150,776,295/4,133,880,526 |
| Set: single new insert | 682,643/596,881 → 438,556/352,794 | 766,745/680,761 → 443,733/357,625 |
| Set: full iteration | 332,977,677/332,892,403 → 119,735,386/119,650,112 | 381,665,392/381,579,782 → 126,126,328/126,040,708 |
| Set: full clear | 6,599,192,702/6,590,756,078 → 586,877,527/578,472,862 | 6,577,096,088/6,568,636,514 → 597,368,231/588,929,678 |

At 100k, Map population body improves **40.18% retained / 35.81% stable**, full clear 91.12%/90.93%, and full iteration 67.34%/70.17%. Stable single hit/miss/get-32 regress **0.36%/1.20%/1.13% body**, and existing put rises 1.13%. Relative to [Hash16](bench-2026-10-17-112421-comparison.md) and [Hash64](bench-2026-10-17-112609-comparison.md), Hash32 has the lowest measured 100k allocation and fastest population, but does not win every point, batch or scan workload.

Worst body regression: stable 10k Set `insert_new_batch32`, 4,314,370/4,228,018 → 4,864,976/4,779,017 (**+550,606 body; +12.76% body/+13.03% inner**). At 100 entries, stable Map miss-batch rises 290,928/205,349 → 321,477/235,867 (+30,549 body; +10.50%/+14.86%, the largest inner percentage). The 100k worst body percentage is stable Set mixed-32 extension, +3.28%. [All 127 residuals](../../artifacts/2026-10-17-round7/hash-inline32/comparison/regressions.csv) remain visible.

Memory is mixed: operation rows split **20,972 ties / 7,786 decreases / 2,562 increases**; population rows split 160/60/20. Both collections/placements at 100k use **28,651,264 → 6,316,032 allocated block bytes**, but at 10k this grows **2,326,272 → 2,871,296**, and at 100 grows 36,608 → 36,864. At 100k retained Wasm capacity falls 46,465,024 → 24,444,928 bytes (stable remains 65,536); stable-placement stable capacity falls 29,687,808 → 7,667,712 (Wasm remains 18,153,472). Internal counters overlap; committed snapshots exclude transient peaks, traffic and dirty pages.

[55 native checks passed](../../artifacts/2026-10-17-round7/hash-inline32/native-execution.json); [guards and cleanup closed](../../artifacts/2026-10-17-round7/hash-inline32/completed.json). Read workloads run inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid/host verification and are not whole billed-call costs. Bounded clear uses separate updates, not time slicing.

[Full instructions](../../artifacts/2026-10-17-round7/hash-inline32/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/hash-inline32/comparison/population-memory.csv) · [raw run](../results/2026-10-17-113113/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/hash-inline32/candidate.json) · [patch](../../../experiments/2026-10-17-round7/hash-inline32/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/hash-inline32/comparison/summary.json).

Comparison SHA-256: `b40b8025b3b090f01fb0c1f66b5b9adc2b1997ccd17e98bfd9f1bbf756edca25`. Source SHA-256: `9d11ebf648e8be5c561c91000ee257e24504c317e93d4fd942c60575ca096d47`.
