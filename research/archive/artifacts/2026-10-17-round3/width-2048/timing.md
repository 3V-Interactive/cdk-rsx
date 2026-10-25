# Radix replacement width gate

All 144 timed calls completed with exact untimed payload verification.

The same fixture compares commit `1f0076f` with the selected combination. Each observation starts in a fresh canister with 32 records of the measured width. Preparation and readback are outside the counter interval; payload construction, one ordinary `root::with` and finalization are inside. Positive percentages mean more instructions.

## Retained

| Encoded bytes | Replacements | Control instructions | Selected instructions | Change | Committed allocated bytes, control / selected | Pool reserved bytes, control / selected |
|---:|---:|---:|---:|---:|---:|---:|
| 64 | 1 | 366,948 | 366,684 | -0.07% | 46,592 / 42,496 | 16,384 / 20,480 |
| 64 | 32 | 1,366,357 | 1,060,919 | -22.35% | 46,592 / 42,496 | 16,384 / 20,480 |
| 512 | 1 | 368,157 | 370,607 | +0.67% | 71,168 / 59,136 | 16,384 / 36,864 |
| 512 | 32 | 1,377,734 | 1,114,114 | -19.13% | 71,168 / 59,136 | 16,384 / 36,864 |
| 1024 | 1 | 368,302 | 373,019 | +1.28% | 103,936 / 83,712 | 16,384 / 61,440 |
| 1024 | 32 | 1,465,516 | 1,252,438 | -14.54% | 103,936 / 83,712 | 16,384 / 61,440 |
| 1025 | 1 | 368,307 | 544,399 | +47.81% | 103,936 / 173,824 | 16,384 / 151,552 |
| 1025 | 32 | 1,465,676 | 1,640,289 | +11.91% | 103,936 / 173,824 | 16,384 / 151,552 |
| 2048 | 1 | 535,532 | 548,296 | +2.38% | 169,472 / 173,824 | 16,384 / 151,552 |
| 2048 | 32 | 1,964,703 | 1,764,993 | -10.16% | 169,472 / 173,824 | 16,384 / 151,552 |
| 2049 | 1 | 535,537 | 533,766 | -0.33% | 169,472 / 169,472 | 16,384 / 16,384 |
| 2049 | 32 | 1,964,863 | 1,908,191 | -2.88% | 169,472 / 169,472 | 16,384 / 16,384 |

## Stable

| Encoded bytes | Replacements | Control instructions | Selected instructions | Change | Committed allocated bytes, control / selected | Pool reserved bytes, control / selected |
|---:|---:|---:|---:|---:|---:|---:|
| 64 | 1 | 366,384 | 367,978 | +0.44% | 46,592 / 42,496 | 16,384 / 20,480 |
| 64 | 32 | 1,350,293 | 1,086,393 | -19.54% | 46,592 / 42,496 | 16,384 / 20,480 |
| 512 | 1 | 529,372 | 372,649 | -29.61% | 71,168 / 59,136 | 16,384 / 36,864 |
| 512 | 32 | 1,548,745 | 1,277,873 | -17.49% | 71,168 / 59,136 | 16,384 / 36,864 |
| 1024 | 1 | 537,049 | 538,999 | +0.36% | 103,936 / 83,712 | 16,384 / 61,440 |
| 1024 | 32 | 1,699,797 | 1,484,975 | -12.64% | 103,936 / 83,712 | 16,384 / 61,440 |
| 1025 | 1 | 537,056 | 547,086 | +1.87% | 103,936 / 173,824 | 16,384 / 151,552 |
| 1025 | 32 | 1,700,021 | 1,699,396 | -0.04% | 103,936 / 173,824 | 16,384 / 151,552 |
| 2048 | 1 | 542,600 | 552,620 | +1.85% | 169,472 / 173,824 | 16,384 / 151,552 |
| 2048 | 32 | 2,081,511 | 1,860,643 | -10.61% | 169,472 / 173,824 | 16,384 / 151,552 |
| 2049 | 1 | 542,607 | 540,836 | -0.33% | 169,472 / 169,472 | 16,384 / 16,384 |
| 2049 | 32 | 2,081,735 | 2,025,063 | -2.72% | 169,472 / 169,472 | 16,384 / 16,384 |

These are separate three-trial medians, not an aggregate score. Encoded sizes include the eight-byte Radix value header. Memory columns are committed snapshots, not peak usage or allocation traffic; [raw summary](timing-summary.json) includes every sample, full Store counters and IC memory capacities. The comparison does not isolate Radix from other selected changes.
