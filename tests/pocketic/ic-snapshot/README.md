# Replay after restoring the sender

The [snapshot model](../../../verification/targets/ic/examples/SnapshotDesk.tla)
has a sender A and a receiver B. The [fixture](desk.wat) fixes one
operation with key 7. A sends to a specific B. B checks the caller and
the entire one-byte payload. Only the test driver submits work to A.

Run with the [local test prerequisites](../README.md).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/installed-services
```

The [driver](run.mjs) stops A before taking a snapshot. It starts A,
pays B, stops A again, checks an unauthorized load fails, loads the
original snapshot and verifies A is still stopped. After restart the
sender has lost the completion flag from both heap and stable memory.
Its canister version has advanced, its newer timer is still armed and B
has already applied the effect. The driver replays the original request,
deletes the snapshot and verifies it disappeared from the list.

Compare the four observations in the runner's `SnapshotDesk/installed.json`.
Timer labels 3 and 4 represent the respective deadlines in units of
10¹⁸ ns. Two independent executions of B should have one business effect.
The driver also repeats the experiment on fresh canisters with the receipt
check disabled. This control must produce a second effect.

This fixture serializes all sends. The model separately checks delayed
delivery after business expiry, cross-canister authorization and failed
replacement. The probe does not exercise those paths or an actual payment
provider. The canisters are disposable local Wasm probes.
