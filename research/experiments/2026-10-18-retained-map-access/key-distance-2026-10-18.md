# Map key distance: 18 October 2026

With 100,000 entries, native retained Map is faster than stable for repeated or nearby lookups inside one call, but slower for the far-key trace. Key placement matters. This comparison uses ordinary public lookup calls throughout; it does not substitute an admitted-reader optimization.

## Instructions per lookup

Body instructions include scoped root access and finalization, but exclude argument decoding and reply encoding. Separate-call averages include all 32 calls. One-call averages divide the full 32-lookup body by 32; none of these cases has an explicit warmup. Three trials produced identical measurements for each trace.

| Trace | Storage/control | 32 separate calls: avg per lookup | Separate-call min–max | 32 lookups in one call: avg per lookup | One-call total |
|---|---|---:|---:|---:|---:|
| Same | Native retained | 256,398 | 256,398–256,398 | 10,791 | 345,315 |
| Same | Stable | 111,077 | 111,077–111,077 | 25,928 | 829,693 |
| Same | Rust heap BTreeMap | 81,988 | 81,988–81,988 | 3,484 | 111,500 |
| Near | Native retained | 329,150 | 256,398–336,824 | 18,543 | 593,368 |
| Near | Stable | 111,031 | 110,859–111,089 | 30,882 | 988,222 |
| Near | Rust heap BTreeMap | 12,001 | 1,787–82,093 | 3,498 | 111,926 |
| Far | Native retained | 444,214 | 336,180–496,985 | 131,108 | 4,195,441 |
| Far | Stable | 113,526 | 110,859–190,913 | 28,377 | 908,057 |
| Far | Rust heap BTreeMap | 14,600 | 1,448–82,253 | 8,596 | 275,088 |

The same native tree algorithm on runtime heap memory is also measured. Its per-lookup one-call costs are 5,960 (same), 13,715 (near), and 101,280 (far), compared with retained 10,791, 18,543 and 131,108. The standard-library BTreeMap has a different algorithm and layout; it is not an identical-algorithm control.

## Observed complete-update cycle debit

These are direct PocketIC cycle-balance differences, including complete update charging and any other charged debits. No conversion to instructions is applied. The 32-call total sums 32 paid updates; the one-call column is one paid update. This exposes work outside the body timer. In particular, the std BTreeMap has a reproducible large debit outside the measured body, so its low body count does not establish the cheapest complete update. That extra debit remains unattributed.

| Trace | Storage/control | 32 separate calls, total cycles | 32 lookups in one call, cycles |
|---|---|---:|---:|
| Same | Native retained | 292,497,728 | 9,823,528 |
| Same | Stable | 283,109,760 | 10,789,552 |
| Same | Rust heap BTreeMap | 709,133,184 | 22,725,630 |
| Near | Native retained | 297,153,834 | 10,319,634 |
| Near | Stable | 283,106,818 | 11,106,610 |
| Near | Rust heap BTreeMap | 704,654,036 | 22,726,482 |
| Far | Native retained | 304,517,980 | 17,523,780 |
| Far | Stable | 283,266,488 | 10,946,280 |
| Far | Rust heap BTreeMap | 704,500,360 | 22,892,806 |

## Why the first heap lookup costs 81,988 body instructions

The map is already populated before measurement; this cost is not construction of 100,000 entries. A matched same-execution probe uses the exact std BTreeMap lookup path twice: once before the hot timer and once inside it. The ordinary first lookup has 81,230 hot instructions; the warmed second lookup has 1,230. The measured difference is exactly 80,000 instructions. The entire two-lookup probe takes 82,950 body instructions, versus 81,988 for the ordinary single lookup.

That 80,000 difference matches the pinned IC first-access charge for a 64 KiB tracking region. It is evidence consistent with first-access metering, not per-body page-fault telemetry or an exact attribution of every instruction. The charge can be paid again in a new actor call; merely retaining the heap between calls does not retain the execution’s first-access accounting. Regions touched by decoding or runtime setup before the timer can also make some keys appear much cheaper inside the body. The latter is an interpretation, not a measured physical-address map.

Explicit warm controls are separate from the main tables. Warm behavior is not uniformly beneficial on the encoded stable path: its one-key first-pass interval is 21,083 instructions and its second timed lookup is 333,162; the far-32 first/second intervals are 817,771 / 4,890,620. Those recorded results are not removed or described as a warm-speed improvement; their cause requires separate profiling.

## Exact traces

All maps contain even keys `2*rank` for ranks 0 through 99,999, inserted in the same deterministic shuffled order. “Near” and “far” refer to ordered key space, not physical addresses. Shuffled insertion and different algorithms mean physical proximity is unknown.

- Same: key 100,000 repeated 32 times.
- Near: keys 100,000, 100,002, …, 100,062 (32 contiguous ordered ranks).
- Far: choose 32 ranks `floor(i*99_999/31)` for `i=0..31`, then alternate the lowest and highest remaining selected rank. This includes both ends of the map.
- The older stride-based spread control also remains in the raw results; it is not substituted for this far trace.

The table below records the exact far-key request order and each separate-call body count from trial 1; trials 2 and 3 match. All per-call hot intervals, balances, memory and other traces are retained in the raw JSON.

| Call | Key | Retained body | Stable body | Heap BTreeMap body | Same native core heap body |
|---:|---:|---:|---:|---:|---:|
| 1 | 0 | 336,180 | 190,913 | 1,448 | 242,040 |
| 2 | 199,998 | 417,251 | 110,988 | 2,818 | 323,111 |
| 3 | 6,450 | 416,525 | 110,971 | 2,128 | 242,385 |
| 4 | 193,546 | 416,614 | 111,072 | 2,073 | 322,470 |
| 5 | 12,902 | 416,398 | 110,965 | 1,918 | 322,254 |
| 6 | 187,094 | 496,902 | 110,859 | 82,213 | 402,762 |
| 7 | 19,354 | 496,686 | 111,078 | 1,903 | 402,546 |
| 8 | 180,642 | 496,787 | 111,131 | 2,233 | 402,647 |
| 9 | 25,806 | 496,479 | 111,083 | 1,883 | 402,339 |
| 10 | 174,190 | 416,223 | 110,971 | 2,108 | 322,079 |
| 11 | 32,256 | 496,925 | 110,859 | 1,693 | 402,785 |
| 12 | 167,740 | 496,824 | 111,066 | 2,198 | 402,684 |
| 13 | 38,708 | 416,456 | 111,018 | 2,113 | 322,316 |
| 14 | 161,288 | 496,856 | 111,078 | 2,143 | 402,716 |
| 15 | 45,160 | 416,594 | 110,971 | 2,233 | 322,454 |
| 16 | 154,836 | 496,663 | 110,960 | 2,458 | 402,523 |
| 17 | 51,612 | 416,571 | 111,030 | 2,198 | 322,431 |
| 18 | 148,384 | 496,663 | 111,036 | 1,918 | 402,523 |
| 19 | 58,062 | 496,824 | 111,083 | 82,253 | 402,684 |
| 20 | 141,934 | 496,778 | 111,071 | 2,513 | 402,638 |
| 21 | 64,514 | 496,534 | 111,018 | 2,218 | 402,394 |
| 22 | 135,482 | 416,444 | 111,089 | 1,743 | 322,300 |
| 23 | 70,966 | 416,732 | 111,072 | 82,113 | 322,592 |
| 24 | 129,030 | 496,856 | 111,030 | 2,248 | 402,716 |
| 25 | 77,418 | 496,985 | 111,077 | 2,108 | 322,845 |
| 26 | 122,578 | 416,778 | 111,029 | 1,822 | 322,638 |
| 27 | 83,870 | 417,017 | 111,024 | 2,233 | 322,877 |
| 28 | 116,126 | 336,994 | 111,030 | 2,038 | 242,854 |
| 29 | 90,320 | 416,709 | 111,030 | 1,813 | 402,569 |
| 30 | 109,676 | 417,086 | 111,125 | 82,178 | 242,946 |
| 31 | 96,772 | 416,741 | 111,077 | 82,233 | 322,601 |
| 32 | 103,224 | 336,787 | 111,024 | 2,012 | 242,647 |

## Memory and qualification

| Control | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|
| Native retained | 25,493,504 | 1,376,256 | 7,371,008 |
| Stable | 18,153,472 | 7,667,712 | 7,087,616 |
| Rust heap BTreeMap | 18,153,472 | 1,376,256 | 29,184 |
| Same native core on heap | 18,153,472 | 1,376,256 | 29,184 |

These are IC allocated memory capacities and Store-managed allocation counters. Runtime heap objects are outside Store counters and fit within the existing runtime allocation, so identical main capacity does not mean identical live bytes. Read traces leave the committed state and counters unchanged.

Run `2026-10-18-102809`: four controls × 100,000 entries × three trials, 192 isolated measurements and 1,536 consecutive update calls. All outcomes, source guards and actual IC lifecycle gates passed. Every same/near/far sequence uses exactly the same key list for its separate-call and single-call versions. No canister diagnostic runs between the separate updates; only non-executing PocketIC host cycle inspection occurs. Auto-progress is off, and automatic virtual-time movement is recorded.

The SDK, canister and protocol are unchanged. Strict reuse verification checked all compiled inputs and reused the original qualified `093804` Wasms byte-for-byte. Previous reports/archives are preserved.
Source-manifest SHA-256: `34b9b82239dce4759d6f1cded7336c70940245d857332fb934d0da4c53bde697`.
Runner SHA-256: `4c67b9ccbcd10883ca8f42b6aa2f2428f43819d32ae7f2b9072bfb0b2cd89d4d`.

Raw evidence: [all tables](../../archive/benchmarks/retained-results/2026-10-18-102809/report.md), [results and exact traces](../../archive/benchmarks/retained-results/2026-10-18-102809/results.json), [artifact lineage](../../archive/benchmarks/retained-results/2026-10-18-102809/build-lineage.json), and source manifests beside them. [IC interpretation and pinned implementation sources](../2026-10-18-memory/2026-10-18-retained-native-ic.md). [README](../../archive/docs/bench/retained-native/README.md) gives the reproduction commands.
