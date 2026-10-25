# IC execution and the unlimited Reactor threshold

This matched run uses the same Wasm `325e1dba…4b16d4` and experimental server
`1fc9e6f5…fa45c` as the 500M and 1.5B runs. Only the constructor's existing
`u64` instruction threshold changes to `18,446,744,073,709,551,615`. Reactor
compares the current execution's Counter0 against that unsigned value; there is
no signed narrowing. Its instruction-cutoff yield count is zero. Batch item,
byte, callback-permit and priority/fairness rules remain active. This does not
disable IC instruction limits or make one message unlimited.

The read-only local IC source is based on `ee8086a9` with the custom tracer.
`rs/config/src/subnet_config.rs:20–66,302` sets the production application
configuration to **2B instructions per slice, 40B per message, and 4B per
scheduler thread-round**. PocketIC's benchmarking override replaces the slice
and message limits, but this workload disables that override. The Wasm64 cycle
price multiplier is separate from these instruction limits. Binary/source
correspondence remains user-reported; this review did not rebuild IC.

`scheduler.rs:1661` forwards the limits to replicated inputs. In
`execution_environment.rs:2443` and `execution/call_or_task.rs:190`, ingress,
self-call receivers and timer/heartbeat tasks use the DTS path. Reply/reject
callbacks and cleanup use it too (`execution/response.rs:1233,1309`); callback
execution reserves 5% of the message allowance for cleanup. The SDK's internal
timer-executor self-call is an update, not a special smaller IC limit.

DTS pause/resume waits inside the same suspended sandbox execution
(`canister_sandbox/src/dts.rs:325`), preserving the instance and page tracker.
A slice is not a new 64 KiB first-touch union. A new callback/self-call is a new
execution. The recorder preserves its context across `Paused` and emits only
on `Finished`; aborted attempts are absent from the saved rows.

The actual trace has **36 finished entries above 2B**, including 32 whose
residual after the heap-page component exceeds 2B. The maximum is
3,898,993,325 instructions in `timer_executor`. This is strong long-execution
evidence on the enabled DTS path, but the trace has no slice count. Page fees
can cross a limit before a dynamic metering check, so crossing 2B alone is not
an independently observed pause. No direct pause/resume count is claimed.
The available HTTP routes expose no scheduler/sandbox metrics registry; four
read-only metrics-route checks returned 404. There was also no later-time
query completing before an older same-canister replicated row that could
independently demonstrate a cross-round pause.

All 18,000 ingress calls still access and dirty exactly one mapped PageLog
payload page each; their whole-entry means are **7.3956 accessed / 5.3737
dirty regions**. Every workflow, transport queue, callback permit and observed
Store retirement queue is drained. Full instructions are 372,832,180,081:
3.67% below 500M and 0.157% below 1.5B, while completion takes 69 rounds versus
62 and 65. These are budget effects on this workload, not an isolated DTS fee.

Root latency starts at the canister's saved receipt time and excludes IC
ingress waiting. The host does not retain individual submission timestamps.
Using all start-row times and the fixed 600 submissions before each 600 ms
tick gives an aggregate mean nominal submission-to-entry delay of **962.33 ms**,
versus **619.0 ms at 500M** and **751.1 ms at 1.5B**. This includes the mandatory
next scheduling tick; it is not client/network latency or a per-request
end-to-end percentile. The root p50/p95/max remain 13.8/24.6/35.4 seconds under
their existing definition. Exact raw hashes, accounting and limits are in
[the independent review](../independent-unlimited-review.json).
