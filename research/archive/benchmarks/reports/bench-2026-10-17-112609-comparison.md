# Hash64 inline-leaf geometry screen

**353 cases improve, 36 tie and 133 regress in both instruction intervals** against accepted `cf3cede` / `055802`. HashMap contributes 214/18/86; HashSet 139/18/47. All 522 catalog cases cover 100, 10,000 and 100,000 entries in both placements: one exploratory candidate trial versus three control trials. Repeatability is unestablished; geometry selection, the object-ABI successor and final qualification remain pending.

Branch fanout remains 16; leaf capacity becomes 64 and node size 1,552 bytes. These are primitive-inline scalar results, not a general object/reference-bearing performance claim.

At 100k entries, cells show **055802 control body/inner → candidate body/inner instructions**. Batch rows contain 32 operations in one update; full iteration is one update. Clear totals 98 bounded updates and population totals 196.

| Collection / operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 421,018/335,744 → 260,142/174,868 | 186,180/100,684 → 190,433/104,832 |
| Map: single miss | 340,209/254,935 → 260,755/175,481 | 185,228/99,732 → 191,046/105,445 |
| Map: single new put | 682,510/596,748 → 440,559/354,797 | 766,826/680,728 → 449,319/363,230 |
| Map: single existing put | 591,994/506,232 → 438,346/352,584 | 437,429/351,331 → 448,182/362,093 |
| Map: get 32 hits | 6,648,328/6,563,199 → 3,107,460/3,022,331 | 892,485/807,010 → 761,075/675,336 |
| Map: insert 32 new | 7,559,651/7,473,677 → 6,037,719/5,952,102 | 6,732,050/6,645,698 → 5,973,781/5,887,554 |
| Map: prefix 32 | 2,731,927/2,646,533 → 336,406/250,888 | 2,674,496/2,588,880 → 346,570/260,691 |
| Map: full iteration | 395,776,050/395,690,776 → 125,011,004/124,925,730 | 454,763,765/454,678,155 → 131,922,444/131,836,843 |
| Map: full clear | 6,611,587,802/6,603,151,178 → 492,013,528/483,608,863 | 6,589,490,110/6,581,030,536 → 489,417,145/480,979,181 |
| Map: population | 6,327,246,085/6,310,345,718 → 5,963,158,822/5,946,334,138 | 6,466,418,728/6,449,447,767 → 6,595,756,879/6,578,863,133 |
| Set: single new insert | 682,643/596,881 → 440,793/355,031 | 766,745/680,761 → 449,564/363,475 |
| Set: full iteration | 332,977,677/332,892,403 → 115,506,668/115,421,394 | 381,665,392/381,579,782 → 122,418,108/122,332,507 |
| Set: full clear | 6,599,192,702/6,590,756,078 → 492,018,624/483,613,959 | 6,577,096,088/6,568,636,514 → 489,423,319/480,985,355 |

At 100k, Map full-clear body improves 92.56% retained / 92.57% stable, and full iteration improves 68.41% / 70.99%. Compared with [Hash16](bench-2026-10-17-112421-comparison.md), Hash64 further improves those scans/clears and retained point workloads, but worsens stable single hit/miss, existing/new put and population. Against baseline, stable single hit/miss/existing-put regress **2.28%/3.14%/2.46% body**; stable population regresses 2.00% Map and 2.24% Set. This is a tradeoff, not a universal geometry win.

The largest relative loss is retained 100-entry Set `take_miss_single`: 98,051/12,289 → 178,129/92,367 (**+80,078; +81.67% body / +651.62% inner**). The largest absolute loss is stable 100k Set population: +143,528,962 body instructions. [All 133 residuals](../../artifacts/2026-10-17-round7/hash-inline64/comparison/regressions.csv) are preserved.

Memory improves at 100k but increases for small maps. Operation-memory rows split **17,358 ties / 11,906 decreases / 2,056 increases**; population rows split 132/92/16. Both collections/placements at 100k use 28,651,264 → **8,967,168 allocated block bytes** and 153,766 → 4,368 private slots. Retained Wasm capacity falls 46,465,024 → 26,542,080 bytes; stable-placement stable capacity falls 29,687,808 → 9,764,864. The other backing stays 65,536 and 18,153,472 respectively. At 100 entries allocated block bytes rise **36,608 → 54,272** despite fewer private slots. Internal counters overlap; these committed snapshots exclude transient peaks and traffic.

[55 native checks passed](../../artifacts/2026-10-17-round7/hash-inline64/native-execution.json); [source guards and cleanup closed](../../artifacts/2026-10-17-round7/hash-inline64/completed.json). Reads execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid/host verification and are not whole billed-call costs. The bounded clear calls are separate updates, not time slicing.

[Full instructions](../../artifacts/2026-10-17-round7/hash-inline64/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/hash-inline64/comparison/population-memory.csv) · [raw run](../results/2026-10-17-112609/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/hash-inline64/candidate.json) · [patch](../../../experiments/2026-10-17-round7/hash-inline64-v2/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/hash-inline64/comparison/summary.json).

Comparison SHA-256: `6c141972378de14f603eac8e3531500413d021423410e54234d3b319651e6329`. Source SHA-256: `3d0605300dede3c1bdfccabd1ebc681e67bf9002f301a2283d6214efe8f35b4c`.
