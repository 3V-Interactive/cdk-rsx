# Native retained collection benchmark

IC performance_counter(0) update intervals, not cycles or elapsed host time. Body starts after Candid request decoding and includes root access/finalization. Native batch/scan hot intervals start inside an admitted reader/writer and exclude allocation preparation; native public single-point hot intervals include collection admission. Encoded controls time ordinary view calls. WarmGet performs an untimed first lookup pass before hot timing; the timed pass outcome is verified. Full body retains that warmup cost. Isolated samples restore a snapshot before each operation. Consecutive samples restore once before 32 separate update calls, with no intervening canister query, status, snapshot or lifecycle operation. PocketIC host cycle-balance inspection records observed canister cycle debit; this is not whole-call instructions. Client request bytes are cached; every response is freshly decoded and verified.

Shared u64 traces/checksums; std heap collections have different algorithms, allocator/layout, hashing and no persistence. Exact native core heap controls share the probe/slot algorithms; heap Hash growth recomputes hashes and heap Vec growth copies old rows, unlike the retained allocation wrappers. These are not identical allocator controls. Std Hash uses a different hash function. EncodedRetained controls are explicitly historical representation controls, not the intended new retained API.

Remaining capacity subtracts committed IC allocated memory from platform limits; this is not allocator free space or a promise all remaining bytes are allocatable. Population step sums are not one atomic message. Queries verify every populated entry; all timed reads are update calls.

PocketIC 16.0.0; V1 Wasm 1,369,057 bytes; V2 1,504,281 bytes.

## Committed population memory

| Collection | Entries | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|---:|---:|
| encoded-retained-deque | 100 | 750,337 | 18,153,472 | 1,376,256 | 33,536 |
| encoded-retained-deque | 10,000 | 41,992,720 | 18,153,472 | 1,376,256 | 127,744 |
| encoded-retained-deque | 100,000 | 438,255,583 | 18,153,472 | 1,376,256 | 975,616 |
| encoded-retained-hash | 100 | 1,153,474 | 18,153,472 | 1,376,256 | 46,848 |
| encoded-retained-hash | 10,000 | 131,602,961 | 20,250,624 | 1,376,256 | 2,909,952 |
| encoded-retained-hash | 100,000 | 1,658,148,687 | 24,444,928 | 1,376,256 | 6,346,496 |
| encoded-retained-map | 100 | 2,214,137 | 18,153,472 | 1,376,256 | 41,472 |
| encoded-retained-map | 10,000 | 218,048,126 | 18,153,472 | 1,376,256 | 748,544 |
| encoded-retained-map | 100,000 | 3,021,007,524 | 24,444,928 | 1,376,256 | 7,087,616 |
| heap-btree-map | 100 | 88,381 | 18,153,472 | 1,376,256 | 29,184 |
| heap-btree-map | 10,000 | 13,441,087 | 18,153,472 | 1,376,256 | 29,184 |
| heap-btree-map | 100,000 | 176,521,777 | 18,153,472 | 1,376,256 | 29,184 |
| heap-hash-map | 100 | 43,808 | 18,153,472 | 1,376,256 | 29,184 |
| heap-hash-map | 10,000 | 8,891,757 | 18,153,472 | 1,376,256 | 29,184 |
| heap-hash-map | 100,000 | 371,746,947 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-hash | 100 | 47,257 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-hash | 10,000 | 16,101,913 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-hash | 100,000 | 577,296,509 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-map | 100 | 131,732 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-map | 10,000 | 23,171,863 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-map | 100,000 | 591,170,170 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-vec | 100 | 12,715 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-vec | 10,000 | 4,044,252 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-vec | 100,000 | 44,970,878 | 18,153,472 | 1,376,256 | 29,184 |
| heap-vec | 100 | 10,592 | 18,153,472 | 1,376,256 | 29,184 |
| heap-vec | 10,000 | 2,218,437 | 18,153,472 | 1,376,256 | 29,184 |
| heap-vec | 100,000 | 24,079,120 | 18,153,472 | 1,376,256 | 29,184 |
| native-hash | 100 | 426,219 | 18,153,472 | 1,376,256 | 33,024 |
| native-hash | 10,000 | 19,101,775 | 18,153,472 | 1,376,256 | 553,216 |
| native-hash | 100,000 | 743,451,678 | 24,444,928 | 1,376,256 | 4,223,488 |
| native-map | 100 | 481,611 | 18,153,472 | 1,376,256 | 94,720 |
| native-map | 10,000 | 29,575,517 | 18,153,472 | 1,376,256 | 815,616 |
| native-map | 100,000 | 886,816,209 | 25,493,504 | 1,376,256 | 7,371,008 |
| native-vec | 100 | 218,462 | 18,153,472 | 1,376,256 | 30,208 |
| native-vec | 10,000 | 6,757,498 | 18,153,472 | 1,376,256 | 291,328 |
| native-vec | 100,000 | 50,515,887 | 20,250,624 | 1,376,256 | 2,126,592 |
| stable-deque | 100 | 715,002 | 18,153,472 | 1,376,256 | 33,536 |
| stable-deque | 10,000 | 40,960,307 | 18,153,472 | 1,376,256 | 127,744 |
| stable-deque | 100,000 | 432,400,709 | 18,153,472 | 1,376,256 | 975,616 |
| stable-hash | 100 | 1,252,129 | 18,153,472 | 1,376,256 | 46,848 |
| stable-hash | 10,000 | 153,559,655 | 18,153,472 | 3,473,408 | 2,909,952 |
| stable-hash | 100,000 | 1,970,617,378 | 18,153,472 | 7,667,712 | 6,346,496 |
| stable-map | 100 | 2,467,985 | 18,153,472 | 1,376,256 | 41,472 |
| stable-map | 10,000 | 281,898,970 | 18,153,472 | 1,376,256 | 748,544 |
| stable-map | 100,000 | 3,747,163,334 | 18,153,472 | 7,667,712 | 7,087,616 |

## Instruction samples

Hot averages divide total hot instructions by operations; cold point operations are one per independently restored execution. Each body column remains a complete scoped interval.

| Collection | Entries | Operation | Avg body instructions | Avg hot instructions/op | Trial body min–max |
|---|---:|---|---:|---:|---:|
| encoded-retained-deque | 100 | get-1024 | 2,447,742 | 2,303.26 | 2,447,742–2,447,742 |
| encoded-retained-deque | 100 | get-first | 93,856 | 4,646.00 | 93,856–93,856 |
| encoded-retained-deque | 100 | get-last | 93,873 | 4,663.00 | 93,873–93,873 |
| encoded-retained-deque | 100 | get-middle | 94,302 | 5,092.00 | 94,302–94,302 |
| encoded-retained-deque | 100 | get-miss | 92,594 | 3,384.00 | 92,594–92,594 |
| encoded-retained-deque | 100 | insert-128 | 660,528 | 4,460.27 | 660,528–660,528 |
| encoded-retained-deque | 100 | insert-one | 176,285 | 86,672.00 | 176,285–176,285 |
| encoded-retained-deque | 100 | scan | 115,326 | 263.15 | 115,326–115,326 |
| encoded-retained-deque | 100 | warm-get-16384 | 40,125,020 | 2,300.72 | 40,125,020–40,125,020 |
| encoded-retained-deque | 10,000 | get-1024 | 3,135,530 | 2,974.93 | 3,135,530–3,135,530 |
| encoded-retained-deque | 10,000 | get-first | 93,836 | 4,646.00 | 93,836–93,836 |
| encoded-retained-deque | 10,000 | get-last | 173,853 | 84,663.00 | 173,853–173,853 |
| encoded-retained-deque | 10,000 | get-middle | 174,644 | 85,454.00 | 174,644–174,644 |
| encoded-retained-deque | 10,000 | get-miss | 92,574 | 3,384.00 | 92,574–92,574 |
| encoded-retained-deque | 10,000 | insert-128 | 822,628 | 5,722.96 | 822,628–822,628 |
| encoded-retained-deque | 10,000 | insert-one | 346,700 | 256,600.00 | 346,700–346,700 |
| encoded-retained-deque | 10,000 | scan | 2,257,828 | 216.88 | 2,257,828–2,257,828 |
| encoded-retained-deque | 10,000 | warm-get-16384 | 49,257,416 | 2,816.14 | 49,257,416–49,257,416 |
| encoded-retained-deque | 100,000 | get-1024 | 4,549,037 | 4,355.30 | 4,549,037–4,549,037 |
| encoded-retained-deque | 100,000 | get-first | 93,836 | 4,646.00 | 93,836–93,836 |
| encoded-retained-deque | 100,000 | get-last | 173,853 | 84,663.00 | 173,853–173,853 |
| encoded-retained-deque | 100,000 | get-middle | 255,006 | 165,816.00 | 255,006–255,006 |
| encoded-retained-deque | 100,000 | get-miss | 92,574 | 3,384.00 | 92,574–92,574 |
| encoded-retained-deque | 100,000 | insert-128 | 984,405 | 6,986.84 | 984,405–984,405 |
| encoded-retained-deque | 100,000 | insert-one | 336,772 | 246,672.00 | 336,772–336,772 |
| encoded-retained-deque | 100,000 | scan | 21,323,492 | 212.35 | 21,323,492–21,323,492 |
| encoded-retained-deque | 100,000 | warm-get-16384 | 56,647,035 | 3,180.89 | 56,647,035–56,647,035 |
| encoded-retained-hash | 100 | get-1024 | 2,774,356 | 2,621.86 | 2,774,356–2,774,356 |
| encoded-retained-hash | 100 | get-first | 176,031 | 86,464.00 | 176,031–176,031 |
| encoded-retained-hash | 100 | get-last | 176,031 | 86,464.00 | 176,031–176,031 |
| encoded-retained-hash | 100 | get-middle | 96,077 | 6,510.00 | 96,077–96,077 |
| encoded-retained-hash | 100 | get-miss | 176,057 | 86,490.00 | 176,057–176,057 |
| encoded-retained-hash | 100 | insert-128 | 1,092,689 | 7,833.54 | 1,092,689–1,092,689 |
| encoded-retained-hash | 100 | insert-one | 339,754 | 249,758.00 | 339,754–339,754 |
| encoded-retained-hash | 100 | scan | 311,899 | 2,225.29 | 311,899–311,899 |
| encoded-retained-hash | 100 | warm-get-16384 | 44,370,498 | 2,539.91 | 44,370,498–44,370,498 |
| encoded-retained-hash | 10,000 | get-1024 | 7,247,632 | 6,990.30 | 7,247,632–7,247,632 |
| encoded-retained-hash | 10,000 | get-first | 336,940 | 247,376.00 | 336,940–336,940 |
| encoded-retained-hash | 10,000 | get-last | 337,032 | 247,468.00 | 337,032–337,032 |
| encoded-retained-hash | 10,000 | get-middle | 256,986 | 167,422.00 | 256,986–256,986 |
| encoded-retained-hash | 10,000 | get-miss | 256,966 | 167,402.00 | 256,966–256,966 |
| encoded-retained-hash | 10,000 | insert-128 | 7,885,400 | 60,898.11 | 7,885,400–7,885,400 |
| encoded-retained-hash | 10,000 | insert-one | 421,246 | 330,783.00 | 421,246–421,246 |
| encoded-retained-hash | 10,000 | scan | 21,056,115 | 2,096.67 | 21,056,115–21,056,115 |
| encoded-retained-hash | 10,000 | warm-get-16384 | 64,096,190 | 3,470.84 | 64,096,190–64,096,190 |
| encoded-retained-hash | 100,000 | get-1024 | 11,017,938 | 10,672.24 | 11,017,938–11,017,938 |
| encoded-retained-hash | 100,000 | get-first | 337,308 | 247,744.00 | 337,308–337,308 |
| encoded-retained-hash | 100,000 | get-last | 258,136 | 168,572.00 | 258,136–258,136 |
| encoded-retained-hash | 100,000 | get-middle | 257,630 | 168,066.00 | 257,630–257,630 |
| encoded-retained-hash | 100,000 | get-miss | 257,748 | 168,184.00 | 257,748–257,748 |
| encoded-retained-hash | 100,000 | insert-128 | 10,725,462 | 83,086.09 | 10,725,462–10,725,462 |
| encoded-retained-hash | 100,000 | insert-one | 422,062 | 331,599.00 | 422,062–422,062 |
| encoded-retained-hash | 100,000 | scan | 119,715,015 | 1,196.26 | 119,715,015–119,715,015 |
| encoded-retained-hash | 100,000 | warm-get-16384 | 75,711,392 | 3,949.65 | 75,711,392–75,711,392 |
| encoded-retained-map | 100 | get-1024 | 3,928,312 | 3,748.77 | 3,928,312–3,928,312 |
| encoded-retained-map | 100 | get-first | 97,241 | 7,674.00 | 97,241–97,241 |
| encoded-retained-map | 100 | get-last | 177,261 | 87,694.00 | 177,261–177,261 |
| encoded-retained-map | 100 | get-middle | 97,249 | 7,682.00 | 97,249–97,249 |
| encoded-retained-map | 100 | get-miss | 96,793 | 7,226.00 | 96,793–96,793 |
| encoded-retained-map | 100 | insert-128 | 2,801,313 | 21,181.23 | 2,801,313–2,801,313 |
| encoded-retained-map | 100 | insert-one | 188,173 | 98,177.00 | 188,173–188,173 |
| encoded-retained-map | 100 | scan | 268,906 | 1,795.38 | 268,906–268,906 |
| encoded-retained-map | 100 | warm-get-16384 | 63,987,318 | 3,666.79 | 63,987,318–63,987,318 |
| encoded-retained-map | 10,000 | get-1024 | 5,994,855 | 5,766.88 | 5,994,855–5,994,855 |
| encoded-retained-map | 10,000 | get-first | 178,308 | 88,744.00 | 178,308–178,308 |
| encoded-retained-map | 10,000 | get-last | 338,383 | 248,819.00 | 338,383–338,383 |
| encoded-retained-map | 10,000 | get-middle | 338,484 | 248,920.00 | 338,484–338,484 |
| encoded-retained-map | 10,000 | get-miss | 258,028 | 168,464.00 | 258,028–258,028 |
| encoded-retained-map | 10,000 | insert-128 | 3,672,604 | 27,985.64 | 3,672,604–3,672,604 |
| encoded-retained-map | 10,000 | insert-one | 590,645 | 500,182.00 | 590,645–590,645 |
| encoded-retained-map | 10,000 | scan | 9,881,711 | 979.23 | 9,881,711–9,881,711 |
| encoded-retained-map | 10,000 | warm-get-16384 | 85,038,549 | 4,825.52 | 85,038,549–85,038,549 |
| encoded-retained-map | 100,000 | get-1024 | 13,937,003 | 13,522.89 | 13,937,003–13,937,003 |
| encoded-retained-map | 100,000 | get-first | 178,452 | 88,888.00 | 178,452–178,452 |
| encoded-retained-map | 100,000 | get-last | 418,527 | 328,963.00 | 418,527–418,527 |
| encoded-retained-map | 100,000 | get-middle | 418,616 | 329,052.00 | 418,616–418,616 |
| encoded-retained-map | 100,000 | get-miss | 338,160 | 248,596.00 | 338,160–338,160 |
| encoded-retained-map | 100,000 | insert-128 | 4,181,824 | 31,963.92 | 4,181,824–4,181,824 |
| encoded-retained-map | 100,000 | insert-one | 671,396 | 580,933.00 | 671,396–671,396 |
| encoded-retained-map | 100,000 | scan | 96,992,725 | 969.03 | 96,992,725–96,992,725 |
| encoded-retained-map | 100,000 | warm-get-16384 | 95,895,065 | 5,003.40 | 95,895,065–95,895,065 |
| heap-btree-map | 100 | get-1024 | 425,771 | 415.05 | 425,771–425,771 |
| heap-btree-map | 100 | get-first | 1,265 | 507.00 | 1,265–1,265 |
| heap-btree-map | 100 | get-last | 1,645 | 887.00 | 1,645–1,645 |
| heap-btree-map | 100 | get-middle | 1,665 | 907.00 | 1,665–1,665 |
| heap-btree-map | 100 | get-miss | 1,696 | 938.00 | 1,696–1,696 |
| heap-btree-map | 100 | insert-128 | 127,087 | 988.52 | 127,087–127,087 |
| heap-btree-map | 100 | insert-one | 1,767 | 1,210.00 | 1,767–1,767 |
| heap-btree-map | 100 | scan | 8,146 | 75.81 | 8,146–8,146 |
| heap-btree-map | 100 | warm-get-16384 | 7,205,398 | 414.81 | 7,205,398–7,205,398 |
| heap-btree-map | 10,000 | get-1024 | 873,409 | 852.20 | 873,409–873,409 |
| heap-btree-map | 10,000 | get-first | 1,387 | 629.00 | 1,387–1,387 |
| heap-btree-map | 10,000 | get-last | 2,357 | 1,599.00 | 2,357–2,357 |
| heap-btree-map | 10,000 | get-middle | 1,437 | 679.00 | 1,437–1,437 |
| heap-btree-map | 10,000 | get-miss | 1,468 | 710.00 | 1,468–1,468 |
| heap-btree-map | 10,000 | insert-128 | 199,936 | 1,557.65 | 199,936–199,936 |
| heap-btree-map | 10,000 | insert-one | 1,591 | 1,034.00 | 1,591–1,591 |
| heap-btree-map | 10,000 | scan | 731,611 | 73.10 | 731,611–731,611 |
| heap-btree-map | 10,000 | warm-get-16384 | 14,815,244 | 851.96 | 14,815,244–14,815,244 |
| heap-btree-map | 100,000 | get-1024 | 1,346,136 | 1,313.85 | 1,346,136–1,346,136 |
| heap-btree-map | 100,000 | get-first | 1,448 | 690.00 | 1,448–1,448 |
| heap-btree-map | 100,000 | get-last | 2,818 | 2,060.00 | 2,818–2,818 |
| heap-btree-map | 100,000 | get-middle | 81,988 | 81,230.00 | 81,988–81,988 |
| heap-btree-map | 100,000 | get-miss | 82,019 | 81,261.00 | 82,019–82,019 |
| heap-btree-map | 100,000 | insert-128 | 258,315 | 2,013.73 | 258,315–258,315 |
| heap-btree-map | 100,000 | insert-one | 162,117 | 161,560.00 | 162,117–162,117 |
| heap-btree-map | 100,000 | scan | 7,551,305 | 75.51 | 7,551,305–7,551,305 |
| heap-btree-map | 100,000 | warm-get-16384 | 19,011,603 | 1,079.23 | 19,011,603–19,011,603 |
| heap-hash-map | 100 | get-1024 | 154,784 | 150.41 | 154,784–154,784 |
| heap-hash-map | 100 | get-first | 1,195 | 426.00 | 1,195–1,195 |
| heap-hash-map | 100 | get-last | 1,195 | 426.00 | 1,195–1,195 |
| heap-hash-map | 100 | get-middle | 1,242 | 473.00 | 1,242–1,242 |
| heap-hash-map | 100 | get-miss | 1,169 | 400.00 | 1,169–1,169 |
| heap-hash-map | 100 | insert-128 | 75,718 | 587.11 | 75,718–75,718 |
| heap-hash-map | 100 | insert-one | 1,018 | 450.00 | 1,018–1,018 |
| heap-hash-map | 100 | scan | 5,537 | 49.75 | 5,537–5,537 |
| heap-hash-map | 100 | warm-get-16384 | 2,598,399 | 150.16 | 2,598,399–2,598,399 |
| heap-hash-map | 10,000 | get-1024 | 551,489 | 537.81 | 551,489–551,489 |
| heap-hash-map | 10,000 | get-first | 161,195 | 160,426.00 | 161,195–161,195 |
| heap-hash-map | 10,000 | get-last | 161,195 | 160,426.00 | 161,195–161,195 |
| heap-hash-map | 10,000 | get-middle | 161,195 | 160,426.00 | 161,195–161,195 |
| heap-hash-map | 10,000 | get-miss | 81,169 | 80,400.00 | 81,169–81,169 |
| heap-hash-map | 10,000 | insert-128 | 829,608 | 6,476.88 | 829,608–829,608 |
| heap-hash-map | 10,000 | insert-one | 321,018 | 320,450.00 | 321,018–321,018 |
| heap-hash-map | 10,000 | scan | 967,821 | 96.73 | 967,821–967,821 |
| heap-hash-map | 10,000 | warm-get-16384 | 2,942,384 | 146.94 | 2,942,384–2,942,384 |
| heap-hash-map | 100,000 | get-1024 | 2,874,638 | 2,806.51 | 2,874,638–2,874,638 |
| heap-hash-map | 100,000 | get-first | 161,195 | 160,426.00 | 161,195–161,195 |
| heap-hash-map | 100,000 | get-last | 161,195 | 160,426.00 | 161,195–161,195 |
| heap-hash-map | 100,000 | get-middle | 161,195 | 160,426.00 | 161,195–161,195 |
| heap-hash-map | 100,000 | get-miss | 81,169 | 80,400.00 | 81,169–81,169 |
| heap-hash-map | 100,000 | insert-128 | 5,472,304 | 42,747.94 | 5,472,304–5,472,304 |
| heap-hash-map | 100,000 | insert-one | 321,018 | 320,450.00 | 321,018–321,018 |
| heap-hash-map | 100,000 | scan | 7,577,553 | 75.77 | 7,577,553–7,577,553 |
| heap-hash-map | 100,000 | warm-get-16384 | 5,315,917 | 150.02 | 5,315,917–5,315,917 |
| heap-native-hash | 100 | get-1024 | 383,949 | 373.73 | 383,949–383,949 |
| heap-native-hash | 100 | get-first | 1,821 | 569.00 | 1,821–1,821 |
| heap-native-hash | 100 | get-last | 1,821 | 569.00 | 1,821–1,821 |
| heap-native-hash | 100 | get-middle | 1,821 | 569.00 | 1,821–1,821 |
| heap-native-hash | 100 | get-miss | 1,823 | 571.00 | 1,823–1,823 |
| heap-native-hash | 100 | insert-128 | 99,506 | 327.64 | 99,506–99,506 |
| heap-native-hash | 100 | insert-one | 2,061 | 573.00 | 2,061–2,061 |
| heap-native-hash | 100 | scan | 11,725 | 106.89 | 11,725–11,725 |
| heap-native-hash | 100 | warm-get-16384 | 6,486,695 | 373.50 | 6,486,695–6,486,695 |
| heap-native-hash | 10,000 | get-1024 | 832,278 | 811.55 | 832,278–832,278 |
| heap-native-hash | 10,000 | get-first | 321,821 | 240,569.00 | 321,821–321,821 |
| heap-native-hash | 10,000 | get-last | 321,872 | 240,620.00 | 321,872–321,872 |
| heap-native-hash | 10,000 | get-middle | 241,821 | 160,569.00 | 241,821–241,821 |
| heap-native-hash | 10,000 | get-miss | 162,588 | 81,336.00 | 162,588–162,588 |
| heap-native-hash | 10,000 | insert-128 | 1,021,470 | 7,968.61 | 1,021,470–1,021,470 |
| heap-native-hash | 10,000 | insert-one | 642,841 | 561,353.00 | 642,841–642,841 |
| heap-native-hash | 10,000 | scan | 1,793,237 | 171.22 | 1,793,237–1,793,237 |
| heap-native-hash | 10,000 | warm-get-16384 | 6,428,288 | 342.57 | 6,428,288–6,428,288 |
| heap-native-hash | 100,000 | get-1024 | 4,235,883 | 4,135.38 | 4,235,883–4,235,883 |
| heap-native-hash | 100,000 | get-first | 321,821 | 240,569.00 | 321,821–321,821 |
| heap-native-hash | 100,000 | get-last | 322,025 | 240,773.00 | 322,025–322,025 |
| heap-native-hash | 100,000 | get-middle | 321,872 | 240,620.00 | 321,872–321,872 |
| heap-native-hash | 100,000 | get-miss | 161,772 | 80,520.00 | 161,772–161,772 |
| heap-native-hash | 100,000 | insert-128 | 7,759,462 | 60,609.17 | 7,759,462–7,759,462 |
| heap-native-hash | 100,000 | insert-one | 642,009 | 560,521.00 | 642,009–642,009 |
| heap-native-hash | 100,000 | scan | 14,537,013 | 144.56 | 14,537,013–14,537,013 |
| heap-native-hash | 100,000 | warm-get-16384 | 10,529,573 | 385.15 | 10,529,573–10,529,573 |
| heap-native-map | 100 | get-1024 | 513,015 | 499.96 | 513,015–513,015 |
| heap-native-map | 100 | get-first | 1,647 | 590.00 | 1,647–1,647 |
| heap-native-map | 100 | get-last | 2,024 | 967.00 | 2,024–2,024 |
| heap-native-map | 100 | get-middle | 1,877 | 820.00 | 1,877–1,877 |
| heap-native-map | 100 | get-miss | 1,892 | 835.00 | 1,892–1,892 |
| heap-native-map | 100 | insert-128 | 149,755 | 1,161.17 | 149,755–149,755 |
| heap-native-map | 100 | insert-one | 2,236 | 1,111.00 | 2,236–2,236 |
| heap-native-map | 100 | scan | 7,658 | 68.05 | 7,658–7,658 |
| heap-native-map | 100 | warm-get-16384 | 8,732,140 | 499.71 | 8,732,140–8,732,140 |
| heap-native-map | 10,000 | get-1024 | 1,390,037 | 1,356.43 | 1,390,037–1,390,037 |
| heap-native-map | 10,000 | get-first | 161,909 | 160,852.00 | 161,909–161,909 |
| heap-native-map | 10,000 | get-last | 242,695 | 241,638.00 | 242,695–242,695 |
| heap-native-map | 10,000 | get-middle | 242,208 | 241,151.00 | 242,208–242,208 |
| heap-native-map | 10,000 | get-miss | 242,223 | 241,166.00 | 242,223–242,223 |
| heap-native-map | 10,000 | insert-128 | 796,043 | 6,210.30 | 796,043–796,043 |
| heap-native-map | 10,000 | insert-one | 323,044 | 321,919.00 | 323,044–323,044 |
| heap-native-map | 10,000 | scan | 1,135,525 | 113.47 | 1,135,525–1,135,525 |
| heap-native-map | 10,000 | warm-get-16384 | 17,233,402 | 965.56 | 17,233,402–17,233,402 |
| heap-native-map | 100,000 | get-1024 | 5,005,754 | 4,887.40 | 5,005,754–5,005,754 |
| heap-native-map | 100,000 | get-first | 242,040 | 240,983.00 | 242,040–242,040 |
| heap-native-map | 100,000 | get-last | 323,111 | 322,054.00 | 323,111–323,111 |
| heap-native-map | 100,000 | get-middle | 162,254 | 161,197.00 | 162,254–162,254 |
| heap-native-map | 100,000 | get-miss | 242,400 | 241,343.00 | 242,400–242,400 |
| heap-native-map | 100,000 | insert-128 | 1,005,119 | 7,843.70 | 1,005,119–1,005,119 |
| heap-native-map | 100,000 | insert-one | 323,245 | 322,120.00 | 323,245–323,245 |
| heap-native-map | 100,000 | scan | 10,390,654 | 103.90 | 10,390,654–10,390,654 |
| heap-native-map | 100,000 | warm-get-16384 | 24,936,471 | 1,215.28 | 24,936,471–24,936,471 |
| heap-native-vec | 100 | get-1024 | 102,860 | 99.28 | 102,860–102,860 |
| heap-native-vec | 100 | get-first | 1,583 | 382.00 | 1,583–1,583 |
| heap-native-vec | 100 | get-last | 1,583 | 382.00 | 1,583–1,583 |
| heap-native-vec | 100 | get-middle | 1,583 | 382.00 | 1,583–1,583 |
| heap-native-vec | 100 | get-miss | 1,546 | 345.00 | 1,546–1,546 |
| heap-native-vec | 100 | insert-128 | 23,938 | 74.07 | 23,938–23,938 |
| heap-native-vec | 100 | insert-one | 14,538 | 337.00 | 14,538–14,538 |
| heap-native-vec | 100 | scan | 6,922 | 59.42 | 6,922–6,922 |
| heap-native-vec | 100 | warm-get-16384 | 1,707,713 | 99.03 | 1,707,713–1,707,713 |
| heap-native-vec | 10,000 | get-1024 | 182,860 | 177.40 | 182,860–182,860 |
| heap-native-vec | 10,000 | get-first | 81,583 | 382.00 | 81,583–81,583 |
| heap-native-vec | 10,000 | get-last | 161,583 | 80,382.00 | 161,583–161,583 |
| heap-native-vec | 10,000 | get-middle | 161,583 | 80,382.00 | 161,583–161,583 |
| heap-native-vec | 10,000 | get-miss | 81,546 | 345.00 | 81,546–81,546 |
| heap-native-vec | 10,000 | insert-128 | 170,863 | 1,324.07 | 170,863–170,863 |
| heap-native-vec | 10,000 | insert-one | 321,719 | 240,337.00 | 321,719–321,719 |
| heap-native-vec | 10,000 | scan | 731,222 | 65.02 | 731,222–731,222 |
| heap-native-vec | 10,000 | warm-get-16384 | 1,787,713 | 99.03 | 1,787,713–1,787,713 |
| heap-native-vec | 100,000 | get-1024 | 1,062,860 | 1,036.78 | 1,062,860–1,062,860 |
| heap-native-vec | 100,000 | get-first | 81,583 | 382.00 | 81,583–81,583 |
| heap-native-vec | 100,000 | get-last | 161,583 | 80,382.00 | 161,583–161,583 |
| heap-native-vec | 100,000 | get-middle | 161,583 | 80,382.00 | 161,583–161,583 |
| heap-native-vec | 100,000 | get-miss | 81,546 | 345.00 | 81,546–81,546 |
| heap-native-vec | 100,000 | insert-128 | 170,863 | 1,324.07 | 170,863–170,863 |
| heap-native-vec | 100,000 | insert-one | 321,719 | 240,337.00 | 321,719–321,719 |
| heap-native-vec | 100,000 | scan | 6,741,222 | 66.60 | 6,741,222–6,741,222 |
| heap-native-vec | 100,000 | warm-get-16384 | 2,667,713 | 99.03 | 2,667,713–2,667,713 |
| heap-vec | 100 | get-1024 | 73,734 | 71.26 | 73,734–73,734 |
| heap-vec | 100 | get-first | 1,101 | 341.00 | 1,101–1,101 |
| heap-vec | 100 | get-last | 1,101 | 341.00 | 1,101–1,101 |
| heap-vec | 100 | get-middle | 1,101 | 341.00 | 1,101–1,101 |
| heap-vec | 100 | get-miss | 1,091 | 331.00 | 1,091–1,091 |
| heap-vec | 100 | insert-128 | 10,526 | 77.87 | 10,526–10,526 |
| heap-vec | 100 | insert-one | 848 | 289.00 | 848–848 |
| heap-vec | 100 | scan | 2,560 | 20.01 | 2,560–2,560 |
| heap-vec | 100 | warm-get-16384 | 1,209,631 | 71.03 | 1,209,631–1,209,631 |
| heap-vec | 10,000 | get-1024 | 153,734 | 149.39 | 153,734–153,734 |
| heap-vec | 10,000 | get-first | 1,101 | 341.00 | 1,101–1,101 |
| heap-vec | 10,000 | get-last | 81,101 | 80,341.00 | 81,101–81,101 |
| heap-vec | 10,000 | get-middle | 81,101 | 80,341.00 | 81,101–81,101 |
| heap-vec | 10,000 | get-miss | 1,091 | 331.00 | 1,091–1,091 |
| heap-vec | 10,000 | insert-128 | 168,341 | 1,310.80 | 168,341–168,341 |
| heap-vec | 10,000 | insert-one | 160,848 | 160,289.00 | 160,848–160,848 |
| heap-vec | 10,000 | scan | 255,810 | 25.53 | 255,810–255,810 |
| heap-vec | 10,000 | warm-get-16384 | 1,289,631 | 71.03 | 1,289,631–1,289,631 |
| heap-vec | 100,000 | get-1024 | 1,033,734 | 1,008.76 | 1,033,734–1,033,734 |
| heap-vec | 100,000 | get-first | 1,101 | 341.00 | 1,101–1,101 |
| heap-vec | 100,000 | get-last | 81,101 | 80,341.00 | 81,101–81,101 |
| heap-vec | 100,000 | get-middle | 81,101 | 80,341.00 | 81,101–81,101 |
| heap-vec | 100,000 | get-miss | 1,091 | 331.00 | 1,091–1,091 |
| heap-vec | 100,000 | insert-128 | 168,341 | 1,310.80 | 168,341–168,341 |
| heap-vec | 100,000 | insert-one | 160,848 | 160,289.00 | 160,848–160,848 |
| heap-vec | 100,000 | scan | 2,710,810 | 27.10 | 2,710,810–2,710,810 |
| heap-vec | 100,000 | warm-get-16384 | 2,169,631 | 71.03 | 2,169,631–2,169,631 |
| native-hash | 100 | get-1024 | 475,968 | 371.72 | 475,968–475,968 |
| native-hash | 100 | get-first | 95,937 | 6,380.00 | 95,937–95,937 |
| native-hash | 100 | get-last | 95,937 | 6,380.00 | 95,937–95,937 |
| native-hash | 100 | get-middle | 95,937 | 6,380.00 | 95,937–95,937 |
| native-hash | 100 | get-miss | 95,939 | 6,382.00 | 95,939–95,939 |
| native-hash | 100 | insert-128 | 468,729 | 327.95 | 468,729–468,729 |
| native-hash | 100 | insert-one | 177,680 | 92,370.00 | 177,680–177,680 |
| native-hash | 100 | scan | 105,815 | 106.91 | 105,815–105,815 |
| native-hash | 100 | warm-get-16384 | 6,545,948 | 371.50 | 6,545,948–6,545,948 |
| native-hash | 10,000 | get-1024 | 1,084,297 | 965.79 | 1,084,297–1,084,297 |
| native-hash | 10,000 | get-first | 335,934 | 246,380.00 | 335,934–335,934 |
| native-hash | 10,000 | get-last | 335,985 | 246,431.00 | 335,985–335,985 |
| native-hash | 10,000 | get-middle | 335,934 | 246,380.00 | 335,934–335,934 |
| native-hash | 10,000 | get-miss | 176,701 | 87,147.00 | 176,701–176,701 |
| native-hash | 10,000 | insert-128 | 1,517,552 | 11,093.92 | 1,517,552–1,517,552 |
| native-hash | 10,000 | insert-one | 658,940 | 573,395.00 | 658,940–658,940 |
| native-hash | 10,000 | scan | 1,967,324 | 187.22 | 1,967,324–1,967,324 |
| native-hash | 10,000 | warm-get-16384 | 6,647,541 | 340.57 | 6,647,541–6,647,541 |
| native-hash | 100,000 | get-1024 | 5,607,902 | 5,383.38 | 5,607,902–5,607,902 |
| native-hash | 100,000 | get-first | 335,934 | 246,380.00 | 335,934–335,934 |
| native-hash | 100,000 | get-last | 336,138 | 246,584.00 | 336,138–336,138 |
| native-hash | 100,000 | get-middle | 335,985 | 246,431.00 | 335,985–335,985 |
| native-hash | 100,000 | get-miss | 175,885 | 86,331.00 | 175,885–175,885 |
| native-hash | 100,000 | insert-128 | 10,175,544 | 78,734.48 | 10,175,544–10,175,544 |
| native-hash | 100,000 | insert-one | 658,108 | 572,563.00 | 658,108–658,108 |
| native-hash | 100,000 | scan | 15,831,100 | 157.36 | 15,831,100–15,831,100 |
| native-hash | 100,000 | warm-get-16384 | 11,868,826 | 383.15 | 11,868,826–11,868,826 |
| native-map | 100 | get-1024 | 683,148 | 574.25 | 683,148–683,148 |
| native-map | 100 | get-first | 175,792 | 86,235.00 | 175,792–175,792 |
| native-map | 100 | get-last | 176,169 | 86,612.00 | 176,169–176,169 |
| native-map | 100 | get-middle | 176,022 | 86,465.00 | 176,022–176,022 |
| native-map | 100 | get-miss | 176,035 | 86,478.00 | 176,035–176,035 |
| native-map | 100 | insert-128 | 485,219 | 2,411.42 | 485,219–485,219 |
| native-map | 100 | insert-one | 337,648 | 252,338.00 | 337,648–337,648 |
| native-map | 100 | scan | 181,737 | 868.01 | 181,737–181,737 |
| native-map | 100 | warm-get-16384 | 8,843,233 | 495.87 | 8,843,233–8,843,233 |
| native-map | 10,000 | get-1024 | 1,716,124 | 1,583.00 | 1,716,124–1,716,124 |
| native-map | 10,000 | get-first | 256,053 | 166,499.00 | 256,053–256,053 |
| native-map | 10,000 | get-last | 256,839 | 167,285.00 | 256,839–256,839 |
| native-map | 10,000 | get-middle | 256,352 | 166,798.00 | 256,352–256,352 |
| native-map | 10,000 | get-miss | 256,365 | 166,811.00 | 256,365–256,365 |
| native-map | 10,000 | insert-128 | 811,938 | 4,960.55 | 811,938–811,938 |
| native-map | 10,000 | insert-one | 418,946 | 333,401.00 | 418,946–418,946 |
| native-map | 10,000 | scan | 1,389,611 | 129.47 | 1,389,611–1,389,611 |
| native-map | 10,000 | warm-get-16384 | 17,439,609 | 957.75 | 17,439,609–17,439,609 |
| native-map | 100,000 | get-1024 | 7,489,781 | 7,221.34 | 7,489,781–7,489,781 |
| native-map | 100,000 | get-first | 336,180 | 246,626.00 | 336,180–336,180 |
| native-map | 100,000 | get-last | 417,251 | 327,697.00 | 417,251–417,251 |
| native-map | 100,000 | get-middle | 256,398 | 166,844.00 | 256,398–256,398 |
| native-map | 100,000 | get-miss | 336,538 | 246,984.00 | 336,538–336,538 |
| native-map | 100,000 | insert-128 | 1,181,014 | 7,843.95 | 1,181,014–1,181,014 |
| native-map | 100,000 | insert-one | 499,147 | 413,602.00 | 499,147–499,147 |
| native-map | 100,000 | scan | 12,804,740 | 127.10 | 12,804,740–12,804,740 |
| native-map | 100,000 | warm-get-16384 | 27,269,718 | 1,205.46 | 27,269,718–27,269,718 |
| native-vec | 100 | get-1024 | 194,846 | 97.27 | 194,846–194,846 |
| native-vec | 100 | get-first | 95,667 | 6,110.00 | 95,667–95,667 |
| native-vec | 100 | get-last | 95,667 | 6,110.00 | 95,667–95,667 |
| native-vec | 100 | get-middle | 95,667 | 6,110.00 | 95,667–95,667 |
| native-vec | 100 | get-miss | 95,621 | 6,064.00 | 95,621–95,621 |
| native-vec | 100 | insert-128 | 234,826 | 74.32 | 234,826–234,826 |
| native-vec | 100 | insert-one | 225,266 | 139,956.00 | 225,266–225,266 |
| native-vec | 100 | scan | 100,776 | 57.34 | 100,776–100,776 |
| native-vec | 100 | warm-get-16384 | 1,766,937 | 97.03 | 1,766,937–1,766,937 |
| native-vec | 10,000 | get-1024 | 354,846 | 253.52 | 354,846–354,846 |
| native-vec | 10,000 | get-first | 175,664 | 86,110.00 | 175,664–175,664 |
| native-vec | 10,000 | get-last | 175,664 | 86,110.00 | 175,664–175,664 |
| native-vec | 10,000 | get-middle | 175,664 | 86,110.00 | 175,664–175,664 |
| native-vec | 10,000 | get-miss | 95,618 | 6,064.00 | 95,618–95,618 |
| native-vec | 10,000 | insert-128 | 346,874 | 1,949.32 | 346,874–346,874 |
| native-vec | 10,000 | insert-one | 337,701 | 252,156.00 | 337,701–337,701 |
| native-vec | 10,000 | scan | 805,273 | 71.02 | 805,273–805,273 |
| native-vec | 10,000 | warm-get-16384 | 1,926,937 | 97.03 | 1,926,937–1,926,937 |
| native-vec | 100,000 | get-1024 | 1,714,846 | 1,581.64 | 1,714,846–1,714,846 |
| native-vec | 100,000 | get-first | 175,664 | 86,110.00 | 175,664–175,664 |
| native-vec | 100,000 | get-last | 175,664 | 86,110.00 | 175,664–175,664 |
| native-vec | 100,000 | get-middle | 175,664 | 86,110.00 | 175,664–175,664 |
| native-vec | 100,000 | get-miss | 95,618 | 6,064.00 | 95,618–95,618 |
| native-vec | 100,000 | insert-128 | 346,874 | 1,949.32 | 346,874–346,874 |
| native-vec | 100,000 | insert-one | 337,701 | 252,156.00 | 337,701–337,701 |
| native-vec | 100,000 | scan | 7,115,273 | 70.20 | 7,115,273–7,115,273 |
| native-vec | 100,000 | warm-get-16384 | 3,286,937 | 97.03 | 3,286,937–3,286,937 |
| stable-deque | 100 | get-1024 | 2,486,648 | 2,340.91 | 2,486,648–2,486,648 |
| stable-deque | 100 | get-first | 95,057 | 5,499.00 | 95,057–95,057 |
| stable-deque | 100 | get-last | 95,074 | 5,516.00 | 95,074–95,074 |
| stable-deque | 100 | get-middle | 175,415 | 85,857.00 | 175,415–175,415 |
| stable-deque | 100 | get-miss | 92,606 | 3,384.00 | 92,606–92,606 |
| stable-deque | 100 | insert-128 | 793,667 | 5,500.33 | 793,667–793,667 |
| stable-deque | 100 | insert-one | 336,116 | 246,491.00 | 336,116–336,116 |
| stable-deque | 100 | scan | 194,634 | 1,056.11 | 194,634–194,634 |
| stable-deque | 100 | warm-get-16384 | 39,487,446 | 2,259.43 | 39,487,446–39,487,446 |
| stable-deque | 10,000 | get-1024 | 2,972,754 | 2,815.62 | 2,972,754–2,972,754 |
| stable-deque | 10,000 | get-first | 94,826 | 5,388.00 | 94,826–94,826 |
| stable-deque | 10,000 | get-last | 94,843 | 5,405.00 | 94,843–94,843 |
| stable-deque | 10,000 | get-middle | 95,458 | 6,020.00 | 95,458–95,458 |
| stable-deque | 10,000 | get-miss | 92,586 | 3,384.00 | 92,586–92,586 |
| stable-deque | 10,000 | insert-128 | 955,415 | 6,760.27 | 955,415–955,415 |
| stable-deque | 10,000 | insert-one | 505,333 | 415,221.00 | 505,333–505,333 |
| stable-deque | 10,000 | scan | 2,202,752 | 211.37 | 2,202,752–2,202,752 |
| stable-deque | 10,000 | warm-get-16384 | 46,470,896 | 2,656.00 | 46,470,896–46,470,896 |
| stable-deque | 100,000 | get-1024 | 4,295,533 | 4,107.39 | 4,295,533–4,295,533 |
| stable-deque | 100,000 | get-first | 94,826 | 5,388.00 | 94,826–94,826 |
| stable-deque | 100,000 | get-last | 94,843 | 5,405.00 | 94,843–94,843 |
| stable-deque | 100,000 | get-middle | 175,732 | 86,294.00 | 175,732–175,732 |
| stable-deque | 100,000 | get-miss | 92,586 | 3,384.00 | 92,586–92,586 |
| stable-deque | 100,000 | insert-128 | 1,116,757 | 8,020.75 | 1,116,757–1,116,757 |
| stable-deque | 100,000 | insert-one | 336,603 | 246,491.00 | 336,603–336,603 |
| stable-deque | 100,000 | scan | 20,773,328 | 206.84 | 20,773,328–20,773,328 |
| stable-deque | 100,000 | warm-get-16384 | 52,318,139 | 2,932.15 | 52,318,139–52,318,139 |
| stable-hash | 100 | get-1024 | 4,521,279 | 4,327.49 | 4,521,279–4,521,279 |
| stable-hash | 100 | get-first | 99,764 | 9,819.00 | 99,764–99,764 |
| stable-hash | 100 | get-last | 99,764 | 9,819.00 | 99,764–99,764 |
| stable-hash | 100 | get-middle | 99,810 | 9,865.00 | 99,810–99,810 |
| stable-hash | 100 | get-miss | 99,790 | 9,845.00 | 99,790–99,790 |
| stable-hash | 100 | insert-128 | 1,285,535 | 9,337.34 | 1,285,535–1,285,535 |
| stable-hash | 100 | insert-one | 343,269 | 252,915.00 | 343,269–343,269 |
| stable-hash | 100 | scan | 327,730 | 2,379.82 | 327,730–327,730 |
| stable-hash | 100 | warm-get-16384 | 74,035,757 | 4,243.91 | 74,035,757–74,035,757 |
| stable-hash | 10,000 | get-1024 | 10,763,424 | 10,423.33 | 10,763,424–10,763,424 |
| stable-hash | 10,000 | get-first | 102,439 | 12,507.00 | 102,439–102,439 |
| stable-hash | 10,000 | get-last | 102,531 | 12,599.00 | 102,531–102,531 |
| stable-hash | 10,000 | get-middle | 102,485 | 12,553.00 | 102,485–102,485 |
| stable-hash | 10,000 | get-miss | 102,465 | 12,533.00 | 102,465–102,465 |
| stable-hash | 10,000 | insert-128 | 9,184,704 | 71,046.98 | 9,184,704–9,184,704 |
| stable-hash | 10,000 | insert-one | 346,495 | 255,702.00 | 346,495–346,495 |
| stable-hash | 10,000 | scan | 24,202,015 | 2,411.23 | 24,202,015–24,202,015 |
| stable-hash | 10,000 | warm-get-16384 | 122,552,222 | 6,824.13 | 122,552,222–122,552,222 |
| stable-hash | 100,000 | get-1024 | 12,535,736 | 12,154.11 | 12,535,736–12,535,736 |
| stable-hash | 100,000 | get-first | 102,807 | 12,875.00 | 102,807–102,807 |
| stable-hash | 100,000 | get-last | 103,635 | 13,703.00 | 103,635–103,635 |
| stable-hash | 100,000 | get-middle | 103,129 | 13,197.00 | 103,129–103,129 |
| stable-hash | 100,000 | get-miss | 103,247 | 13,315.00 | 103,247–103,247 |
| stable-hash | 100,000 | insert-128 | 11,437,623 | 88,647.91 | 11,437,623–11,437,623 |
| stable-hash | 100,000 | insert-one | 347,311 | 256,518.00 | 347,311–347,311 |
| stable-hash | 100,000 | scan | 126,025,643 | 1,259.36 | 126,025,643–126,025,643 |
| stable-hash | 100,000 | warm-get-16384 | 137,241,526 | 7,612.52 | 137,241,526–137,241,526 |
| stable-map | 100 | get-1024 | 8,372,000 | 8,087.95 | 8,372,000–8,372,000 |
| stable-map | 100 | get-first | 185,728 | 96,047.00 | 185,728–185,728 |
| stable-map | 100 | get-last | 105,748 | 16,067.00 | 105,748–105,748 |
| stable-map | 100 | get-middle | 185,736 | 96,055.00 | 185,736–185,736 |
| stable-map | 100 | get-miss | 105,177 | 15,496.00 | 105,177–105,177 |
| stable-map | 100 | insert-128 | 3,308,758 | 25,142.33 | 3,308,758–3,308,758 |
| stable-map | 100 | insert-one | 356,657 | 266,236.00 | 356,657–356,657 |
| stable-map | 100 | scan | 279,982 | 1,905.00 | 279,982–279,982 |
| stable-map | 100 | warm-get-16384 | 139,455,646 | 8,001.79 | 139,455,646–139,455,646 |
| stable-map | 10,000 | get-1024 | 14,089,231 | 13,671.19 | 14,089,231–14,089,231 |
| stable-map | 10,000 | get-first | 190,769 | 100,847.00 | 190,769–190,769 |
| stable-map | 10,000 | get-last | 110,844 | 20,922.00 | 110,844–110,844 |
| stable-map | 10,000 | get-middle | 110,945 | 21,023.00 | 110,945–110,945 |
| stable-map | 10,000 | get-miss | 110,386 | 20,464.00 | 110,386–110,386 |
| stable-map | 10,000 | insert-128 | 4,784,173 | 36,668.39 | 4,784,173–4,784,173 |
| stable-map | 10,000 | insert-one | 522,368 | 431,728.00 | 522,368–522,368 |
| stable-map | 10,000 | scan | 10,286,880 | 1,019.72 | 10,286,880–10,286,880 |
| stable-map | 10,000 | warm-get-16384 | 221,288,573 | 12,647.52 | 221,288,573–221,288,573 |
| stable-map | 100,000 | get-1024 | 22,031,379 | 21,427.19 | 22,031,379–22,031,379 |
| stable-map | 100,000 | get-first | 190,913 | 100,991.00 | 190,913–190,913 |
| stable-map | 100,000 | get-last | 110,988 | 21,066.00 | 110,988–110,988 |
| stable-map | 100,000 | get-middle | 111,077 | 21,155.00 | 111,077–111,077 |
| stable-map | 100,000 | get-miss | 110,518 | 20,596.00 | 110,518–110,518 |
| stable-map | 100,000 | insert-128 | 5,292,007 | 40,635.84 | 5,292,007–5,292,007 |
| stable-map | 100,000 | insert-one | 523,119 | 432,479.00 | 523,119–523,119 |
| stable-map | 100,000 | scan | 100,172,045 | 1,000.82 | 100,172,045–100,172,045 |
| stable-map | 100,000 | warm-get-16384 | 232,145,089 | 12,825.40 | 232,145,089–232,145,089 |

## Consecutive actor calls

Each sequence restores once, then performs 32 separate update calls. No canister query, status, snapshot, start or stop occurs between these calls. The repeated-key request is encoded once on the client; every reply is decoded and verified. Calls 2–32 averages exclude call 1. Instruction columns are endpoint body/hot intervals, not whole-call instructions. Cycle columns are observed canister cycle-balance debits via non-executing PocketIC host inspection, covering full update charging and any other charged debits. No cycle-to-instruction conversion is applied.

| Collection | Entries | Sequence | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 hot | Calls 2–32 avg hot | Call 1 cycles | Calls 2–32 avg cycles |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| encoded-retained-deque | 100 | same-key-32 | 94,302 | 94,282 | 94,282–94,282 | 5,092 | 5,092 | 8,745,266 | 8,755,120 |
| encoded-retained-deque | 100 | spread-keys-32 | 94,302 | 94,127 | 93,836–94,282 | 5,092 | 4,937 | 8,745,266 | 8,754,810 |
| encoded-retained-deque | 10,000 | same-key-32 | 174,644 | 174,644 | 174,644–174,644 | 85,454 | 85,454 | 8,974,972 | 8,974,972 |
| encoded-retained-deque | 10,000 | spread-keys-32 | 174,644 | 169,483 | 94,644–254,644 | 85,454 | 80,293 | 8,974,972 | 8,964,649 |
| encoded-retained-deque | 100,000 | same-key-32 | 255,006 | 255,006 | 255,006–255,006 | 165,816 | 165,816 | 9,135,696 | 9,135,696 |
| encoded-retained-deque | 100,000 | spread-keys-32 | 255,006 | 291,135 | 175,006–415,006 | 165,816 | 201,945 | 9,135,696 | 9,207,954 |
| encoded-retained-hash | 100 | same-key-32 | 96,077 | 96,074 | 96,074–96,074 | 6,510 | 6,510 | 8,750,560 | 8,760,448 |
| encoded-retained-hash | 100 | spread-keys-32 | 96,077 | 116,707 | 95,936–176,166 | 6,510 | 27,143 | 8,750,560 | 8,801,715 |
| encoded-retained-hash | 10,000 | same-key-32 | 256,986 | 256,986 | 256,986–256,986 | 167,422 | 167,422 | 9,141,400 | 9,141,400 |
| encoded-retained-hash | 10,000 | spread-keys-32 | 256,986 | 272,524 | 176,714–337,124 | 167,422 | 182,960 | 9,141,400 | 9,172,476 |
| encoded-retained-hash | 100,000 | same-key-32 | 257,630 | 257,630 | 257,630–257,630 | 168,066 | 168,066 | 9,142,688 | 9,142,688 |
| encoded-retained-hash | 100,000 | spread-keys-32 | 257,630 | 290,966 | 257,032–417,534 | 168,066 | 201,402 | 9,142,688 | 9,209,360 |
| encoded-retained-map | 100 | same-key-32 | 97,249 | 97,246 | 97,246–97,246 | 7,682 | 7,682 | 8,752,256 | 8,762,144 |
| encoded-retained-map | 100 | spread-keys-32 | 97,249 | 143,675 | 97,132–177,306 | 7,682 | 54,111 | 8,752,256 | 8,855,002 |
| encoded-retained-map | 10,000 | same-key-32 | 338,484 | 338,484 | 338,484–338,484 | 248,920 | 248,920 | 9,303,748 | 9,303,748 |
| encoded-retained-map | 10,000 | spread-keys-32 | 338,484 | 315,175 | 178,326–418,436 | 248,920 | 225,611 | 9,303,748 | 9,257,131 |
| encoded-retained-map | 100,000 | same-key-32 | 418,616 | 418,616 | 418,616–418,616 | 329,052 | 329,052 | 9,464,012 | 9,464,012 |
| encoded-retained-map | 100,000 | spread-keys-32 | 418,616 | 403,093 | 338,398–418,670 | 329,052 | 313,529 | 9,464,012 | 9,432,965 |
| heap-btree-map | 100 | same-key-32 | 1,665 | 1,665 | 1,665–1,665 | 907 | 907 | 8,544,072 | 8,549,728 |
| heap-btree-map | 100 | spread-keys-32 | 1,665 | 1,425 | 1,219–1,630 | 907 | 667 | 8,544,072 | 8,549,249 |
| heap-btree-map | 10,000 | same-key-32 | 1,437 | 1,437 | 1,437–1,437 | 679 | 679 | 9,891,594 | 9,891,594 |
| heap-btree-map | 10,000 | spread-keys-32 | 1,437 | 1,848 | 1,405–2,157 | 679 | 1,090 | 9,891,594 | 9,892,416 |
| heap-btree-map | 100,000 | same-key-32 | 81,988 | 81,988 | 81,988–81,988 | 81,230 | 81,230 | 22,160,412 | 22,160,412 |
| heap-btree-map | 100,000 | spread-keys-32 | 81,988 | 17,596 | 1,787–82,178 | 81,230 | 16,838 | 22,160,412 | 22,016,144 |
| heap-hash-map | 100 | same-key-32 | 1,242 | 1,242 | 1,242–1,242 | 473 | 473 | 8,541,232 | 8,551,550 |
| heap-hash-map | 100 | spread-keys-32 | 1,242 | 1,198 | 1,195–1,242 | 473 | 429 | 8,541,232 | 8,551,462 |
| heap-hash-map | 10,000 | same-key-32 | 161,195 | 161,195 | 161,195–161,195 | 160,426 | 160,426 | 8,943,910 | 8,943,910 |
| heap-hash-map | 10,000 | spread-keys-32 | 161,195 | 153,453 | 81,195–241,195 | 160,426 | 152,684 | 8,943,910 | 8,928,426 |
| heap-hash-map | 100,000 | same-key-32 | 161,195 | 161,195 | 161,195–161,195 | 160,426 | 160,426 | 8,943,910 | 8,943,910 |
| heap-hash-map | 100,000 | spread-keys-32 | 161,195 | 158,614 | 81,195–161,195 | 160,426 | 157,845 | 8,943,910 | 8,938,749 |
| heap-native-hash | 100 | same-key-32 | 1,821 | 1,821 | 1,821–1,821 | 569 | 569 | 8,543,180 | 8,550,540 |
| heap-native-hash | 100 | spread-keys-32 | 1,821 | 1,897 | 1,821–2,586 | 569 | 645 | 8,543,180 | 8,550,691 |
| heap-native-hash | 10,000 | same-key-32 | 241,821 | 241,821 | 241,821–241,821 | 160,569 | 160,569 | 9,108,226 | 9,108,226 |
| heap-native-hash | 10,000 | spread-keys-32 | 241,821 | 314,122 | 241,821–322,127 | 160,569 | 232,870 | 9,108,226 | 9,252,828 |
| heap-native-hash | 100,000 | same-key-32 | 321,872 | 321,872 | 321,872–321,872 | 240,620 | 240,620 | 9,268,328 | 9,268,328 |
| heap-native-hash | 100,000 | spread-keys-32 | 321,872 | 321,852 | 321,821–322,025 | 240,620 | 240,600 | 9,268,328 | 9,268,289 |
| heap-native-map | 100 | same-key-32 | 1,877 | 1,877 | 1,877–1,877 | 820 | 820 | 8,564,894 | 8,575,404 |
| heap-native-map | 100 | spread-keys-32 | 1,877 | 1,827 | 1,516–2,130 | 820 | 770 | 8,564,894 | 8,575,305 |
| heap-native-map | 10,000 | same-key-32 | 242,208 | 242,208 | 242,208–242,208 | 241,151 | 241,151 | 9,104,946 | 9,104,946 |
| heap-native-map | 10,000 | spread-keys-32 | 242,208 | 229,368 | 82,461–322,323 | 241,151 | 228,311 | 9,104,946 | 9,079,267 |
| heap-native-map | 100,000 | same-key-32 | 162,254 | 162,254 | 162,254–162,254 | 161,197 | 161,197 | 8,941,452 | 8,941,452 |
| heap-native-map | 100,000 | spread-keys-32 | 162,254 | 356,143 | 242,178–402,808 | 161,197 | 355,086 | 8,941,452 | 9,329,230 |
| heap-native-vec | 100 | same-key-32 | 1,583 | 1,583 | 1,583–1,583 | 382 | 382 | 8,561,636 | 8,567,302 |
| heap-native-vec | 100 | spread-keys-32 | 1,583 | 1,583 | 1,583–1,583 | 382 | 382 | 8,561,636 | 8,567,302 |
| heap-native-vec | 10,000 | same-key-32 | 161,583 | 161,583 | 161,583–161,583 | 80,382 | 80,382 | 8,944,598 | 8,944,598 |
| heap-native-vec | 10,000 | spread-keys-32 | 161,583 | 138,357 | 81,583–161,583 | 80,382 | 57,156 | 8,944,598 | 8,898,146 |
| heap-native-vec | 100,000 | same-key-32 | 161,583 | 161,583 | 161,583–161,583 | 80,382 | 80,382 | 8,946,776 | 8,946,776 |
| heap-native-vec | 100,000 | spread-keys-32 | 161,583 | 159,002 | 81,583–161,583 | 80,382 | 77,801 | 8,946,776 | 8,941,615 |
| heap-vec | 100 | same-key-32 | 1,101 | 1,101 | 1,101–1,101 | 341 | 341 | 8,549,484 | 8,563,432 |
| heap-vec | 100 | spread-keys-32 | 1,101 | 1,101 | 1,101–1,101 | 341 | 341 | 8,549,484 | 8,563,432 |
| heap-vec | 10,000 | same-key-32 | 81,101 | 81,101 | 81,101–81,101 | 80,341 | 80,341 | 8,782,494 | 8,782,494 |
| heap-vec | 10,000 | spread-keys-32 | 81,101 | 60,456 | 1,101–81,101 | 80,341 | 59,696 | 8,782,494 | 8,741,204 |
| heap-vec | 100,000 | same-key-32 | 81,101 | 81,101 | 81,101–81,101 | 80,341 | 80,341 | 8,782,494 | 8,782,494 |
| heap-vec | 100,000 | spread-keys-32 | 81,101 | 78,520 | 1,101–81,101 | 80,341 | 77,760 | 8,782,494 | 8,777,333 |
| native-hash | 100 | same-key-32 | 95,937 | 95,934 | 95,934–95,934 | 6,380 | 6,380 | 8,743,862 | 8,753,750 |
| native-hash | 100 | spread-keys-32 | 95,937 | 96,010 | 95,934–96,699 | 6,380 | 6,456 | 8,743,862 | 8,753,901 |
| native-hash | 10,000 | same-key-32 | 335,934 | 335,934 | 335,934–335,934 | 246,380 | 246,380 | 9,292,878 | 9,292,878 |
| native-hash | 10,000 | spread-keys-32 | 335,934 | 335,977 | 335,934–336,240 | 246,380 | 246,423 | 9,292,878 | 9,292,964 |
| native-hash | 100,000 | same-key-32 | 335,985 | 335,985 | 335,985–335,985 | 246,431 | 246,431 | 9,292,980 | 9,292,980 |
| native-hash | 100,000 | spread-keys-32 | 335,985 | 335,965 | 335,934–336,138 | 246,431 | 246,411 | 9,292,980 | 9,292,941 |
| native-map | 100 | same-key-32 | 176,022 | 176,019 | 176,019–176,019 | 86,465 | 86,465 | 8,910,780 | 8,920,668 |
| native-map | 100 | spread-keys-32 | 176,022 | 175,970 | 175,662–176,272 | 86,465 | 86,416 | 8,910,780 | 8,920,570 |
| native-map | 10,000 | same-key-32 | 256,352 | 256,352 | 256,352–256,352 | 166,798 | 166,798 | 9,140,462 | 9,140,462 |
| native-map | 10,000 | spread-keys-32 | 256,352 | 344,158 | 256,375–416,600 | 166,798 | 254,604 | 9,140,462 | 9,316,074 |
| native-map | 100,000 | same-key-32 | 256,398 | 256,398 | 256,398–256,398 | 166,844 | 166,844 | 9,140,554 | 9,140,554 |
| native-map | 100,000 | spread-keys-32 | 256,398 | 460,606 | 336,326–497,132 | 166,844 | 371,052 | 9,140,554 | 9,548,969 |
| native-vec | 100 | same-key-32 | 95,667 | 95,664 | 95,664–95,664 | 6,110 | 6,110 | 8,750,496 | 8,760,384 |
| native-vec | 100 | spread-keys-32 | 95,667 | 95,664 | 95,664–95,664 | 6,110 | 6,110 | 8,750,496 | 8,760,384 |
| native-vec | 10,000 | same-key-32 | 175,664 | 175,664 | 175,664–175,664 | 86,110 | 86,110 | 8,979,512 | 8,979,512 |
| native-vec | 10,000 | spread-keys-32 | 175,664 | 175,664 | 175,664–175,664 | 86,110 | 86,110 | 8,979,512 | 8,979,512 |
| native-vec | 100,000 | same-key-32 | 175,664 | 175,664 | 175,664–175,664 | 86,110 | 86,110 | 8,979,512 | 8,979,512 |
| native-vec | 100,000 | spread-keys-32 | 175,664 | 175,664 | 175,664–175,664 | 86,110 | 86,110 | 8,979,512 | 8,979,512 |
| stable-deque | 100 | same-key-32 | 175,415 | 175,170 | 175,170–175,170 | 85,857 | 85,746 | 8,904,210 | 8,913,614 |
| stable-deque | 100 | spread-keys-32 | 175,415 | 146,659 | 94,812–175,170 | 85,857 | 57,235 | 8,904,210 | 8,856,592 |
| stable-deque | 10,000 | same-key-32 | 95,458 | 95,458 | 95,458–95,458 | 6,020 | 6,020 | 8,813,318 | 8,813,318 |
| stable-deque | 10,000 | spread-keys-32 | 95,458 | 129,006 | 95,458–175,458 | 6,020 | 39,568 | 8,813,318 | 8,880,415 |
| stable-deque | 100,000 | same-key-32 | 175,732 | 175,732 | 175,732–175,732 | 86,294 | 86,294 | 8,973,866 | 8,973,866 |
| stable-deque | 100,000 | spread-keys-32 | 175,732 | 137,022 | 95,732–255,732 | 86,294 | 47,584 | 8,973,866 | 8,896,447 |
| stable-hash | 100 | same-key-32 | 99,810 | 99,831 | 99,831–99,831 | 9,865 | 9,899 | 8,752,550 | 8,762,486 |
| stable-hash | 100 | spread-keys-32 | 99,810 | 99,819 | 99,693–100,107 | 9,865 | 9,887 | 8,752,550 | 8,762,462 |
| stable-hash | 10,000 | same-key-32 | 102,485 | 102,485 | 102,485–102,485 | 12,553 | 12,553 | 8,826,922 | 8,826,922 |
| stable-hash | 10,000 | spread-keys-32 | 102,485 | 102,427 | 101,342–102,669 | 12,553 | 12,495 | 8,826,922 | 8,826,805 |
| stable-hash | 100,000 | same-key-32 | 103,129 | 103,129 | 103,129–103,129 | 13,197 | 13,197 | 8,828,210 | 8,828,210 |
| stable-hash | 100,000 | spread-keys-32 | 103,129 | 102,945 | 102,439–103,904 | 13,197 | 13,013 | 8,828,210 | 8,827,842 |
| stable-map | 100 | same-key-32 | 185,736 | 185,733 | 185,733–185,733 | 96,055 | 96,055 | 8,927,476 | 8,937,364 |
| stable-map | 100 | spread-keys-32 | 185,736 | 139,259 | 105,616–185,786 | 96,055 | 49,581 | 8,927,476 | 8,844,416 |
| stable-map | 10,000 | same-key-32 | 110,945 | 110,945 | 110,945–110,945 | 21,023 | 21,023 | 8,846,916 | 8,846,916 |
| stable-map | 10,000 | spread-keys-32 | 110,945 | 116,023 | 110,715–190,940 | 21,023 | 26,101 | 8,846,916 | 8,857,073 |
| stable-map | 100,000 | same-key-32 | 111,077 | 111,077 | 111,077–111,077 | 21,155 | 21,155 | 8,847,180 | 8,847,180 |
| stable-map | 100,000 | spread-keys-32 | 111,077 | 111,038 | 110,811–111,131 | 21,155 | 21,116 | 8,847,180 | 8,847,101 |

## Lifecycle qualification

All populated entries were checked individually through actual queries. Mutations followed by a trap restored contents and Store allocation counters, including native growth. Privileged query mutations were discarded and later updates remained usable. The opaque child lifetime fixture verified creation before attachment, a stable alias surviving primary detach, final retirement of native segments through bounded maintenance messages, and rejection of the stale transient handle. KEEP converted root V1 to V2 while preserving child handles, reset ordinary runtime heap controls, and accepted fresh writes. Reordering native Entity fields without migration was rejected as SchemaMismatch with old code/state preserved. A subsequent explicit child V1-to-V2 conversion changed all 256 native Entity values and retained the stable history map.

Artifacts, exact source hashes, counters before/after each sample and population steps are retained beside this report in `results.json` and the source manifests.
