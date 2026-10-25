# Native retained collection benchmark

IC performance_counter(0) update intervals, not cycles or elapsed host time. Body starts after Candid request decoding and includes root access/finalization. Native batch/scan hot intervals start inside an admitted reader/writer and exclude allocation preparation; native public single-point hot intervals include collection admission. Encoded controls time ordinary view calls. WarmGet performs an untimed first lookup pass before hot timing; the timed pass outcome is verified. Full body retains that warmup cost. Isolated samples restore a snapshot before each operation. Consecutive samples restore once before 32 separate update calls, with no intervening canister query, status, snapshot or lifecycle operation. PocketIC host cycle-balance inspection records observed canister cycle debit; this is not whole-call instructions. Client request bytes are cached; every response is freshly decoded and verified.

Shared u64 traces/checksums; std heap collections have different algorithms, allocator/layout, hashing and no persistence. Exact native core heap controls share the probe/slot algorithms; heap Hash growth recomputes hashes and heap Vec growth copies old rows, unlike the retained allocation wrappers. These are not identical allocator controls. Std Hash uses a different hash function. EncodedRetained controls are explicitly historical representation controls, not the intended new retained API.

Remaining capacity subtracts committed IC allocated memory from platform limits; this is not allocator free space or a promise all remaining bytes are allocatable. Population step sums are not one atomic message. Queries verify every populated entry; all timed reads are update calls.

PocketIC 16.0.0; V1 Wasm 1,369,057 bytes; V2 1,504,281 bytes.

## Committed population memory

| Collection | Entries | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|---:|---:|
| native-map | 100 | 481,611 | 18,153,472 | 1,376,256 | 94,720 |

## Instruction samples

Hot averages divide total hot instructions by operations; cold point operations are one per independently restored execution. Each body column remains a complete scoped interval.

| Collection | Entries | Operation | Avg body instructions | Avg hot instructions/op | Trial body min–max |
|---|---:|---|---:|---:|---:|

## Consecutive actor calls

Each sequence restores once, then performs 32 separate update calls. No canister query, status, snapshot, start or stop occurs between these calls. The repeated-key request is encoded once on the client; every reply is decoded and verified. Calls 2–32 averages exclude call 1. Instruction columns are endpoint body/hot intervals, not whole-call instructions. Cycle columns are observed canister cycle-balance debits via non-executing PocketIC host inspection, covering full update charging and any other charged debits. No cycle-to-instruction conversion is applied.

| Collection | Entries | Sequence | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 hot | Calls 2–32 avg hot | Call 1 cycles | Calls 2–32 avg cycles |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| native-map | 100 | same-key-32 | 176,022 | 176,019 | 176,019–176,019 | 86,465 | 86,465 | 8,910,780 | 8,920,668 |
| native-map | 100 | spread-keys-32 | 176,022 | 175,970 | 175,662–176,272 | 86,465 | 86,416 | 8,910,780 | 8,920,570 |

## Lifecycle qualification

All populated entries were checked individually through actual queries. Mutations followed by a trap restored contents and Store allocation counters, including native growth. Privileged query mutations were discarded and later updates remained usable. The opaque child lifetime fixture verified creation before attachment, a stable alias surviving primary detach, final retirement of native segments through bounded maintenance messages, and rejection of the stale transient handle. KEEP converted root V1 to V2 while preserving child handles, reset ordinary runtime heap controls, and accepted fresh writes. Reordering native Entity fields without migration was rejected as SchemaMismatch with old code/state preserved. A subsequent explicit child V1-to-V2 conversion changed all 256 native Entity values and retained the stable history map.

Artifacts, exact source hashes, counters before/after each sample and population steps are retained beside this report in `results.json` and the source manifests.
