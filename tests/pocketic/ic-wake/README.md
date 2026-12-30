# A queued timer survives cancellation

Run `downstream:ic-services` with the [local PocketIC tools](../README.md),
`wat2wasm` and the [pinned TLC JAR](../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/wake-check
```

[The runner](run.mjs) installs a [one-page Wasm desk](desk.wat). An update
arms timer 1. Its first invocation rearms 1 and saves its execution time.
A heartbeat acts only in a later round. We check that it saw timer 1,
that the second timer saw the heartbeat when its writes committed and
that an update cancelling the final timer read the expected value. This
schedule depends on the pinned server. It is not a fairness guarantee.

| Case | Expected outcome |
| --- | --- |
| settle, paid | The timer or heartbeat completes the job. The other cannot repeat it. |
| cancel | The second timer still runs. It sees no live job. |
| lost, repair | The heartbeat moves the deadline. The second timer consumes the replacement. Only the repair case reprograms it from the saved job. |
| trap, reply | The handler traps explicitly or attempts a forbidden reply. Its marker, effect and attempted rearm all disappear. The consumed timer stays off. |

The probe maps timestamps to inactive (0), due (1) or distant (9). It
observes committed writes, not the invocation count of a trapping task.
A separate sequence of nine management settings checks the cumulative
low-memory hook count through threshold equality, sustained pressure,
relief, renewed pressure and an explicit zero limit with zero threshold.
One threshold crossing occurs while stopped. The hook count stays at two
after restart and rises to three only after pressure clears and returns.
The [model](../../../verification/targets/ic/examples/WakeDesk.tla) also covers
an unfunded hook and recovery paths outside those installed observations.
