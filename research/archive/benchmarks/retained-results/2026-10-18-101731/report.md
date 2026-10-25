# Native retained collection benchmark

IC performance_counter(0) update intervals, not cycles or elapsed host time. Body starts after Candid request decoding and includes root access/finalization. Native batch/scan hot intervals start inside an admitted reader/writer and exclude allocation preparation; native public single-point hot intervals include collection admission. Encoded controls time ordinary view calls. WarmGet performs an untimed first lookup pass before hot timing; the timed pass outcome is verified. Full body retains that warmup cost. Isolated samples restore a snapshot before each operation. Consecutive samples restore once before 32 separate update calls, with no intervening canister query, status, snapshot or lifecycle operation. PocketIC host cycle-balance inspection records observed canister cycle debit; this is not whole-call instructions. Client request bytes are cached; every response is freshly decoded and verified.

Shared u64 traces/checksums; std heap collections have different algorithms, allocator/layout, hashing and no persistence. Exact native core heap controls share the probe/slot algorithms; heap Hash growth recomputes hashes and heap Vec growth copies old rows, unlike the retained allocation wrappers. These are not identical allocator controls. Std Hash uses a different hash function. EncodedRetained controls are explicitly historical representation controls, not the intended new retained API.

Remaining capacity subtracts committed IC allocated memory from platform limits; this is not allocator free space or a promise all remaining bytes are allocatable. Population step sums are not one atomic message. Queries verify every populated entry; all timed reads are update calls.

PocketIC 16.0.0; V1 Wasm 1,369,057 bytes; V2 1,504,281 bytes.

## Committed population memory

| Collection | Entries | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | 176,521,777 | 18,153,472 | 1,376,256 | 29,184 |
| native-map | 100,000 | 886,816,209 | 25,493,504 | 1,376,256 | 7,371,008 |
| stable-map | 100,000 | 3,747,163,334 | 18,153,472 | 7,667,712 | 7,087,616 |

## Instruction samples

Hot averages divide total hot instructions by operations; cold point operations are one per independently restored execution. Each body column remains a complete scoped interval.

| Collection | Entries | Operation | Avg body instructions | Avg hot instructions/op | Trial body min–max |
|---|---:|---|---:|---:|---:|
| heap-btree-map | 100,000 | get-1024 | 1,346,136 | 1,313.85 | 1,346,136–1,346,136 |
| heap-btree-map | 100,000 | get-first | 1,448 | 690.00 | 1,448–1,448 |
| heap-btree-map | 100,000 | get-last | 2,818 | 2,060.00 | 2,818–2,818 |
| heap-btree-map | 100,000 | get-middle | 81,988 | 81,230.00 | 81,988–81,988 |
| heap-btree-map | 100,000 | get-miss | 82,019 | 81,261.00 | 82,019–82,019 |
| heap-btree-map | 100,000 | insert-128 | 258,315 | 2,013.73 | 258,315–258,315 |
| heap-btree-map | 100,000 | insert-one | 162,117 | 161,560.00 | 162,117–162,117 |
| heap-btree-map | 100,000 | same-key-get-32 | 111,500 | 3,460.69 | 111,500–111,500 |
| heap-btree-map | 100,000 | same-key-point-get-32 | 111,500 | 3,460.69 | 111,500–111,500 |
| heap-btree-map | 100,000 | scan | 7,551,305 | 75.51 | 7,551,305–7,551,305 |
| heap-btree-map | 100,000 | warm-get-16384 | 19,011,603 | 1,079.23 | 19,011,603–19,011,603 |
| native-map | 100,000 | get-1024 | 7,489,781 | 7,221.34 | 7,489,781–7,489,781 |
| native-map | 100,000 | get-first | 336,180 | 246,626.00 | 336,180–336,180 |
| native-map | 100,000 | get-last | 417,251 | 327,697.00 | 417,251–417,251 |
| native-map | 100,000 | get-middle | 256,398 | 166,844.00 | 256,398–256,398 |
| native-map | 100,000 | get-miss | 336,538 | 246,984.00 | 336,538–336,538 |
| native-map | 100,000 | insert-128 | 1,181,014 | 7,843.95 | 1,181,014–1,181,014 |
| native-map | 100,000 | insert-one | 499,147 | 413,602.00 | 499,147–499,147 |
| native-map | 100,000 | same-key-get-32 | 284,552 | 5,918.91 | 284,552–284,552 |
| native-map | 100,000 | same-key-point-get-32 | 345,315 | 7,992.25 | 345,315–345,315 |
| native-map | 100,000 | scan | 12,804,740 | 127.10 | 12,804,740–12,804,740 |
| native-map | 100,000 | warm-get-16384 | 27,269,718 | 1,205.46 | 27,269,718–27,269,718 |
| stable-map | 100,000 | get-1024 | 22,031,379 | 21,427.19 | 22,031,379–22,031,379 |
| stable-map | 100,000 | get-first | 190,913 | 100,991.00 | 190,913–190,913 |
| stable-map | 100,000 | get-last | 110,988 | 21,066.00 | 110,988–110,988 |
| stable-map | 100,000 | get-middle | 111,077 | 21,155.00 | 111,077–111,077 |
| stable-map | 100,000 | get-miss | 110,518 | 20,596.00 | 110,518–110,518 |
| stable-map | 100,000 | insert-128 | 5,292,007 | 40,635.84 | 5,292,007–5,292,007 |
| stable-map | 100,000 | insert-one | 523,119 | 432,479.00 | 523,119–523,119 |
| stable-map | 100,000 | same-key-get-32 | 829,688 | 23,125.19 | 829,688–829,688 |
| stable-map | 100,000 | same-key-point-get-32 | 829,693 | 23,125.19 | 829,693–829,693 |
| stable-map | 100,000 | scan | 100,172,045 | 1,000.82 | 100,172,045–100,172,045 |
| stable-map | 100,000 | warm-get-16384 | 232,145,089 | 12,825.40 | 232,145,089–232,145,089 |

## Consecutive actor calls

Each sequence restores once, then performs 32 separate update calls. No canister query, status, snapshot, start or stop occurs between these calls. The repeated-key request is encoded once on the client; every reply is decoded and verified. Calls 2–32 averages exclude call 1. Instruction columns are endpoint body/hot intervals, not whole-call instructions. Cycle columns are observed canister cycle-balance debits via non-executing PocketIC host inspection, covering full update charging and any other charged debits. No cycle-to-instruction conversion is applied.

| Collection | Entries | Sequence | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 hot | Calls 2–32 avg hot | Call 1 cycles | Calls 2–32 avg cycles |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| heap-btree-map | 100,000 | same-key-32 | 81,988 | 81,988 | 81,988–81,988 | 81,230 | 81,230 | 22,160,412 | 22,160,412 |
| heap-btree-map | 100,000 | spread-keys-32 | 81,988 | 17,596 | 1,787–82,178 | 81,230 | 16,838 | 22,160,412 | 22,016,144 |
| native-map | 100,000 | same-key-32 | 256,398 | 256,398 | 256,398–256,398 | 166,844 | 166,844 | 9,140,554 | 9,140,554 |
| native-map | 100,000 | spread-keys-32 | 256,398 | 460,606 | 336,326–497,132 | 166,844 | 371,052 | 9,140,554 | 9,548,969 |
| stable-map | 100,000 | same-key-32 | 111,077 | 111,077 | 111,077–111,077 | 21,155 | 21,155 | 8,847,180 | 8,847,180 |
| stable-map | 100,000 | spread-keys-32 | 111,077 | 111,038 | 110,811–111,131 | 21,155 | 21,116 | 8,847,180 | 8,847,101 |

## Lifecycle qualification

All populated entries were checked individually through actual queries. Mutations followed by a trap restored contents and Store allocation counters, including native growth. Privileged query mutations were discarded and later updates remained usable. The opaque child lifetime fixture verified creation before attachment, a stable alias surviving primary detach, final retirement of native segments through bounded maintenance messages, and rejection of the stale transient handle. KEEP converted root V1 to V2 while preserving child handles, reset ordinary runtime heap controls, and accepted fresh writes. Reordering native Entity fields without migration was rejected as SchemaMismatch with old code/state preserved. A subsequent explicit child V1-to-V2 conversion changed all 256 native Entity values and retained the stable history map.

Artifacts, exact source hashes, counters before/after each sample and population steps are retained beside this report in `results.json` and the source manifests.
