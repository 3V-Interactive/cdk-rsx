# Stop a canister during an HTTPS outcall

Run `downstream:ic-services` with the [local PocketIC tools](../README.md),
`wat2wasm` and the [pinned TLC JAR](../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/service-check
```

[The runner](run.mjs) installs [a small Wasm desk](desk.wat) in a private
instance. It checks an unauthorized stop, starts a guaranteed-response
GET to `https://example.invalid/` and waits for PocketIC to expose the
pending request. No request goes to an external server. A controller
requests a stop. A fresh ordinary update must fail while stopping.

The runner optionally starts the desk again, supplies a mocked 200 and
makes the callback return or trap. It checks the pending stop result and
observes the status before and after the callback. A stopped canister is
restarted to read its marker. Marker 1 comes from the original send and
marker 2 from the callback. A trap leaves marker 1.

An additional transform receives a mocked 200 and returns a distinct
201. It requires the management caller, a zero deadline, empty caller
information and successful zero-length copies of both fields. The
[public rules and local implementation differ](../../../research/verification/experiments/2026-12-17-ic-coverage/README.md).
This is a local implementation check, separate from the four stop rows.

The [comparison](../../../verification/tools/ic_services.py) checks all
four projections of [StopDuringHttp](../../../verification/targets/ic/examples/StopDuringHttp.tla)
and the two [gateway observations](../ic-gateway/README.md). It exercises
local management, scheduling and rollback. It bypasses actual HTTPS traffic,
node voting, certificate validation and pricing.
