# Two POST requests, one effect

[The fixture](desk.wat) asks the gateway to upgrade a query to an update.
The query writes a sentinel and returns `claim=9`. The update captures
the original request, increments the run count and applies a fixed claim
only if it has no receipt. Two HTTP submissions should produce two update
executions and one effect, as in the
[GatewayDesk](../../../verification/targets/ic/examples/GatewayDesk.tla)
`NeverNewIngress` example.

[The runner](run.mjs) starts a private PocketIC instance and its embedded
HTTP gateway on loopback. It sends two identical `POST /claim` requests.
For each one, it decodes the captured Candid input and checks the method,
URL, application header, `claim=7` body, absent certificate version value,
anonymous caller, discarded query write, update result and counters.

From the repository root, use the [PocketIC prerequisites](../README.md),
`wat2wasm` and a fresh output file.

```sh
out=$(mktemp -d tests/tmp/gateway.XXXXXXXX)
node tests/pocketic/ic-gateway/run.mjs "$POCKET_IC_BIN" "$out/observations.json"
```

The WAT fixture has one operation key, fixed at 7. The host checks both
inputs against that premise. No signature checking, general key parsing,
expiry, ingress ID inspection, streaming or response certification is
covered. The host can detect a missing receipt check because the second
effect would raise the count to two.
