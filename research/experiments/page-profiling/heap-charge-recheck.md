# Independent heap charging recheck, 2026-10-19

**Confirmed for the checked Linux IC/PocketIC path:** an actual one-byte access
to a cold heap region charges the entire aligned 64 KiB region: **80,000
instructions for access, plus 80,000 for its first actual write**. Repetition
avoids only these transition surcharges. Loads/stores, loops, allocation, copying
and API work still consume instructions. **Correction:** ordinary query API
executions ignore dirty tracking, but stateful/composite query executions and
their callbacks track writes.

This review followed committed source with `git show <commit>:<path>`, ignoring
the sibling checkout's modified working files. It independently checked the
configuration, constructor, fault handler, instruction counter, execution
boundaries and existing raw calibration. It did not build IC, rerun PocketIC or
measure a deployed canister. Exact source SHA256 groups and rechecked evidence
hashes are in [source-and-calibration-audit.json](recheck-heap/source-and-calibration-audit.json).

| Identity checked | Source comparison |
| --- | --- |
| PocketIC 16.0, `fc21803c3c3a8dd452b3b58b959751c41fecb89c` | Benchmark pin and actual calibration baseline. |
| [PocketIC 16.1 release](https://github.com/dfinity/pocketic/releases/tag/16.1.0), `e9e42a6dd74acb9049017863e944cd5799be5b2b` | Same tracker, page price, counter-debit closure and query-mode selection. |
| [IC 2026-10-16 release](https://github.com/dfinity/ic/releases/tag/release-2026-10-16_03-29-base), `661a9806c9eef7106475c396e6348fba63e74066` | Same transitions; reporting additionally caps consumed instructions at the remaining message budget. |
| Deployment observation pin, `4a0dbb9251df6da0b65ab7a4d35e9a9871f58510` | Same transitions and query selection; the existing dashboard observation is not certified deployment or performance proof. |
| Reviewed source, `ee8086a9773725fd1058832a9400297cf0990112` | Same transitions; same reporting cap as the release. This is a fixed source observation, not a claim about future HEAD. |

The tracker, conversions, OS-page definitions, embedder/subnet configuration,
Wasm executor and DTS implementation are individually byte-identical across all
five identities. The whole embedder and system API files are **not** all
byte-identical. Relevant sections were checked separately; the audit records
that distinction.

**Configuration and geometry.** Production
[setup](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replica/src/setup_ic_stack.rs#L192)
and [PocketIC](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/pocket_ic_server/src/pocket_ic.rs#L670)
construct `SubnetConfig::new`. Its application/system/verified-application
[scheduler configurations](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L141)
select 5,000 instructions per OS page. Execution setup
[passes that price](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/lib.rs#L327)
to [Hypervisor](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/hypervisor.rs#L358),
overriding the raw embedder's placeholder zero. The embedder directly constructs
[DeterministicMemoryTracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L835);
there is no runtime legacy-tracker selection here.

Linux's [OS page](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/sys/src/lib.rs#L12)
is 4 KiB. A [Wasm growth page](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/canister_state.rs#L719)
is 64 KiB. The tracker separately groups sixteen OS pages into one region using
[linear-memory-relative indexes](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/conversions.rs#L84).
Thus region `r` is Wasm offsets `[r*65536, (r+1)*65536)`, independent of an
allocator/subarena boundary. The shared 64 KiB size does not make growth a
touch: [host growth](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/host_memory.rs#L235)
changes the valid size; the tracker expands on a later
[fault](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/signal_handler.rs#L89).
Apple aarch64's source constant is 16 KiB, implying 20,000 per transition under
this same arithmetic; that is a portability observation, untested here. The
80,000 results below concern the checked Linux target.

**Heap truth table.** Amounts are additional page surcharges, assuming sufficient
budget and actual executed accesses. “Cold” means untouched anywhere earlier in
the same execution, including wrappers. Each row is local to the stated regions.

| Operation and prior region state | Added surcharge | Evidence |
| --- | ---: | --- |
| Read one byte in a cold region | 80,000 | Source; uninstrumented 16.0/16.1 calibration |
| Read it again, or another 4 KiB bucket within the region | 0 | Source; calibration |
| First write after any read in that region | 80,000 | Source; calibration |
| First write before any read | 160,000 | Source; calibration |
| Later read/write after that write | 0 | Source; repeated-write calibration; write-then-read source path |
| Store the existing value | Same first-write surcharge | Source; repeated committed fill/store entries retain the charge |
| Actual access spans a 4 KiB boundary within one cold 64 KiB region | Read 80,000; write 160,000 | Source; unaligned scalar calibration |
| Actual access spans two cold 64 KiB regions | Read 160,000; write 320,000 | Source; upstream cross-region test; calibration confirms incremental charge for the second region |
| Distinct cold source/destination regions, 4 KiB copy | 240,000 | Source accounting; calibration |
| Cold identical-address `memory.copy(a,a,4096)` | 80,000 observed | Exact-operation Linux 16.0 calibration; logical destination write did not produce a dirty fault |
| Cold overlapping copy to `a+1`, within one region | 160,000 observed | Exact-operation Linux 16.0 calibration |
| Zero-length bulk operation, or growth without touching bytes | 0 transition charge | Source; zero-length calibration; upstream grow-and-touch test |

The [charge functions](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L330)
multiply the sixteen-page region by the configured price. The
[fault branch](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L392)
maps a read-only region on first read and makes it writable on first write;
write-first records both transitions. No surcharge follows an already permitted
access. Dirty is write-touched, not changed-at-commit: later
[memcmp filtering](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L998)
narrows persisted heap deltas without refunding earlier counter debits.
Optimized self-copy is consequently a limit of a *logical* write-set model,
not evidence that ordinary unchanged stores escape charging.

**When the budget changes.** During fault handling, the tracker invokes its
[shared closure](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L608),
which saturating-subtracts from the live Wasm i64 instruction-counter global.
Both memory trackers share that counter. This is included in Counter0 through
[message/slice accounting](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L2079),
not a separate cycle fee to add to it.

The fault handler itself does **not** trap or yield when the result is negative.
Checks occur at [reentrant/dynamic metering points](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L1293)
and [charged host calls](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L174).
The upstream [heap test](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/tests/instrumentation.rs#L815)
explicitly permits a straight-line function to finish after page charges exceed
its initial counter. The executor already
[clamps remaining message instructions](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L686)
at the message limit. The newer release/reviewed source additionally
[caps slice-consumption reporting](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api.rs#L2127)
at the remaining message budget. That cap changes reporting of overshoot; it
does not undo executed work or change page transitions. A future budget-feedback
simulator needs actual safe yield/checkpoint behavior, not an invented trap at
each page touch.

The separate large-dirty-memory
[copy-slice allowance](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L804)
is added after the execution instruction balance was frozen. It must not be
folded into these first-touch fees or Counter0.

**Execution boundaries and queries.** Each
[process invocation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L628)
constructs a new instance and tracker with empty bitmaps and initial
[PROT_NONE mappings](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L460).
Existing persisted data is not permanently warm.

| Boundary | Tracking behavior |
| --- | --- |
| New update, self-call receiver, timer/heartbeat, reply/reject callback | New sets and fresh transition charges. |
| Cleanup after a trapping callback | Another explicit execution; fresh sets. Callback mutations roll back; cleanup can commit its own changes. |
| Ordinary function call, direct call to an exported function, future poll within the same entry | Same sets. Export name alone does not create a new execution. |
| DTS pause/resume | Same suspended worker, instance and sets; resetting at each slice would overcharge. |
| Aborted attempt followed by restart | New attempt and new sets. Committed in-canister totals cannot recover abandoned work. |
| Ordinary replicated/nonreplicated query API, inspect-message | First access, including first write, charges 80,000; dirty tracking is ignored, so no additional dirty surcharge. |
| Stateful/composite query API and composite reply/reject/cleanup | Dirty tracking enabled: ordinary access/write transitions apply. Interim state is retained within the query computation; final state never commits to replicated canister state. |

DTS's [wait/resume path](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/canister_sandbox/src/dts.rs#L325)
does not reconstruct the instance. Query selection is byte-identical across the
five pins: [pinned match](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L708),
[reviewed match](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api.rs#L711).
Classify by API execution rather than endpoint export: even an ordinary query
endpoint called inside a composite graph is dispatched
[Stateful](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/query_handler/query_context.rs#L865).
That becomes CompositeQuery and retains output state in the
[query-local clone](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/nonreplicated_query.rs#L72).
Upstream [sequential/parallel preservation tests](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/query_handler/tests.rs#L1062)
exercise that state behavior. Trapped execution produces
[no Wasm state changes](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L765),
while executed instructions remain accounted for.

**Evidence strength and model implications.** This review revalidated the
[original calibration receipt](calibration-review.json), its five referenced
file hashes, and all **22 exactly equal result objects** across 16.0/16.1
(11 cases, two separate updates each). It also independently checked the raw
[boundary](calibration-followup/boundary-results.json),
[high-address](calibration-followup/high-results.json) and
[copy](calibration-followup/copy-results.json) JSON: each case repeats across
two updates. Unchanged fill/store contents still incur first-write fees on the
second committed entry. These are uninstrumented body Counter0 intervals;
argument copy, optional destination prewarm and reply are outside them.

The upstream [differential charge tests](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/tests/wasmtime_embedder.rs#L3688)
compare page-price zero versus one to isolate transition counts, including
repeat access, read/write order, grow-and-touch and crossing 64 KiB. Those tests
were read, not executed in this recheck. DTS and composite-query *fee* claims
remain source-verified, not newly calibrated. The separate artifact calibration
checks callbacks/cleanup and rollback of profiler bytes, not exhaustive replica
fault telemetry. Stable helper exceptions are reviewed in
[stable-charge-recheck.md](stable-charge-recheck.md).

The current successful-replicated-execution simulator can retain its explicit
`80000*(A64+D64)` logical heap projection and separate diagnostic 4 KiB sets.
No new ordinary-instruction constants are justified. Queries remain outside its
scope. The formerly broad page README claim that all queries ignore dirty
tracking needs the API distinction above; the whitepaper's query exclusion can
state it explicitly. The existing simulator notes/trace contract already exclude
queries and failed attempts, so this finding requires no fee-model arithmetic
change. Preserve the self-copy limitation, target/config pins, complete-entry
measurements and independent failure accounting when interpreting any savings.
