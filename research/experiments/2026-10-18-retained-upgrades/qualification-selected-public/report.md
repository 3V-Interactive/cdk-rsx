# Native retained collection benchmark

IC performance_counter(0) update intervals, not cycles or elapsed host time. Body starts after Candid request decoding and includes root access/finalization. Native batch/scan hot intervals start inside an admitted reader/writer and exclude allocation preparation; native public single-point hot intervals include collection admission. Encoded controls time ordinary view calls. WarmGet performs an untimed first lookup pass before hot timing; the timed pass outcome is verified. Full body retains that warmup cost. Isolated samples restore a snapshot and perform one untimed no-op benchmark_warmup update before each operation. Consecutive samples restore once, perform one untimed no-op update, then execute 32 separate update calls, with no intervening canister query, status, snapshot or lifecycle operation. PocketIC host cycle-balance inspection records observed canister cycle debit; this is not whole-call instructions. Warmup replies and charges are recorded separately; measured balances start afterwards. The no-op does not retain IC memory-tracking warmth across executions. Client request bytes are cached; every response is freshly decoded and verified.

Shared u64 traces/checksums; std heap collections have different algorithms, allocator/layout, hashing and no persistence. Exact native core heap controls share the probe/slot algorithms; heap Hash growth recomputes hashes and heap Vec growth copies old rows, unlike the retained allocation wrappers. These are not identical allocator controls. Std Hash uses a different hash function. EncodedRetained controls are explicitly historical representation controls, not the intended new retained API.

Remaining capacity subtracts committed IC allocated memory from platform limits; this is not allocator free space or a promise all remaining bytes are allocatable. Population step sums are not one atomic message. Queries verify every populated entry; all timed reads are update calls.

PocketIC 16.0.0; V1 Wasm 1,422,797 bytes; V2 1,558,464 bytes.

## Committed population memory

| Collection | Entries | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | 164,474,456 | 18,153,472 | 1,376,256 | 29,184 |
| heap-hash-map | 100,000 | 371,746,342 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-hash | 100,000 | 579,949,972 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-map | 100,000 | 504,219,510 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-vec | 100,000 | 43,180,495 | 18,153,472 | 1,376,256 | 29,184 |
| heap-vec | 100,000 | 24,319,561 | 18,153,472 | 1,376,256 | 29,184 |
| native-hash | 100,000 | 746,462,265 | 24,444,928 | 1,376,256 | 4,223,488 |
| native-map | 100,000 | 602,059,929 | 22,347,776 | 1,376,256 | 4,225,280 |
| native-vec | 100,000 | 50,975,891 | 20,250,624 | 1,376,256 | 2,126,592 |
| stable-deque | 100,000 | 499,090,709 | 18,153,472 | 1,376,256 | 975,616 |
| stable-hash | 100,000 | 2,040,265,428 | 18,153,472 | 7,667,712 | 6,346,496 |
| stable-map | 100,000 | 3,892,831,406 | 18,153,472 | 7,667,712 | 7,087,616 |

## Instruction samples

Hot averages divide total hot instructions by operations; cold point operations are one per independently restored execution. Each body column remains a complete scoped interval.

| Collection | Entries | Operation | Avg body instructions | Avg hot instructions/op | Avg warmup instructions | Trial body min–max | Avg observed cycle debit |
|---|---:|---|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | far-keys-point-get-32 | 195,088 | 6,072.81 | 213 | 195,088–195,088 | 22,876,652 |
| heap-btree-map | 100,000 | get-1024 | 1,266,136 | 1,235.72 | 213 | 1,266,136–1,266,136 | 41,425,888 |
| heap-btree-map | 100,000 | get-first | 1,448 | 690.00 | 213 | 1,448–1,448 | 21,984,220 |
| heap-btree-map | 100,000 | get-last | 2,818 | 2,060.00 | 213 | 2,818–2,818 | 21,986,960 |
| heap-btree-map | 100,000 | get-middle | 81,988 | 81,230.00 | 213 | 81,988–81,988 | 22,145,300 |
| heap-btree-map | 100,000 | get-miss | 82,019 | 81,261.00 | 213 | 82,019–82,019 | 22,145,362 |
| heap-btree-map | 100,000 | insert-128 | 257,768 | 2,009.46 | 0 | 257,768–257,768 | 24,562,254 |
| heap-btree-map | 100,000 | insert-one | 82,117 | 81,560.00 | 0 | 82,117–82,117 | 22,146,884 |
| heap-btree-map | 100,000 | near-keys-point-get-32 | 111,926 | 3,474.00 | 213 | 111,926–111,926 | 22,710,328 |
| heap-btree-map | 100,000 | replace-one | 81,760 | 81,203.00 | 0 | 81,760–81,760 | 22,146,170 |
| heap-btree-map | 100,000 | same-key-get-32 | 111,500 | 3,460.69 | 213 | 111,500–111,500 | 22,711,112 |
| heap-btree-map | 100,000 | same-key-point-get-32 | 111,500 | 3,460.69 | 213 | 111,500–111,500 | 22,709,476 |
| heap-btree-map | 100,000 | scan | 7,471,305 | 74.71 | 0 | 7,471,305–7,471,305 | 36,906,896 |
| heap-btree-map | 100,000 | warm-far-keys-32 | 228,654 | 1,072.81 | 193,779 | 228,654–228,654 | 22,945,138 |
| heap-btree-map | 100,000 | warm-get-16384 | 18,931,603 | 1,079.23 | 1,248,955 | 18,931,603–18,931,603 | 76,756,540 |
| heap-btree-map | 100,000 | warm-same-key-1 | 82,950 | 1,230.00 | 81,175 | 82,950–82,950 | 22,148,578 |
| heap-btree-map | 100,000 | warm-same-key-32 | 141,478 | 960.69 | 110,191 | 141,478–141,478 | 22,770,786 |
| heap-hash-map | 100,000 | far-keys-point-get-32 | 1,765,768 | 55,156.22 | 213 | 1,765,768–1,765,768 | 12,642,796 |
| heap-hash-map | 100,000 | get-1024 | 2,874,638 | 2,806.51 | 213 | 2,874,638–2,874,638 | 31,266,508 |
| heap-hash-map | 100,000 | get-first | 161,195 | 160,426.00 | 213 | 161,195–161,195 | 8,931,604 |
| heap-hash-map | 100,000 | get-last | 161,195 | 160,426.00 | 213 | 161,195–161,195 | 8,931,604 |
| heap-hash-map | 100,000 | get-middle | 161,195 | 160,426.00 | 213 | 161,195–161,195 | 8,931,604 |
| heap-hash-map | 100,000 | get-miss | 81,169 | 80,400.00 | 213 | 81,169–81,169 | 8,771,552 |
| heap-hash-map | 100,000 | insert-128 | 5,632,304 | 43,997.94 | 0 | 5,632,304–5,632,304 | 21,935,054 |
| heap-hash-map | 100,000 | insert-one | 321,018 | 320,450.00 | 0 | 321,018–321,018 | 9,252,418 |
| heap-hash-map | 100,000 | near-keys-point-get-32 | 1,925,815 | 60,157.69 | 213 | 1,925,815–1,925,815 | 12,962,890 |
| heap-hash-map | 100,000 | replace-one | 240,957 | 240,389.00 | 0 | 240,957–240,957 | 9,092,296 |
| heap-hash-map | 100,000 | same-key-get-32 | 165,721 | 5,154.75 | 213 | 165,721–165,721 | 9,444,160 |
| heap-hash-map | 100,000 | same-key-point-get-32 | 165,721 | 5,154.75 | 213 | 165,721–165,721 | 9,442,702 |
| heap-hash-map | 100,000 | scan | 7,577,553 | 75.77 | 0 | 7,577,553–7,577,553 | 23,746,790 |
| heap-hash-map | 100,000 | warm-far-keys-32 | 1,770,004 | 156.22 | 1,764,449 | 1,770,004–1,770,004 | 12,652,158 |
| heap-hash-map | 100,000 | warm-get-16384 | 5,315,917 | 150.02 | 2,857,447 | 5,315,917–5,315,917 | 36,148,222 |
| heap-hash-map | 100,000 | warm-same-key-1 | 161,354 | 426.00 | 160,372 | 161,354–161,354 | 8,932,684 |
| heap-hash-map | 100,000 | warm-same-key-32 | 169,910 | 154.75 | 164,402 | 169,910–169,910 | 9,451,970 |
| heap-native-hash | 100,000 | far-keys-point-get-32 | 1,848,795 | 55,236.75 | 224 | 1,848,795–1,848,795 | 12,811,914 |
| heap-native-hash | 100,000 | get-1024 | 4,143,605 | 4,045.30 | 224 | 4,143,605–4,143,605 | 33,807,506 |
| heap-native-hash | 100,000 | get-first | 161,709 | 80,490.00 | 224 | 161,709–161,709 | 8,935,696 |
| heap-native-hash | 100,000 | get-last | 161,937 | 80,718.00 | 224 | 161,937–161,937 | 8,936,152 |
| heap-native-hash | 100,000 | get-middle | 161,766 | 80,547.00 | 224 | 161,766–161,766 | 8,935,810 |
| heap-native-hash | 100,000 | get-miss | 161,691 | 80,472.00 | 224 | 161,691–161,691 | 8,935,660 |
| heap-native-hash | 100,000 | insert-128 | 7,444,705 | 57,525.26 | 0 | 7,444,705–7,444,705 | 25,562,920 |
| heap-native-hash | 100,000 | insert-one | 321,982 | 240,510.00 | 0 | 321,982–321,982 | 9,257,410 |
| heap-native-hash | 100,000 | near-keys-point-get-32 | 1,932,557 | 57,854.31 | 224 | 1,932,557–1,932,557 | 12,979,438 |
| heap-native-hash | 100,000 | replace-one | 242,015 | 160,543.00 | 0 | 242,015–242,015 | 9,097,476 |
| heap-native-hash | 100,000 | same-key-get-32 | 169,764 | 2,767.03 | 224 | 169,764–169,764 | 9,455,310 |
| heap-native-hash | 100,000 | same-key-point-get-32 | 169,764 | 2,767.03 | 224 | 169,764–169,764 | 9,453,852 |
| heap-native-hash | 100,000 | scan | 13,026,639 | 129.46 | 0 | 13,026,639–13,026,639 | 34,648,026 |
| heap-native-hash | 100,000 | warm-far-keys-32 | 1,855,572 | 236.75 | 1,767,001 | 1,855,572–1,855,572 | 12,826,358 |
| heap-native-hash | 100,000 | warm-get-16384 | 8,959,978 | 295.05 | 4,124,947 | 8,959,978–8,959,978 | 43,439,408 |
| heap-native-hash | 100,000 | warm-same-key-1 | 162,041 | 547.00 | 80,499 | 162,041–162,041 | 8,937,122 |
| heap-native-hash | 100,000 | warm-same-key-32 | 177,510 | 267.03 | 87,970 | 177,510–177,510 | 9,470,234 |
| heap-native-map | 100,000 | far-keys-point-get-32 | 2,198,695 | 68,666.12 | 222 | 2,198,695–2,198,695 | 13,505,262 |
| heap-native-map | 100,000 | get-1024 | 4,362,693 | 4,259.10 | 222 | 4,362,693–4,362,693 | 34,241,338 |
| heap-native-map | 100,000 | get-first | 242,290 | 240,911.00 | 222 | 242,290–242,290 | 9,089,506 |
| heap-native-map | 100,000 | get-last | 243,361 | 241,982.00 | 222 | 243,361–243,361 | 9,091,648 |
| heap-native-map | 100,000 | get-middle | 162,521 | 161,142.00 | 222 | 162,521–162,521 | 8,929,968 |
| heap-native-map | 100,000 | get-miss | 242,648 | 241,269.00 | 222 | 242,648–242,648 | 9,090,222 |
| heap-native-map | 100,000 | insert-128 | 890,683 | 6,936.94 | 0 | 890,683–890,683 | 12,450,566 |
| heap-native-map | 100,000 | insert-one | 324,555 | 321,800.00 | 0 | 324,555–324,555 | 9,255,166 |
| heap-native-map | 100,000 | near-keys-point-get-32 | 436,609 | 13,600.94 | 222 | 436,609–436,609 | 9,981,090 |
| heap-native-map | 100,000 | replace-one | 243,966 | 241,211.00 | 0 | 243,966–243,966 | 9,093,988 |
| heap-native-map | 100,000 | same-key-get-32 | 188,933 | 5,861.06 | 222 | 188,933–188,933 | 9,487,648 |
| heap-native-map | 100,000 | same-key-point-get-32 | 188,933 | 5,861.06 | 222 | 188,933–188,933 | 9,485,738 |
| heap-native-map | 100,000 | scan | 8,584,604 | 85.83 | 0 | 8,584,604–8,584,604 | 25,756,470 |
| heap-native-map | 100,000 | warm-far-keys-32 | 2,236,106 | 1,166.12 | 2,197,633 | 2,236,106–2,236,106 | 13,581,168 |
| heap-native-map | 100,000 | warm-get-16384 | 22,950,914 | 1,133.84 | 4,372,903 | 22,950,914–22,950,914 | 71,417,118 |
| heap-native-map | 100,000 | warm-same-key-1 | 163,405 | 1,142.00 | 161,106 | 163,405–163,405 | 8,932,468 |
| heap-native-map | 100,000 | warm-same-key-32 | 216,694 | 861.06 | 187,983 | 216,694–216,694 | 9,542,344 |
| heap-native-vec | 100,000 | far-keys-point-get-32 | 1,044,652 | 30,107.84 | 224 | 1,044,652–1,044,652 | 11,203,060 |
| heap-native-vec | 100,000 | get-1024 | 1,062,860 | 1,036.78 | 224 | 1,062,860–1,062,860 | 27,645,448 |
| heap-native-vec | 100,000 | get-first | 81,583 | 382.00 | 224 | 81,583–81,583 | 8,774,876 |
| heap-native-vec | 100,000 | get-last | 161,583 | 80,382.00 | 224 | 161,583–161,583 | 8,934,876 |
| heap-native-vec | 100,000 | get-middle | 161,583 | 80,382.00 | 224 | 161,583–161,583 | 8,934,876 |
| heap-native-vec | 100,000 | get-miss | 81,546 | 345.00 | 224 | 81,546–81,546 | 8,774,802 |
| heap-native-vec | 100,000 | insert-128 | 330,863 | 1,949.07 | 0 | 330,863–330,863 | 11,334,668 |
| heap-native-vec | 100,000 | insert-one | 321,719 | 240,337.00 | 0 | 321,719–321,719 | 9,256,316 |
| heap-native-vec | 100,000 | near-keys-point-get-32 | 164,652 | 2,607.84 | 224 | 164,652–164,652 | 9,443,060 |
| heap-native-vec | 100,000 | same-key-get-32 | 164,652 | 2,607.84 | 224 | 164,652–164,652 | 9,444,518 |
| heap-native-vec | 100,000 | same-key-point-get-32 | 164,652 | 2,607.84 | 224 | 164,652–164,652 | 9,443,060 |
| heap-native-vec | 100,000 | scan | 5,241,387 | 51.60 | 0 | 5,241,387–5,241,387 | 19,076,954 |
| heap-native-vec | 100,000 | warm-far-keys-32 | 1,047,296 | 107.84 | 962,868 | 1,047,296–1,047,296 | 11,209,238 |
| heap-native-vec | 100,000 | warm-get-16384 | 2,667,713 | 99.03 | 1,044,212 | 2,667,713–2,667,713 | 30,854,310 |
| heap-native-vec | 100,000 | warm-same-key-1 | 161,685 | 382.00 | 80,326 | 161,685–161,685 | 8,935,842 |
| heap-native-vec | 100,000 | warm-same-key-32 | 167,296 | 107.84 | 82,868 | 167,296–167,296 | 9,449,238 |
| heap-vec | 100,000 | far-keys-point-get-32 | 1,043,302 | 32,579.44 | 213 | 1,043,302–1,043,302 | 11,196,488 |
| heap-vec | 100,000 | get-1024 | 1,033,734 | 1,008.76 | 213 | 1,033,734–1,033,734 | 27,265,094 |
| heap-vec | 100,000 | get-first | 1,101 | 341.00 | 213 | 1,101–1,101 | 8,610,286 |
| heap-vec | 100,000 | get-last | 81,101 | 80,341.00 | 213 | 81,101–81,101 | 8,770,286 |
| heap-vec | 100,000 | get-middle | 81,101 | 80,341.00 | 213 | 81,101–81,101 | 8,770,286 |
| heap-vec | 100,000 | get-miss | 1,091 | 331.00 | 213 | 1,091–1,091 | 8,610,266 |
| heap-vec | 100,000 | insert-128 | 168,341 | 1,310.80 | 0 | 168,341–168,341 | 11,005,708 |
| heap-vec | 100,000 | insert-one | 160,848 | 160,289.00 | 0 | 160,848–160,848 | 8,930,948 |
| heap-vec | 100,000 | near-keys-point-get-32 | 83,302 | 2,579.44 | 213 | 83,302–83,302 | 9,276,488 |
| heap-vec | 100,000 | same-key-get-32 | 83,302 | 2,579.44 | 213 | 83,302–83,302 | 9,277,946 |
| heap-vec | 100,000 | same-key-point-get-32 | 83,302 | 2,579.44 | 213 | 83,302–83,302 | 9,276,488 |
| heap-vec | 100,000 | scan | 2,790,810 | 27.90 | 0 | 2,790,810–2,790,810 | 14,172,060 |
| heap-vec | 100,000 | warm-far-keys-32 | 1,044,751 | 79.44 | 1,041,662 | 1,044,751–1,044,751 | 11,200,276 |
| heap-vec | 100,000 | warm-get-16384 | 2,169,631 | 71.03 | 1,005,310 | 2,169,631–2,169,631 | 29,536,110 |
| heap-vec | 100,000 | warm-same-key-1 | 81,184 | 341.00 | 80,296 | 81,184–81,184 | 8,771,214 |
| heap-vec | 100,000 | warm-same-key-32 | 84,751 | 79.44 | 81,662 | 84,751–84,751 | 9,280,276 |
| native-hash | 100,000 | far-keys-point-get-32 | 1,999,146 | 62,163.97 | 200 | 1,999,146–1,999,146 | 13,109,884 |
| native-hash | 100,000 | get-1024 | 5,277,326 | 5,139.04 | 215 | 5,277,326–5,277,326 | 35,692,072 |
| native-hash | 100,000 | get-first | 95,491 | 85,593.00 | 200 | 95,491–95,491 | 8,795,466 |
| native-hash | 100,000 | get-last | 95,719 | 85,821.00 | 200 | 95,719–95,719 | 8,795,922 |
| native-hash | 100,000 | get-middle | 95,548 | 85,650.00 | 200 | 95,548–95,548 | 8,795,580 |
| native-hash | 100,000 | get-miss | 95,471 | 85,573.00 | 200 | 95,471–95,471 | 8,795,426 |
| native-hash | 100,000 | insert-128 | 8,664,552 | 66,898.55 | 0 | 8,664,552–8,664,552 | 27,996,546 |
| native-hash | 100,000 | insert-one | 342,091 | 256,784.00 | 0 | 342,091–342,091 | 9,290,180 |
| native-hash | 100,000 | near-keys-point-get-32 | 1,842,908 | 57,281.53 | 200 | 1,842,908–1,842,908 | 12,797,408 |
| native-hash | 100,000 | replace-one | 262,124 | 176,817.00 | 0 | 262,124–262,124 | 9,130,246 |
| native-hash | 100,000 | same-key-get-32 | 103,527 | 2,766.91 | 215 | 103,527–103,527 | 9,320,252 |
| native-hash | 100,000 | same-key-point-get-32 | 160,115 | 4,694.25 | 200 | 160,115–160,115 | 9,431,822 |
| native-hash | 100,000 | scan | 14,240,444 | 142.26 | 0 | 14,240,444–14,240,444 | 37,067,896 |
| native-hash | 100,000 | warm-far-keys-32 | 1,949,337 | 236.62 | 1,926,994 | 1,949,337–1,949,337 | 13,011,238 |
| native-hash | 100,000 | warm-get-16384 | 10,093,701 | 295.05 | 5,244,940 | 10,093,701–10,093,701 | 45,324,188 |
| native-hash | 100,000 | warm-same-key-1 | 95,843 | 543.00 | 80,492 | 95,843–95,843 | 8,797,150 |
| native-hash | 100,000 | warm-same-key-32 | 111,275 | 266.91 | 87,963 | 111,275–111,275 | 9,335,114 |
| native-map | 100,000 | far-keys-point-get-32 | 2,193,029 | 68,222.81 | 200 | 2,193,029–2,193,029 | 13,499,260 |
| native-map | 100,000 | get-1024 | 4,846,314 | 4,718.01 | 215 | 4,846,314–4,846,314 | 34,895,080 |
| native-map | 100,000 | get-first | 255,992 | 246,115.00 | 200 | 255,992–255,992 | 9,121,802 |
| native-map | 100,000 | get-last | 257,063 | 247,186.00 | 200 | 257,063–257,063 | 9,123,944 |
| native-map | 100,000 | get-middle | 176,227 | 166,350.00 | 200 | 176,227–176,227 | 8,962,272 |
| native-map | 100,000 | get-miss | 256,348 | 246,471.00 | 200 | 256,348–256,348 | 9,122,514 |
| native-map | 100,000 | insert-128 | 1,233,315 | 8,189.25 | 0 | 1,233,315–1,233,315 | 13,134,758 |
| native-map | 100,000 | insert-one | 506,901 | 421,848.00 | 0 | 506,901–506,901 | 9,625,054 |
| native-map | 100,000 | near-keys-point-get-32 | 510,939 | 15,657.50 | 200 | 510,939–510,939 | 10,135,080 |
| native-map | 100,000 | replace-one | 426,312 | 341,259.00 | 0 | 426,312–426,312 | 9,463,876 |
| native-map | 100,000 | same-key-get-32 | 202,372 | 5,852.44 | 215 | 202,372–202,372 | 9,519,536 |
| native-map | 100,000 | same-key-point-get-32 | 263,379 | 7,921.25 | 200 | 263,379–263,379 | 9,639,960 |
| native-map | 100,000 | scan | 8,998,307 | 89.83 | 0 | 8,998,307–8,998,307 | 26,588,954 |
| native-map | 100,000 | warm-far-keys-32 | 2,169,489 | 1,155.75 | 2,117,626 | 2,169,489–2,169,489 | 13,453,060 |
| native-map | 100,000 | warm-get-16384 | 23,283,755 | 1,124.02 | 4,852,896 | 23,283,755–23,283,755 | 71,769,144 |
| native-map | 100,000 | warm-same-key-1 | 177,081 | 1,114.00 | 161,099 | 177,081–177,081 | 8,964,940 |
| native-map | 100,000 | warm-same-key-32 | 230,133 | 852.44 | 187,976 | 230,133–230,133 | 9,574,348 |
| native-vec | 100,000 | far-keys-point-get-32 | 1,593,481 | 49,487.44 | 200 | 1,593,481–1,593,481 | 12,302,144 |
| native-vec | 100,000 | get-1024 | 1,634,539 | 1,581.64 | 215 | 1,634,539–1,634,539 | 28,412,600 |
| native-vec | 100,000 | get-first | 95,253 | 85,424.00 | 200 | 95,253–95,253 | 8,802,108 |
| native-vec | 100,000 | get-last | 95,253 | 85,424.00 | 200 | 95,253–95,253 | 8,802,108 |
| native-vec | 100,000 | get-middle | 95,253 | 85,424.00 | 200 | 95,253–95,253 | 8,802,108 |
| native-vec | 100,000 | get-miss | 15,209 | 5,380.00 | 200 | 15,209–15,209 | 8,642,020 |
| native-vec | 100,000 | insert-128 | 350,340 | 1,949.32 | 0 | 350,340–350,340 | 11,375,860 |
| native-vec | 100,000 | insert-one | 340,359 | 255,306.00 | 0 | 340,359–340,359 | 9,293,592 |
| native-vec | 100,000 | near-keys-point-get-32 | 153,481 | 4,487.44 | 200 | 153,481–153,481 | 9,422,144 |
| native-vec | 100,000 | same-key-get-32 | 98,331 | 2,605.47 | 215 | 98,331–98,331 | 9,313,684 |
| native-vec | 100,000 | same-key-point-get-32 | 153,481 | 4,487.44 | 200 | 153,481–153,481 | 9,422,144 |
| native-vec | 100,000 | scan | 5,535,067 | 55.20 | 0 | 5,535,067–5,535,067 | 19,664,190 |
| native-vec | 100,000 | warm-far-keys-32 | 1,540,913 | 105.47 | 1,522,797 | 1,540,913–1,540,913 | 12,198,006 |
| native-vec | 100,000 | warm-get-16384 | 3,206,626 | 97.03 | 1,602,157 | 3,206,626–3,206,626 | 31,556,108 |
| native-vec | 100,000 | warm-same-key-1 | 95,354 | 368.00 | 80,317 | 95,354–95,354 | 8,803,136 |
| native-vec | 100,000 | warm-same-key-32 | 100,913 | 105.47 | 82,797 | 100,913–100,913 | 9,318,006 |
| stable-deque | 100,000 | far-keys-point-get-32 | 825,251 | 25,484.47 | 220 | 825,251–825,251 | 10,759,358 |
| stable-deque | 100,000 | get-1024 | 4,214,699 | 4,106.38 | 220 | 4,214,699–4,214,699 | 33,571,024 |
| stable-deque | 100,000 | get-first | 15,484 | 5,611.00 | 220 | 15,484–15,484 | 8,640,002 |
| stable-deque | 100,000 | get-last | 15,501 | 5,628.00 | 220 | 15,501–15,501 | 8,640,036 |
| stable-deque | 100,000 | get-middle | 96,390 | 86,517.00 | 220 | 96,390–96,390 | 8,801,814 |
| stable-deque | 100,000 | get-miss | 13,033 | 3,496.00 | 220 | 13,033–13,033 | 8,635,100 |
| stable-deque | 100,000 | insert-128 | 1,200,685 | 8,678.10 | 0 | 1,200,685–1,200,685 | 13,071,074 |
| stable-deque | 100,000 | insert-one | 336,535 | 246,678.00 | 0 | 336,535–336,535 | 9,283,618 |
| stable-deque | 100,000 | near-keys-point-get-32 | 347,046 | 10,540.56 | 220 | 347,046–347,046 | 9,802,948 |
| stable-deque | 100,000 | same-key-get-32 | 347,041 | 10,540.56 | 220 | 347,041–347,041 | 9,804,874 |
| stable-deque | 100,000 | same-key-point-get-32 | 347,046 | 10,540.56 | 220 | 347,046–347,046 | 9,802,948 |
| stable-deque | 100,000 | scan | 20,693,775 | 206.84 | 0 | 20,693,775–20,693,775 | 49,980,404 |
| stable-deque | 100,000 | warm-far-keys-32 | 1,396,744 | 17,884.91 | 814,904 | 1,396,744–1,396,744 | 11,903,446 |
| stable-deque | 100,000 | warm-get-16384 | 52,220,921 | 2,931.15 | 4,187,473 | 52,220,921–52,220,921 | 129,582,844 |
| stable-deque | 100,000 | warm-same-key-1 | 259,313 | 163,220.00 | 86,445 | 259,313–259,313 | 9,128,648 |
| stable-deque | 100,000 | warm-same-key-32 | 440,334 | 2,941.00 | 336,699 | 440,334–440,334 | 9,990,626 |
| stable-hash | 100,000 | far-keys-point-get-32 | 731,208 | 22,530.41 | 220 | 731,208–731,208 | 10,570,822 |
| stable-hash | 100,000 | get-1024 | 12,457,210 | 12,155.23 | 220 | 12,457,210–12,457,210 | 50,055,596 |
| stable-hash | 100,000 | get-first | 23,245 | 12,989.00 | 220 | 23,245–23,245 | 8,655,074 |
| stable-hash | 100,000 | get-last | 24,073 | 13,817.00 | 220 | 24,073–24,073 | 8,656,730 |
| stable-hash | 100,000 | get-middle | 23,567 | 13,311.00 | 220 | 23,567–23,567 | 8,655,718 |
| stable-hash | 100,000 | get-miss | 23,685 | 13,429.00 | 220 | 23,685–23,685 | 8,655,954 |
| stable-hash | 100,000 | insert-128 | 11,558,338 | 89,591.80 | 0 | 11,558,338–11,558,338 | 33,785,930 |
| stable-hash | 100,000 | insert-one | 347,250 | 256,691.00 | 0 | 347,250–347,250 | 9,304,598 |
| stable-hash | 100,000 | near-keys-point-get-32 | 575,624 | 17,668.41 | 220 | 575,624–575,624 | 10,259,654 |
| stable-hash | 100,000 | replace-one | 346,069 | 255,510.00 | 0 | 346,069–346,069 | 9,302,236 |
| stable-hash | 100,000 | same-key-get-32 | 497,243 | 15,219.16 | 220 | 497,243–497,243 | 10,104,828 |
| stable-hash | 100,000 | same-key-point-get-32 | 497,248 | 15,219.16 | 220 | 497,248–497,248 | 10,102,902 |
| stable-hash | 100,000 | scan | 125,862,885 | 1,258.53 | 0 | 125,862,885–125,862,885 | 260,318,174 |
| stable-hash | 100,000 | warm-far-keys-32 | 2,965,912 | 69,860.25 | 720,374 | 2,965,912–2,965,912 | 15,041,332 |
| stable-hash | 100,000 | warm-get-16384 | 137,179,384 | 7,613.52 | 12,429,488 | 137,179,384–137,179,384 | 299,499,320 |
| stable-hash | 100,000 | warm-same-key-1 | 271,098 | 247,828.00 | 13,239 | 271,098–271,098 | 9,151,768 |
| stable-hash | 100,000 | warm-same-key-32 | 737,992 | 7,549.00 | 486,414 | 737,992–737,992 | 10,585,492 |
| stable-map | 100,000 | far-keys-point-get-32 | 828,945 | 25,585.00 | 220 | 828,945–828,945 | 10,769,370 |
| stable-map | 100,000 | get-1024 | 21,952,834 | 21,428.30 | 220 | 21,952,834–21,952,834 | 69,049,918 |
| stable-map | 100,000 | get-first | 111,351 | 101,105.00 | 220 | 111,351–111,351 | 8,834,360 |
| stable-map | 100,000 | get-last | 31,426 | 21,180.00 | 220 | 31,426–31,426 | 8,674,510 |
| stable-map | 100,000 | get-middle | 31,515 | 21,269.00 | 220 | 31,515–31,515 | 8,674,688 |
| stable-map | 100,000 | get-miss | 30,956 | 20,710.00 | 220 | 30,956–30,956 | 8,673,570 |
| stable-map | 100,000 | insert-128 | 5,446,865 | 41,847.26 | 0 | 5,446,865–5,446,865 | 21,566,058 |
| stable-map | 100,000 | insert-one | 523,637 | 433,259.00 | 0 | 523,637–523,637 | 9,660,446 |
| stable-map | 100,000 | near-keys-point-get-32 | 909,110 | 28,090.16 | 220 | 909,110–909,110 | 10,929,700 |
| stable-map | 100,000 | replace-one | 520,930 | 430,552.00 | 0 | 520,930–520,930 | 9,655,032 |
| stable-map | 100,000 | same-key-get-32 | 750,576 | 23,136.12 | 220 | 750,576–750,576 | 10,614,568 |
| stable-map | 100,000 | same-key-point-get-32 | 750,581 | 23,136.12 | 220 | 750,581–750,581 | 10,612,642 |
| stable-map | 100,000 | scan | 100,091,995 | 1,000.82 | 0 | 100,091,995–100,091,995 | 208,779,468 |
| stable-map | 100,000 | warm-far-keys-32 | 5,718,773 | 152,832.88 | 818,121 | 5,718,773–5,718,773 | 20,550,128 |
| stable-map | 100,000 | warm-get-16384 | 232,082,928 | 12,826.40 | 21,925,117 | 232,082,928–232,082,928 | 489,309,482 |
| stable-map | 100,000 | warm-same-key-1 | 364,381 | 333,163.00 | 21,197 | 364,381–364,381 | 9,341,408 |
| stable-map | 100,000 | warm-same-key-32 | 1,162,045 | 12,884.00 | 739,757 | 1,162,045–1,162,045 | 11,436,672 |

## Consecutive actor calls

Each sequence restores once, then performs 32 separate update calls. No canister query, status, snapshot, start or stop occurs between these calls. The repeated-key request is encoded once on the client; every reply is decoded and verified. Calls 2–32 averages exclude call 1. Instruction columns are endpoint body/hot intervals, not whole-call instructions. Cycle columns are observed canister cycle-balance debits via non-executing PocketIC host inspection, covering full update charging and any other charged debits. No cycle-to-instruction conversion is applied.

| Collection | Entries | Sequence | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 hot | Calls 2–32 avg hot | Call 1 cycles | Calls 2–32 avg cycles |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | far-keys-32 | 1,448 | 12,444 | 1,743–82,113 | 690 | 11,686 | 21,984,220 | 22,638,764 |
| heap-btree-map | 100,000 | near-keys-32 | 81,988 | 7,163 | 1,787–82,073 | 81,230 | 6,405 | 22,145,300 | 22,638,525 |
| heap-btree-map | 100,000 | same-key-32 | 81,988 | 1,988 | 1,988–1,988 | 81,230 | 1,230 | 22,145,300 | 22,638,498 |
| heap-btree-map | 100,000 | spread-keys-32 | 81,988 | 12,434 | 1,778–82,078 | 81,230 | 11,676 | 22,145,300 | 22,638,746 |
| heap-hash-map | 100,000 | far-keys-32 | 161,195 | 161,197 | 161,195–161,242 | 160,426 | 160,428 | 8,931,604 | 8,941,767 |
| heap-hash-map | 100,000 | near-keys-32 | 161,195 | 158,617 | 81,195–161,242 | 160,426 | 157,848 | 8,931,604 | 8,936,609 |
| heap-hash-map | 100,000 | same-key-32 | 161,195 | 161,195 | 161,195–161,195 | 160,426 | 160,426 | 8,931,604 | 8,941,764 |
| heap-hash-map | 100,000 | spread-keys-32 | 161,195 | 158,614 | 81,195–161,195 | 160,426 | 157,845 | 8,931,604 | 8,936,603 |
| heap-native-hash | 100,000 | far-keys-32 | 161,709 | 161,737 | 161,709–161,937 | 80,490 | 80,518 | 8,935,696 | 8,945,911 |
| heap-native-hash | 100,000 | near-keys-32 | 161,766 | 161,856 | 161,709–163,191 | 80,547 | 80,637 | 8,935,810 | 8,946,150 |
| heap-native-hash | 100,000 | same-key-32 | 161,766 | 161,766 | 161,766–161,766 | 80,547 | 80,547 | 8,935,810 | 8,945,970 |
| heap-native-hash | 100,000 | spread-keys-32 | 161,766 | 161,744 | 161,709–161,937 | 80,547 | 80,525 | 8,935,810 | 8,945,926 |
| heap-native-map | 100,000 | far-keys-32 | 242,290 | 224,779 | 162,346–243,361 | 240,911 | 223,400 | 9,089,506 | 9,067,270 |
| heap-native-map | 100,000 | near-keys-32 | 162,521 | 237,607 | 162,544–242,934 | 161,142 | 236,228 | 8,929,968 | 9,092,927 |
| heap-native-map | 100,000 | same-key-32 | 162,521 | 162,521 | 162,521–162,521 | 161,142 | 161,142 | 8,929,968 | 8,942,754 |
| heap-native-map | 100,000 | spread-keys-32 | 162,521 | 227,362 | 82,462–243,242 | 161,142 | 225,983 | 8,929,968 | 9,072,436 |
| heap-native-vec | 100,000 | far-keys-32 | 81,583 | 159,002 | 81,583–161,583 | 382 | 77,801 | 8,774,876 | 8,939,875 |
| heap-native-vec | 100,000 | near-keys-32 | 161,583 | 161,583 | 161,583–161,583 | 80,382 | 80,382 | 8,934,876 | 8,945,036 |
| heap-native-vec | 100,000 | same-key-32 | 161,583 | 161,583 | 161,583–161,583 | 80,382 | 80,382 | 8,934,876 | 8,945,036 |
| heap-native-vec | 100,000 | spread-keys-32 | 161,583 | 159,002 | 81,583–161,583 | 80,382 | 77,801 | 8,934,876 | 8,939,875 |
| heap-vec | 100,000 | far-keys-32 | 1,101 | 81,101 | 81,101–81,101 | 341 | 80,341 | 8,610,286 | 8,780,094 |
| heap-vec | 100,000 | near-keys-32 | 81,101 | 81,101 | 81,101–81,101 | 80,341 | 80,341 | 8,770,286 | 8,780,094 |
| heap-vec | 100,000 | same-key-32 | 81,101 | 81,101 | 81,101–81,101 | 80,341 | 80,341 | 8,770,286 | 8,780,094 |
| heap-vec | 100,000 | spread-keys-32 | 81,101 | 78,520 | 1,101–81,101 | 80,341 | 77,760 | 8,770,286 | 8,774,933 |
| native-hash | 100,000 | far-keys-32 | 95,491 | 95,471 | 95,443–95,671 | 85,593 | 85,594 | 8,795,466 | 8,808,879 |
| native-hash | 100,000 | near-keys-32 | 95,548 | 95,590 | 95,443–96,925 | 85,650 | 85,713 | 8,795,580 | 8,809,118 |
| native-hash | 100,000 | same-key-32 | 95,548 | 95,500 | 95,500–95,500 | 85,650 | 85,623 | 8,795,580 | 8,808,938 |
| native-hash | 100,000 | spread-keys-32 | 95,548 | 95,478 | 95,443–95,671 | 85,650 | 85,601 | 8,795,580 | 8,808,894 |
| native-map | 100,000 | far-keys-32 | 255,992 | 243,654 | 176,063–257,074 | 246,115 | 233,755 | 9,121,802 | 9,104,501 |
| native-map | 100,000 | near-keys-32 | 176,227 | 251,321 | 176,261–256,647 | 166,350 | 241,422 | 8,962,272 | 9,119,835 |
| native-map | 100,000 | same-key-32 | 176,227 | 176,238 | 176,238–176,238 | 166,350 | 166,339 | 8,962,272 | 8,969,670 |
| native-map | 100,000 | spread-keys-32 | 176,227 | 248,817 | 96,183–256,955 | 166,350 | 238,918 | 8,962,272 | 9,114,829 |
| native-vec | 100,000 | far-keys-32 | 95,253 | 95,303 | 95,303–95,303 | 85,424 | 85,404 | 8,802,108 | 8,814,146 |
| native-vec | 100,000 | near-keys-32 | 95,253 | 95,303 | 95,303–95,303 | 85,424 | 85,404 | 8,802,108 | 8,814,146 |
| native-vec | 100,000 | same-key-32 | 95,253 | 95,303 | 95,303–95,303 | 85,424 | 85,404 | 8,802,108 | 8,814,146 |
| native-vec | 100,000 | spread-keys-32 | 95,253 | 95,303 | 95,303–95,303 | 85,424 | 85,404 | 8,802,108 | 8,814,146 |
| stable-deque | 100,000 | far-keys-32 | 15,484 | 55,080 | 15,510–176,399 | 5,611 | 45,198 | 8,640,002 | 8,732,798 |
| stable-deque | 100,000 | near-keys-32 | 96,390 | 96,399 | 96,399–96,399 | 86,517 | 86,517 | 8,801,814 | 8,815,436 |
| stable-deque | 100,000 | same-key-32 | 96,390 | 96,399 | 96,399–96,399 | 86,517 | 86,517 | 8,801,814 | 8,815,436 |
| stable-deque | 100,000 | spread-keys-32 | 96,390 | 57,689 | 16,399–176,399 | 86,517 | 47,807 | 8,801,814 | 8,738,017 |
| stable-hash | 100,000 | far-keys-32 | 23,245 | 23,383 | 22,877–24,250 | 12,989 | 13,106 | 8,655,074 | 8,668,953 |
| stable-hash | 100,000 | near-keys-32 | 23,567 | 23,515 | 22,877–24,296 | 13,311 | 13,238 | 8,655,718 | 8,669,217 |
| stable-hash | 100,000 | same-key-32 | 23,567 | 23,567 | 23,567–23,567 | 13,311 | 13,290 | 8,655,718 | 8,669,322 |
| stable-hash | 100,000 | spread-keys-32 | 23,567 | 23,383 | 22,877–24,342 | 13,311 | 13,106 | 8,655,718 | 8,668,954 |
| stable-map | 100,000 | far-keys-32 | 111,351 | 31,001 | 30,830–31,102 | 101,105 | 20,979 | 8,834,360 | 8,687,263 |
| stable-map | 100,000 | near-keys-32 | 31,515 | 31,001 | 30,830–31,060 | 21,269 | 20,979 | 8,674,688 | 8,687,263 |
| stable-map | 100,000 | same-key-32 | 31,515 | 31,048 | 31,048–31,048 | 21,269 | 21,026 | 8,674,688 | 8,687,358 |
| stable-map | 100,000 | spread-keys-32 | 31,515 | 31,009 | 30,782–31,102 | 21,269 | 20,987 | 8,674,688 | 8,687,279 |

## Lifecycle qualification

All populated entries were checked individually through actual queries. Mutations followed by a trap restored contents and Store allocation counters, including native growth. Privileged query mutations were discarded and later updates remained usable. The opaque child lifetime fixture verified creation before attachment, a stable alias surviving primary detach, final retirement of native segments through bounded maintenance messages, and rejection of the stale transient handle. KEEP converted root V1 to V2 while preserving child handles, reset ordinary runtime heap controls, and accepted fresh writes. Reordering native Entity fields without migration was rejected as SchemaMismatch with old code/state preserved. A subsequent explicit child V1-to-V2 conversion changed all 256 native Entity values and retained the stable history map.

Artifacts, exact source hashes, counters before/after each sample and population steps are retained beside this report in `results.json` and the source manifests.
