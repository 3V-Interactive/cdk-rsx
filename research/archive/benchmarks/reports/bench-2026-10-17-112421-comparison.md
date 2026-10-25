# Hash16 inline-leaf geometry screen

The primitive-only candidate produces **416 improvements, 39 ties and 67 regressions in both body and inner instructions**, against accepted `cf3cede` / `055802`. HashMap contributes 259/18/41; HashSet 157/21/26. All 522 catalog cases cover 100, 10,000 and 100,000 entries in both placements. This is one exploratory candidate trial versus three control trials; repeatability is not established. Geometry selection awaits Hash64, and the object-ABI successor and final qualification remain pending.

The geometry is branch fanout 16, leaf capacity 16, 392-byte nodes. These scalar fixtures exercise inline primitive storage; they do not establish general object/reference-bearing performance.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Batch rows contain 32 operations in one update; full iteration is one update. Clear totals 98 bounded updates and population totals 196; neither is a single time-sliced update.

| Collection / operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 421,018/335,744 → 340,376/255,102 | 186,180/100,684 → 185,395/99,899 |
| Map: single miss | 340,209/254,935 → 340,345/255,071 | 185,228/99,732 → 185,364/99,868 |
| Map: single new put | 682,510/596,748 → 513,305/427,543 | 766,826/680,728 → 438,375/352,277 |
| Map: single existing put | 591,994/506,232 → 510,750/424,988 | 437,429/351,331 → 435,829/349,731 |
| Map: get 32 hits | 6,648,328/6,563,199 → 4,148,186/4,063,057 | 892,485/807,010 → 787,767/702,292 |
| Map: insert 32 new | 7,559,651/7,473,677 → 7,011,469/6,925,852 | 6,732,050/6,645,698 → 6,278,768/6,192,805 |
| Map: prefix 32 | 2,731,927/2,646,533 → 607,025/521,631 | 2,674,496/2,588,880 → 459,360/373,609 |
| Map: full iteration | 395,776,050/395,690,776 → 250,125,995/250,040,721 | 454,763,765/454,678,155 → 274,232,214/274,146,604 |
| Map: full clear | 6,611,587,802/6,603,151,178 → 3,174,971,356/3,166,566,691 | 6,589,490,110/6,581,030,536 → 3,174,879,675/3,166,453,274 |
| Map: population | 6,327,246,085/6,310,345,718 → 5,207,543,247/5,190,718,563 | 6,466,418,728/6,449,447,767 → 5,363,289,050/5,346,398,516 |
| Set: single new insert | 682,643/596,881 → 513,535/427,773 | 766,745/680,761 → 438,391/352,407 |
| Set: full iteration | 332,977,677/332,892,403 → 240,573,855/240,488,581 | 381,665,392/381,579,782 → 264,680,074/264,594,464 |
| Set: full clear | 6,599,192,702/6,590,756,078 → 3,174,976,452/3,166,571,787 | 6,577,096,088/6,568,636,514 → 3,174,885,849/3,166,459,448 |

Map single-new-put body improves 24.79% retained / 42.83% stable, but stable single-hit improves only 0.42% and single-miss increases by 136 instructions. Full-clear body improves 51.73–51.98% across both collections/placements. The worst regression is retained 100-entry Map `get_miss_batch32`: 178,777/93,534 → 183,767/98,524 (**+4,990; +2.79% body / +5.33% inner**). [All 67 residuals](../../artifacts/2026-10-17-round7/hash-inline16/comparison/regressions.csv) are included.

No observed memory metric increases: 17,358 operation-memory rows tie and 13,962 decrease; population rows split 132 ties / 108 decreases. At 100k, both collections and placements use **153,766 → 53,766 private slots** and **28,651,264 → 22,044,160 allocated block bytes**. Retained Wasm capacity falls 46,465,024 → 40,173,568 bytes (stable remains 65,536); stable-placement stable capacity falls 29,687,808 → 23,396,352 (Wasm remains 18,153,472). These overlap as storage measures and must not be added; committed snapshots do not measure transient peaks, traffic or dirty pages.

[55 native checks passed](../../artifacts/2026-10-17-round7/hash-inline16/native-execution.json); the earlier [import-only failed attempt](../../artifacts/2026-10-17-round7/hash-inline16/native-import-failure/native-execution.json) remains preserved. [Source guards and cleanup closed](../../artifacts/2026-10-17-round7/hash-inline16/completed.json). Reads execute inside updates: body includes scope entry/finalization, inner excludes it, and both exclude Candid/host verification. Neither interval is whole billed-call work.

[Full instructions](../../artifacts/2026-10-17-round7/hash-inline16/comparison/instructions.csv) · [population memory](../../artifacts/2026-10-17-round7/hash-inline16/comparison/population-memory.csv) · [raw run](../results/2026-10-17-112421/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/hash-inline16/candidate.json) · [patch](../../../experiments/2026-10-17-round7/hash-inline16-v2/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/hash-inline16/comparison/summary.json).

Comparison SHA-256: `7b9fc47f1b9e8cceeb627a08adadbbd634b1f839c48469a95624c3e40de38a7f`. Source SHA-256: `2d66b4698799d41ae506dcbb65286a4c563f208d721ba2088ca91d9eeaa5bea5`.
