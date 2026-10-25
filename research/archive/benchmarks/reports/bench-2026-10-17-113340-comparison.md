# Selected Hash32 object-ABI screen

**Selected for combined qualification; final acceptance remains pending.** This successor uses fixed reference-free object layouts for the selected 32-entry leaf profile. The [primitive Hash32 screen](bench-2026-10-17-113113-comparison.md) and this run have byte-identical instruction, regression, operation-memory and population-memory CSVs: **358 improvements, 37 ties and 127 regressions in both intervals** against accepted `cf3cede` / `055802`.

The complete 522-case HashMap/HashSet scalar catalog covers 100, 10,000 and 100,000 entries in both placements. One candidate trial versus three control trials does not establish candidate repeatability. The scalar measurements do not measure derived-record performance.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Each row is one update except clear, which totals 98 separate bounded updates.

| Collection / operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 421,018/335,744 → 260,146/174,872 | 186,180/100,684 → 186,843/101,223 |
| Map: single miss | 340,209/254,935 → 260,759/175,485 | 185,228/99,732 → 187,456/101,836 |
| Map: single new put | 682,510/596,748 → 438,326/352,564 | 766,826/680,728 → 443,492/357,384 |
| Map: single existing put | 591,994/506,232 → 436,140/350,378 | 437,429/351,331 → 442,382/356,274 |
| Map: get 32 hits | 6,648,328/6,563,199 → 2,307,350/2,222,221 | 892,485/807,010 → 902,611/817,140 |
| Map: full clear | 6,611,587,802/6,603,151,178 → 586,872,431/578,467,766 | 6,589,490,110/6,581,030,536 → 597,362,057/588,923,504 |
| Set: single new insert | 682,643/596,881 → 438,556/352,794 | 766,745/680,761 → 443,733/357,625 |
| Set: full clear | 6,599,192,702/6,590,756,078 → 586,877,527/578,472,862 | 6,577,096,088/6,568,636,514 → 597,368,231/588,929,678 |

The inherited tradeoffs remain: stable 100k Map hit/miss/get-32 body rises 0.36%/1.20%/1.13%. Worst body loss is stable 10k Set insert-32, **+550,606 / +12.76% body** (+13.03% inner); worst inner percentage is stable 100-entry Map miss-32, +10.50% body/+14.86% inner. [All 127 residuals](../../artifacts/2026-10-17-round7/hash-object32/comparison/regressions.csv) are preserved.

Allocated block bytes for both collections and placements:

| Entries | Control | Object32 |
|---:|---:|---:|
| 100 | 36,608 | 36,864 |
| 10,000 | 2,326,272 | 2,871,296 |
| 100,000 | 28,651,264 | 6,316,032 |

Operation-memory rows include 20,972 ties, 7,786 decreases and 2,562 increases; memory does not improve at every size. At 100k retained Wasm capacity is 46,465,024 → 24,444,928 bytes, and stable-placement stable capacity is 29,687,808 → 7,667,712. Committed counters overlap and do not measure transient peaks, allocation traffic or dirty pages.

[60 native checks passed](../../artifacts/2026-10-17-round7/hash-object32/native-execution.json), including derived `Persistent` key/value records through inline and collision entries, object-layout identity and object/wire encoding distinctions. The fresh 12-Wasm new-collection qualification is still pending; native correctness is not a substitute for that IC evidence. [Source guards and cleanup closed](../../artifacts/2026-10-17-round7/hash-object32/completed.json).

Reads execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid/host verification and are not whole billed-call costs.

[Full instructions](../../artifacts/2026-10-17-round7/hash-object32/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/hash-object32/comparison/population-memory.csv) · [raw run](../results/2026-10-17-113340/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/hash-object32/candidate.json) · [patch](../../../experiments/2026-10-17-round7/hash-object32/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/hash-object32/comparison/summary.json).

Comparison SHA-256: `c97d35e0c6e42fadb4d0e5672b4e714ae7e833ecc1d93d02e1538fc603ecaded`. Source SHA-256: `fd9f9519e9810ac4b713772d496d3eefc05cfc14abae9ca240174c8b4ec96522`.
