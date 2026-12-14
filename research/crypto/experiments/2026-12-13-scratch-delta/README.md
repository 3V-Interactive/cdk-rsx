# Committed memory delta, checkpoint retries and skipped rounds

13 December 2026 · Local PocketIC accounting and IC source review

**A write can leave a canister ineligible for a later round even when the
scheduler has instructions left.** In this test, restoring a 192 MiB heap
range within the update cost 201,326,695 extra instructions. It saved
201,326,592 bytes of committed delta and let the next update finish one
round earlier. This tests the scheduler under deliberate pressure. A crypto
workload needs its own matched measurements before choosing cleanup.

## Controlled observations

The [limit probe](../../../../benches/crypto/fixtures/delta-limit.wat)
starts on a fresh canister with a zeroed 192 MiB heap in each mode. Both
updates fill that range with ones. One immediately restores the initial
bytes. A second, empty update follows each first update.

| Whole update | Guest instructions | Included page charges | Committed heap bytes | Round instructions left | Next update finished |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fill in round 5 | 692,847,207 | 491,520,000 | 201,326,592 | 1,297,140,794 | Round 7 |
| Fill and restore in round 5 | 894,173,902 | 491,520,000 | 0 | 1,095,814,099 | Round 6 |

Stable delta was zero in both cases. Both changed the same 3,072 Wasm
regions during execution. Restoring them cost about **1,024 instructions
per KiB saved**. The first run ended round 5 with
`iteration_heap_delta_limit`. Round 6 had no eligible canister and completed
zero messages. In the restore run round 6 completed the follow-up. The
canister credit rule below explains the difference. A control on fresh
instances with the system profiler disabled and canister tracing retained
matched the instructions, page charges and execution rounds. This is one
paired case per observer mode. There is no estimate of production throughput
or elapsed seconds, and the test never filled a subnet checkpoint budget.

The [checkpoint and callback probe](../../../../benches/crypto/fixtures/delta-checkpoint.wat)
checks three other cases.

* An update filled one 64 KiB heap region and restored it. The region was
  marked dirty. The scheduler and both OS-page counters reported zero delta.
* A long update started in checkpoint round 500. The first attempt consumed
  2,000,034,928 round instructions and was discarded. Its retry spanned rounds
  501 and 502, consuming 2,954,571,318 instructions. The three scheduler slices
  reported 0, 0 and 12,288 bytes. The retry changed two 4 KiB heap pages and
  wrote and restored one stable page. Only the successful Wasm event supplied
  the split. Both attempts emitted a finish event with the same call context.
* An ingress called the canister itself, then its reply callback restored
  a byte changed by the ingress. The scheduler recorded 8,192 bytes for the
  ingress, 4,096 for the request and 4,096 for the callback. These were three
  completed messages. The isolated-update helper rejected the combined window.

## Capture and assignment

The [capture helper](../../../../benches/crypto/delta-capture.mjs) wraps
one `traceCall` with `expectedCalls: 1` on an otherwise idle, privately owned
server. System hooks observe the process, so an instance selector alone
cannot isolate work. Start and stop sit outside the timed invocation. The
observer can still affect wall time. The helper queries full scheduler
rounds and the Wasm event stream after stopping. It writes the two views,
run and canister identities and the canister trace hash to
`system-profile.json.gz` beside `trace.json.gz`, then releases its own run.

Use `turn = execution(measured, method)` and
`committedDelta(measured, turn)` from the
[accounting module](../../../../benches/crypto/profile.mjs). The trace
dictionary maps the local logical execution ID to the ingress message
identity used by the scheduler. The helper matches canister, subnet, round,
method, physical attempt slice order, round instructions and exactly one
completion. The pass-local slice index restarts at zero in a later round.
The helper sums the committed attempt's leaf `heap_delta_bytes` once.
Parent totals validate coverage. Pauses and discarded slices must contribute
zero. Whole-message instructions on the final slice already cover earlier
slices. Physical and discarded costs stay in `turn.executionAccounting`.

`bytes` is the scheduler's combined heap and stable delta. The optional
`heapBytes` and `stableBytes` come from the matched successful
`ic.execution.wasm` event `attempt_finished`. Their sum must equal the
scheduler delta after multiplying each dirty OS-page count by 4,096.
If either counter or reliable event coverage is missing, the split stays
null and `crossChecked` is false. Dedicated complete scheduler snapshots
can still establish a total. A mismatched sum, ambiguous identity, omitted
slices, dropped rounds or a partial scheduler page yields
`available: false`, null measurements and a reason. A measured zero is
distinct from missing data. No 64 KiB range count is converted to bytes.

## What the IC source accounts for

The source review used committed files at IC revision
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The profiler hook review used
`patches/ic/0002-replica-runtime-hooks.patch`,
`overlay/rs/execution_environment/src/scheduler/round_profile.rs` and
`profiler/system/src/rounds.rs` at profiler revision
`8af7d761dbcec25956bd4671db5e410ed6ed7f95`. These source identities explain
the behavior. Neither establishes the build provenance of the executable
measured below.

On Linux, `rs/memory_tracker/src/deterministic.rs` first tracks a heap
write by Wasm region. Its `validate_dirty_page` compares each candidate OS
page with the starting page map. In `rs/embedders/src/wasmtime_embedder.rs`
the heap path filters candidates through that comparison. Stable memory's
`stable_dirty_pages_from_bytemap` includes pages marked written even when
their contents were restored. `InstanceStats::dirty_pages` in
`rs/interfaces/src/execution_environment.rs` adds the two page counts.
For a successful ordinary update, `rs/execution_environment/src/execution/call_or_task.rs`
multiplies that count by the OS page size. The paused branch in
`execution_environment.rs` returns zero. Each commit contributes again if
a later call changes the same page. This is a logical charge, independent
of physical writeback, resident memory and final checkpoint file size.

Three scheduler decisions have different scopes. Values below were also
present in this run's application-subnet configuration.

1. **Canister eligibility.** The worker adds committed bytes to the
   canister debit when rate limiting is enabled. In
   `rs/execution_environment/src/scheduler/round_schedule.rs` a debit at
   least the 75 MiB limit excludes the canister from scheduling. The credit
   step subtracts 75 MiB, saturating at zero. After committing 192 MiB the
   debit falls to 117 MiB at round end, then to 42 MiB after the skipped
   round. Neither ordinary zeroing in a later call nor a checkpoint refunds
   this debit.
2. **Work within one round.** In `rs/execution_environment/src/scheduler.rs`,
   each worker checks its cumulative delta during the inner iteration. The
   outer loop sums worker deltas across iterations and checks the round
   total between iterations. Here the threshold was 200,000,000 bytes.
   Execution can cross it in one message. The scheduler can then stop while
   substantial instruction allowance remains.
3. **Subnet headroom until a checkpoint.** The scheduler accumulates
   `heap_delta_estimate` across rounds. On an application subnet the initial
   reserve is bounded by half the effective capacity. This capture reported
   32 GiB reserve and 140 GiB effective scheduler capacity. A nonzero
   registry `maximum_state_delta` can override the default. With a round
   summary, `scheduled_heap_delta_limit` subtracts the fraction of unreserved
   capacity held for remaining rounds from the effective capacity. The
   fraction uses the interval length plus one and integer arithmetic. At or
   above that scheduled limit the scheduler can skip ordinary canister
   execution. Progress may resume as the limit rises. Checkpoint finalization
   resets the subnet estimate and aborts paused executions. The state-machine
   application setting in `rs/state_machine_tests/src/lib.rs` uses 499 plus one
   rounds here. Subnet memory saturation used for storage charging is a
   separate measure of capacity in use.

This configuration charged 5,000 instructions per OS page for first heap
access and again for first write, or 160,000 for a cold, fully tracked
64 KiB region. These are included in guest instructions. The scheduler
used four workers, a nominal 4,000,000,000 instruction round and a
2,000,000,000 slice reserve, giving a starting counter of 2,000,000,001.
The one-canister pressure test spent another 2,000,000 per slice, 8,000,000
per productive canister pass and 12,000 per canister for iteration
finalization. In general the shared budget loses the busiest worker's
consumption per iteration plus finalization. In
`rs/embedders/src/wasm_executor.rs` an additional dirty-copy slice can occur
under deterministic time slicing above the configured 262,144 dirty heap
pages. Its 3,000 instructions per copied page count against round work.
The probes stayed below that threshold.

## Reproduction and identities

The harness started at unified commit
`c065dfbfa508bdecedf2345ef0b2d395d426e13a`. The tested harness changes
are recorded at `07df9c9ce4c20c1fea57d0ee6cff1a884652b94f`. Both use
SDK Git tree `69f0a5b548aa2d1f3a6c3e9d944959745c5a7d15`.
These are standalone wasm32
WAT controls without SDK code in the guest. The
[optional integration tests](../../../../benches/crypto/delta-capture.test.mjs)
use Node.js 24.22.3, `@dfinity/pic` 0.16.1 and WABT `wat2wasm` 1.0.36.
Both runs used fresh application canisters, subnet size 13, deterministic
time slicing enabled and benchmarking limits disabled.

| Artifact | SHA-256 |
| --- | --- |
| System profiler with scheduler and tracker counters | `1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5` |
| Earlier canister-trace binary | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Checkpoint and callback Wasm | `02839b70bb9bd38ffcb969f9de7947263fc8f3ed59bc3ab0a0a0d18317d67d1b` |
| Limit Wasm | `f31e9850b3e34844f3598b38cc60cea43364a15fbdca6fcb3d2527710c220b03` |

Both binaries reported PocketIC 16.1.0. Direct captures on the earlier pin
exposed neither exact counter in memory nor instruction traces, and it
lacked the system profile command. Ordinary canister traces on the newer
pin also require the separate system capture to establish delta.
The Nano binary in the external proposal was outside this comparison.
An exploratory 500-million-iteration arithmetic loop completed in
memory-trace mode, but I stopped its instruction-profile repeat after
seven minutes. The maintained probe uses repeated bulk fills to cross
the slice boundary with far fewer instrumented blocks.

Run from the repository root with the pinned system profiler available.
The environment variable opts into the real tests. The
[unit tests](../../../../benches/crypto/profile.test.mjs) also run without it.

```sh
source tools/env.sh
npm ci --ignore-scripts --prefix tests/pocketic
export CDK_RSX_DELTA_PROFILER=/absolute/path/to/pocket-ic
export CDK_RSX_BENCH_TMPDIR=/tmp
node --test benches/crypto/profile.test.mjs benches/crypto/delta-capture.test.mjs
```
