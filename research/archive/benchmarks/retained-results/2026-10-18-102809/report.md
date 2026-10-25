# Native retained collection benchmark

IC performance_counter(0) update intervals, not cycles or elapsed host time. Body starts after Candid request decoding and includes root access/finalization. Native batch/scan hot intervals start inside an admitted reader/writer and exclude allocation preparation; native public single-point hot intervals include collection admission. Encoded controls time ordinary view calls. WarmGet performs an untimed first lookup pass before hot timing; the timed pass outcome is verified. Full body retains that warmup cost. Isolated samples restore a snapshot before each operation. Consecutive samples restore once before 32 separate update calls, with no intervening canister query, status, snapshot or lifecycle operation. PocketIC host cycle-balance inspection records observed canister cycle debit; this is not whole-call instructions. Client request bytes are cached; every response is freshly decoded and verified.

Shared u64 traces/checksums; std heap collections have different algorithms, allocator/layout, hashing and no persistence. Exact native core heap controls share the probe/slot algorithms; heap Hash growth recomputes hashes and heap Vec growth copies old rows, unlike the retained allocation wrappers. These are not identical allocator controls. Std Hash uses a different hash function. EncodedRetained controls are explicitly historical representation controls, not the intended new retained API.

Remaining capacity subtracts committed IC allocated memory from platform limits; this is not allocator free space or a promise all remaining bytes are allocatable. Population step sums are not one atomic message. Queries verify every populated entry; all timed reads are update calls.

PocketIC 16.0.0; V1 Wasm 1,369,057 bytes; V2 1,504,281 bytes.

## Committed population memory

| Collection | Entries | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | 176,521,777 | 18,153,472 | 1,376,256 | 29,184 |
| heap-native-map | 100,000 | 591,170,170 | 18,153,472 | 1,376,256 | 29,184 |
| native-map | 100,000 | 886,816,209 | 25,493,504 | 1,376,256 | 7,371,008 |
| stable-map | 100,000 | 3,747,163,334 | 18,153,472 | 7,667,712 | 7,087,616 |

## Instruction samples

Hot averages divide total hot instructions by operations; cold point operations are one per independently restored execution. Each body column remains a complete scoped interval.

| Collection | Entries | Operation | Avg body instructions | Avg hot instructions/op | Avg warmup instructions | Trial body min–max | Avg observed cycle debit |
|---|---:|---|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | far-keys-point-get-32 | 275,088 | 8,572.81 | 213 | 275,088–275,088 | 22,892,806 |
| heap-btree-map | 100,000 | get-1024 | 1,346,136 | 1,313.85 | 213 | 1,346,136–1,346,136 | 41,441,428 |
| heap-btree-map | 100,000 | get-first | 1,448 | 690.00 | 213 | 1,448–1,448 | 21,999,332 |
| heap-btree-map | 100,000 | get-last | 2,818 | 2,060.00 | 213 | 2,818–2,818 | 22,002,072 |
| heap-btree-map | 100,000 | get-middle | 81,988 | 81,230.00 | 213 | 81,988–81,988 | 22,160,412 |
| heap-btree-map | 100,000 | get-miss | 82,019 | 81,261.00 | 213 | 82,019–82,019 | 22,160,474 |
| heap-btree-map | 100,000 | insert-128 | 258,315 | 2,013.73 | 0 | 258,315–258,315 | 24,578,680 |
| heap-btree-map | 100,000 | insert-one | 162,117 | 161,560.00 | 0 | 162,117–162,117 | 22,321,992 |
| heap-btree-map | 100,000 | near-keys-point-get-32 | 111,926 | 3,474.00 | 213 | 111,926–111,926 | 22,726,482 |
| heap-btree-map | 100,000 | same-key-get-32 | 111,500 | 3,460.69 | 213 | 111,500–111,500 | 22,727,266 |
| heap-btree-map | 100,000 | same-key-point-get-32 | 111,500 | 3,460.69 | 213 | 111,500–111,500 | 22,725,630 |
| heap-btree-map | 100,000 | scan | 7,551,305 | 75.51 | 0 | 7,551,305–7,551,305 | 36,922,002 |
| heap-btree-map | 100,000 | warm-far-keys-32 | 308,654 | 1,072.81 | 273,779 | 308,654–308,654 | 22,960,842 |
| heap-btree-map | 100,000 | warm-get-16384 | 19,011,603 | 1,079.23 | 1,328,955 | 19,011,603–19,011,603 | 76,771,630 |
| heap-btree-map | 100,000 | warm-same-key-1 | 82,950 | 1,230.00 | 81,175 | 82,950–82,950 | 22,163,232 |
| heap-btree-map | 100,000 | warm-same-key-32 | 141,478 | 960.69 | 110,191 | 141,478–141,478 | 22,786,490 |
| heap-native-map | 100,000 | far-keys-point-get-32 | 3,240,950 | 101,246.66 | 222 | 3,240,950–3,240,950 | 15,606,150 |
| heap-native-map | 100,000 | get-1024 | 5,005,754 | 4,887.40 | 222 | 5,005,754–5,005,754 | 35,543,850 |
| heap-native-map | 100,000 | get-first | 242,040 | 240,983.00 | 222 | 242,040–242,040 | 9,101,024 |
| heap-native-map | 100,000 | get-last | 323,111 | 322,054.00 | 222 | 323,111–323,111 | 9,263,166 |
| heap-native-map | 100,000 | get-middle | 162,254 | 161,197.00 | 222 | 162,254–162,254 | 8,941,452 |
| heap-native-map | 100,000 | get-miss | 242,400 | 241,343.00 | 222 | 242,400–242,400 | 9,101,744 |
| heap-native-map | 100,000 | insert-128 | 1,005,119 | 7,843.70 | 0 | 1,005,119–1,005,119 | 13,011,726 |
| heap-native-map | 100,000 | insert-one | 323,245 | 322,120.00 | 0 | 323,245–323,245 | 9,264,956 |
| heap-native-map | 100,000 | near-keys-point-get-32 | 438,881 | 13,682.00 | 222 | 438,881–438,881 | 10,002,012 |
| heap-native-map | 100,000 | same-key-get-32 | 190,712 | 5,926.72 | 222 | 190,712–190,712 | 9,507,198 |
| heap-native-map | 100,000 | same-key-point-get-32 | 190,712 | 5,926.72 | 222 | 190,712–190,712 | 9,505,674 |
| heap-native-map | 100,000 | scan | 10,390,654 | 103.90 | 0 | 10,390,654–10,390,654 | 29,380,806 |
| heap-native-map | 100,000 | warm-far-keys-32 | 3,281,205 | 1,246.66 | 3,240,477 | 3,281,205–3,281,205 | 15,687,624 |
| heap-native-map | 100,000 | warm-get-16384 | 24,936,471 | 1,215.28 | 5,024,489 | 24,936,471–24,936,471 | 75,404,466 |
| heap-native-map | 100,000 | warm-same-key-1 | 163,212 | 1,197.00 | 161,180 | 163,212–163,212 | 8,944,364 |
| heap-native-map | 100,000 | warm-same-key-32 | 220,841 | 926.72 | 190,351 | 220,841–220,841 | 9,566,896 |
| native-map | 100,000 | far-keys-point-get-32 | 4,195,441 | 128,308.69 | 200 | 4,195,441–4,195,441 | 17,523,780 |
| native-map | 100,000 | get-1024 | 7,489,781 | 7,221.34 | 215 | 7,489,781–7,489,781 | 40,137,092 |
| native-map | 100,000 | get-first | 336,180 | 246,626.00 | 200 | 336,180–336,180 | 9,300,118 |
| native-map | 100,000 | get-last | 417,251 | 327,697.00 | 200 | 417,251–417,251 | 9,462,260 |
| native-map | 100,000 | get-middle | 256,398 | 166,844.00 | 200 | 256,398–256,398 | 9,140,554 |
| native-map | 100,000 | get-miss | 336,538 | 246,984.00 | 200 | 336,538–336,538 | 9,300,834 |
| native-map | 100,000 | insert-128 | 1,181,014 | 7,843.95 | 0 | 1,181,014–1,181,014 | 13,051,960 |
| native-map | 100,000 | insert-one | 499,147 | 413,602.00 | 0 | 499,147–499,147 | 9,627,308 |
| native-map | 100,000 | near-keys-point-get-32 | 593,368 | 15,743.91 | 200 | 593,368–593,368 | 10,319,634 |
| native-map | 100,000 | same-key-get-32 | 284,552 | 5,918.91 | 215 | 284,552–284,552 | 9,703,526 |
| native-map | 100,000 | same-key-point-get-32 | 345,315 | 7,992.25 | 200 | 345,315–345,315 | 9,823,528 |
| native-map | 100,000 | scan | 12,804,740 | 127.10 | 0 | 12,804,740–12,804,740 | 34,217,916 |
| native-map | 100,000 | warm-far-keys-32 | 4,174,989 | 1,237.09 | 4,040,470 | 4,174,989–4,174,989 | 17,483,832 |
| native-map | 100,000 | warm-get-16384 | 27,269,718 | 1,205.46 | 7,424,482 | 27,269,718–27,269,718 | 79,696,060 |
| native-map | 100,000 | warm-same-key-1 | 257,291 | 1,195.00 | 161,173 | 257,291–257,291 | 9,143,190 |
| native-map | 100,000 | warm-same-key-32 | 314,681 | 918.91 | 190,344 | 314,681–314,681 | 9,763,216 |
| stable-map | 100,000 | far-keys-point-get-32 | 908,057 | 25,574.06 | 220 | 908,057–908,057 | 10,946,280 |
| stable-map | 100,000 | get-1024 | 22,031,379 | 21,427.19 | 220 | 22,031,379–22,031,379 | 69,217,556 |
| stable-map | 100,000 | get-first | 190,913 | 100,991.00 | 220 | 190,913–190,913 | 9,006,852 |
| stable-map | 100,000 | get-last | 110,988 | 21,066.00 | 220 | 110,988–110,988 | 8,847,002 |
| stable-map | 100,000 | get-middle | 111,077 | 21,155.00 | 220 | 111,077–111,077 | 8,847,180 |
| stable-map | 100,000 | get-miss | 110,518 | 20,596.00 | 220 | 110,518–110,518 | 8,846,062 |
| stable-map | 100,000 | insert-128 | 5,292,007 | 40,635.84 | 0 | 5,292,007–5,292,007 | 21,271,214 |
| stable-map | 100,000 | insert-one | 523,119 | 432,479.00 | 0 | 523,119–523,119 | 9,672,520 |
| stable-map | 100,000 | near-keys-point-get-32 | 988,222 | 28,079.22 | 220 | 988,222–988,222 | 11,106,610 |
| stable-map | 100,000 | same-key-get-32 | 829,688 | 23,125.19 | 220 | 829,688–829,688 | 10,791,066 |
| stable-map | 100,000 | same-key-point-get-32 | 829,693 | 23,125.19 | 220 | 829,693–829,693 | 10,789,552 |
| stable-map | 100,000 | scan | 100,172,045 | 1,000.82 | 0 | 100,172,045–100,172,045 | 208,949,794 |
| stable-map | 100,000 | warm-far-keys-32 | 5,797,853 | 152,831.88 | 817,771 | 5,797,853–5,797,853 | 20,726,828 |
| stable-map | 100,000 | warm-get-16384 | 232,145,089 | 12,825.40 | 21,923,980 | 232,145,089–232,145,089 | 489,444,070 |
| stable-map | 100,000 | warm-same-key-1 | 443,942 | 333,162.00 | 21,083 | 443,942–443,942 | 9,513,760 |
| stable-map | 100,000 | warm-same-key-32 | 1,241,125 | 12,883.00 | 739,407 | 1,241,125–1,241,125 | 11,613,372 |

## Consecutive actor calls

Each sequence restores once, then performs 32 separate update calls. No canister query, status, snapshot, start or stop occurs between these calls. The repeated-key request is encoded once on the client; every reply is decoded and verified. Calls 2–32 averages exclude call 1. Instruction columns are endpoint body/hot intervals, not whole-call instructions. Cycle columns are observed canister cycle-balance debits via non-executing PocketIC host inspection, covering full update charging and any other charged debits. No cycle-to-instruction conversion is applied.

| Collection | Entries | Sequence | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 hot | Calls 2–32 avg hot | Call 1 cycles | Calls 2–32 avg cycles |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | far-keys-32 | 1,448 | 15,024 | 1,693–82,253 | 690 | 14,266 | 21,999,332 | 22,016,162 |
| heap-btree-map | 100,000 | near-keys-32 | 81,988 | 9,744 | 1,787–82,093 | 81,230 | 8,986 | 22,160,412 | 22,015,923 |
| heap-btree-map | 100,000 | same-key-32 | 81,988 | 81,988 | 81,988–81,988 | 81,230 | 81,230 | 22,160,412 | 22,160,412 |
| heap-btree-map | 100,000 | spread-keys-32 | 81,988 | 17,596 | 1,787–82,178 | 81,230 | 16,838 | 22,160,412 | 22,016,144 |
| heap-native-map | 100,000 | far-keys-32 | 242,040 | 348,398 | 242,385–402,785 | 240,983 | 347,341 | 9,101,024 | 9,313,739 |
| heap-native-map | 100,000 | near-keys-32 | 162,254 | 237,356 | 162,277–242,684 | 161,197 | 236,299 | 8,941,452 | 9,091,656 |
| heap-native-map | 100,000 | same-key-32 | 162,254 | 162,254 | 162,254–162,254 | 161,197 | 161,197 | 8,941,452 | 8,941,452 |
| heap-native-map | 100,000 | spread-keys-32 | 162,254 | 356,143 | 242,178–402,808 | 161,197 | 355,086 | 8,941,452 | 9,329,230 |
| native-map | 100,000 | far-keys-32 | 336,180 | 447,699 | 336,787–496,985 | 246,626 | 358,145 | 9,300,118 | 9,523,157 |
| native-map | 100,000 | near-keys-32 | 256,398 | 331,496 | 256,421–336,824 | 166,844 | 241,942 | 9,140,554 | 9,290,751 |
| native-map | 100,000 | same-key-32 | 256,398 | 256,398 | 256,398–256,398 | 166,844 | 166,844 | 9,140,554 | 9,140,554 |
| native-map | 100,000 | spread-keys-32 | 256,398 | 460,606 | 336,326–497,132 | 166,844 | 371,052 | 9,140,554 | 9,548,969 |
| stable-map | 100,000 | far-keys-32 | 190,913 | 111,030 | 110,859–111,131 | 100,991 | 21,108 | 9,006,852 | 8,847,085 |
| stable-map | 100,000 | near-keys-32 | 111,077 | 111,030 | 110,859–111,089 | 21,155 | 21,108 | 8,847,180 | 8,847,085 |
| stable-map | 100,000 | same-key-32 | 111,077 | 111,077 | 111,077–111,077 | 21,155 | 21,155 | 8,847,180 | 8,847,180 |
| stable-map | 100,000 | spread-keys-32 | 111,077 | 111,038 | 110,811–111,131 | 21,155 | 21,116 | 8,847,180 | 8,847,101 |

## Lifecycle qualification

All populated entries were checked individually through actual queries. Mutations followed by a trap restored contents and Store allocation counters, including native growth. Privileged query mutations were discarded and later updates remained usable. The opaque child lifetime fixture verified creation before attachment, a stable alias surviving primary detach, final retirement of native segments through bounded maintenance messages, and rejection of the stale transient handle. KEEP converted root V1 to V2 while preserving child handles, reset ordinary runtime heap controls, and accepted fresh writes. Reordering native Entity fields without migration was rejected as SchemaMismatch with old code/state preserved. A subsequent explicit child V1-to-V2 conversion changed all 256 native Entity values and retained the stable history map.

Artifacts, exact source hashes, counters before/after each sample and population steps are retained beside this report in `results.json` and the source manifests.
