# IC instruction accounting, 2026-10-18

The previously reported approximately 22 million heap **whole-call cycles were a price measurement, not 22 million instructions**. The real metered execution behind that price consumes execution budgets. In particular, IC memory tracking charges consume instructions as well as affecting the resulting cycle bill. Existing cycle debits alone do not establish the exact instruction total.

This is a read-only implementation audit. Local source is `/srv/shared/ic`, HEAD `60344996b38c27481445fb45b8f4372cb2673768`. That checkout helps locate the implementation, but differs from the measured PocketIC 16 server. All remote anchors below are pinned to its IC revision `fc21803c3c3a8dd452b3b58b959751c41fecb89c`. No IC, SDK, or benchmark source was changed or built for this audit.

## One execution counter, several consumers

| Stage | Pinned source | What it establishes |
| --- | --- | --- |
| Static Wasm metering | [instruction costs](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L165), [injection](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L1148) | Weighted instruction costs are accumulated for basic blocks and subtracted from the instruction global. This is a cost model, not a CPU instruction count. |
| Dynamic Wasm operations | [dynamic injection](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L1226) | Bulk operations additionally decrement the counter according to the runtime operand. |
| System API | [linker charging](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L104) | System-call overhead and applicable byte charges subtract instructions from the same global; exhaustion invokes the instruction-limit handler. |
| Memory tracking | [access/dirty charges](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L305), [counter closure](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L563) | First access and first dirtying subtract the configured page overhead from that instruction global. These are not merely cycle-accounting surcharges. |
| Canister counter | [linker reads global](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L185), [message calculation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L1974), [counter0](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L3266) | `performance_counter(0)` returns instructions used in this execution: prior DTS slices plus the current slice's consumed counter. |
| Completed execution | [Wasm executor](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L634) | The executor initializes the slice counter, runs the method, reads it, and calculates both slice consumption and remaining message instructions. |
| Scheduler round | [ordinary update path](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/call_or_task.rs#L192), [round deduction](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/common.rs#L590) | Paused and completed slices deduct their executed instructions from the scheduler's round allowance. |

DTS therefore does not make earlier slices disappear: its [state tracks cumulative consumption and remaining allowance](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/canister_sandbox/src/dts.rs#L95); exhaustion either pauses or returns an instruction-limit error. Counter0's prior-slice sum is [updated on resumption](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L3308). A later asynchronous callback is a separate execution; counter1 additionally provides call-context accounting. The measured endpoints here are synchronous.

## Round accounting includes additional work

The scheduler additionally deducts [per-executed-slice overhead](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler.rs#L1615), [per-canister preparation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler.rs#L1657), and [iteration finalization](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler.rs#L522). These do not appear in a canister's counter0. Defaults and their scope are explicit in [subnet configuration](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L192). A special dirty-page-copy slice can also add a [round-only copy allowance](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L751).

The round limit is per execution thread; parallel results reduce the shared remaining allowance by the [maximum consumption of a thread](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler.rs#L655). Thus a canister counter is useful for execution throughput, but is not a complete subnet/block ledger or a wall-clock measurement.

## Cycles are a separate conversion

The [cycle manager](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/cycles_account_manager/src/cycles_account_manager.rs#L1053) converts executed instructions to cycles and adds a fixed execution fee. The pinned application configuration has a 5,000,000-cycle execution fee, a 1,200,000-cycle ingress fee and 2,000 cycles per serialized ingress byte; its variable rate is 1 cycle/instruction for Wasm32 and 2 for Wasm64 before subnet scaling. [Configuration](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L424).

The serialized size is the entire [signed ingress encoding](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/cycles_account_manager/src/cycles_account_manager.rs#L553), not just Candid argument bytes. Fixed fees are not added to the instruction counter or instruction limit. Wasm64's cycle conversion does not double its already metered instruction count; the static instruction cost model can separately distinguish the targets. Exact inversion of an observed balance delta requires the actual envelope, subnet scaling and all other applicable charges.

## What the benchmark establishes and what the observer must add

Existing normal body counts omit argument decoding, executor setup, reply encoding and teardown. Earlier [entry profiling](2026-10-18-retained-entry-profiling.md) directly measured approximately 7.50 million instructions before the std heap lookup and approximately 7.68 million through its final marker in a prior fixture. This proves substantial real metered prefix work existed there. It does not establish the exact total or allocation/decoder/memory-charge split for the current four-way fixture.

The deterministic fault handler maps and charges the accessed region; it does not establish that the entire heap was loaded or copied before the timer. Prefix work can touch regions also used by the later lookup. Neither physical RAM residency nor work proportional to the complete heap follows from these measurements.

The [normal empty-method experiment](../../archive/benchmarks/reports/bench-2026-10-18-140200-heap-noop.md) now checks this distinction directly. With a single fully initialized live Rust allocation of 1 MiB, 100 MiB, 500 MiB or 2 GiB, every empty generated endpoint consumed 330,071 instructions with the default allocator and 493,823 with the enlarged Arena diagnostic. Single calls and all-call means over 32 consecutive updates agreed in three trials. This rules out an inevitable payload-size-driven empty-call charge for those allocation patterns. It does not explain the earlier map fixture's larger, population-dependent wrapper counts; that fixture has different allocation history and request handling. The diagnostic does not enlarge the production SDK's transient heap.

The fixture-only outer export shim calls the unchanged generated synchronous endpoint, then reads absolute counter0 and saves last/sum/count in Wasm globals. That observes decoding, application, reply and destructor/context teardown together. The runner reads aggregates only after the entire consecutive-call sequence. Mutable globals are [automatically exported for persistence](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L848); explicit unique exports are also suitable.

Call the result a metered wrapper total including the observer. Static block costs are prepaid, so the read can include a small observer-block tail; it is not an exact uninstrumented total. It excludes scheduler-only overhead. Do not subtract a no-op from it: a state-dependent no-op is neither a fixed base nor a guaranteed lower bound for another endpoint.

## Observed complete-wrapper instructions

The [2026-10-18 13:36:50 campaign](../../archive/benchmarks/reports/bench-2026-10-18-133650-whole-instructions.md) passed all 15 cohorts. At 100,000 committed entries, the mean over all 32 separate far-key updates was:

| Control | Metered wrapper instructions per update |
| --- | ---: |
| RSX retained Map | 1,154,697.6875 |
| RSX stable Map | 946,334.1875 |
| RSX ordinary heap BTreeMap | 7,613,361 |
| Upstream stable BTreeMap | 1,195,994.28125 |
| Upstream ordinary heap BTreeMap, supplemental | 4,658,656.78125 |

Three trials agreed exactly. The isolated single insert measured 1,415,382 retained versus 7,512,868 RSX heap wrapper instructions, although their unchanged body intervals were 506,636 and 82,084. These are direct instruction-counter observations, not converted prices. They describe this generic Candid `Request` fixture and populated runtime state; they do not establish that retained B-tree insertion itself takes fewer instructions than standard B-tree insertion or that every simple scalar API has this transport cost.

Independent review recomputed 960 observer intervals covering 765 isolated updates, 5,760 consecutive updates and 545 population updates. All 6,525 isolated/consecutive body, hot, warmup and outcome records, plus every population step, matched the original four-way campaign exactly. The 308 source inventories agreed before, after build and after run; all four instrumented binary hashes and all 15 cohort identities matched their receipts. The observer verified unchanged original function bodies and import/data/memory/table/custom sections. Isolated/consecutive counts were exactly 1 or 32; population counts matched committed chunks. Each interval had exactly one separate no-op, and no observer query occurred inside a 32-call sequence. [Raw evidence](../2026-10-18-whole-instructions/final-2026-10-18-133650).
