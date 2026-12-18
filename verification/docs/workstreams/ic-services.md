# Model IC services and HTTP calls

A shop takes a POST through the HTTP gateway, calls a payment provider
over HTTPS and later receives a request to stop. Those three messages
have different callers, identities and completion rules. Keep the
customer's operation key separate from every transport ID.

The [SDK guide](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-ic-services)
shows how to run a design. The CLI supplies the libraries automatically.
To edit an example, export it into a fresh directory, copy its `.tla`
and `.cfg` to your app and keep your own business invariants there.

```sh
cdk-rsx model export --target ic kit
examples=kit/verification/targets/ic/examples
cdk-rsx model check --target ic --model "$examples/OutcallDesk.tla" --tlc-jar "$jar" \
  --witness NeverDivergence --witness NeverLate --witness NeverAgedQuorum \
  --out-dir outcall
```

Set `jar` to the [pinned verifier](async-delivery.md#run-the-checks).
Open `outcall/NeverLate.log`. The caller sees a timeout, holds the
reservation and only then does a copy of the POST reach the provider.
Change `Fault = "None"` to `Fault = "ReleaseTimeout"` in a copied
configuration and run with `--config` in a new directory. Omit the
witnesses. The `Evidence` counterexample shows a release even though
the provider has charged the order.

## Inbound HTTP

[ICHttpGateway](../../targets/ic/ICHttpGateway.tla) models calls
*to* your canister. In [GatewayDesk](../../targets/ic/examples/GatewayDesk.tla)
the query asks for an update. The gateway forwards the original request,
discarding the query response body. The update rechecks authority and
expiry. A caller can invoke the update directly.

- `G!Route` takes the normalized request and query result. Use
  `G!Ingress` for update identity. Include the exact encoded argument,
  caller, nonce and ingress expiry. The fixture omits `sender_info`.
  `NeverReencoded` uses two byte encodings with one decoded meaning.
- `G!Admission` distinguishes a known ID from a new or expired one.
  Keep a separate application receipt through the business deadline.
  Check the deadline on every execution, including a late original.
  `NeverNewIngress` reaches two invocations but one business effect.
  `G!CallEvidence` keeps HTTP 202 from the replica API unresolved.
- For queries, run `G!Chunk` for each streaming callback. Supply
  `G!QueryEvidence` with the actual verification result for the full body
  and expression. A certification opt-out or response-only proof cannot
  establish request binding. The strict profile rejects a foreign callback.
  The [reviewed library](../../../research/verification/experiments/2026-12-17-ic-services/gateway.md)
  can use a foreign callback and switch to uncertified streaming when a
  token remains after four callbacks. `G!Bound` requires same-canister
  origin and the stronger, complete evidence. Model your client's actual
  access to this evidence. An HTTP success code alone is insufficient.

## Outbound HTTPS

[ICHttpOutcall](../../targets/ic/ICHttpOutcall.tla) models ordinary
`aaaaa-aa.http_request` from a canister. One replicated request can cause
multiple deliveries to the remote server. [OutcallDesk](../../targets/ic/examples/OutcallDesk.tla)
uses a provider that authenticates a fixed key, remembers the effect and
signs a receipt. A single delegated node can fabricate a response. Replace
the example's symbolic signature check with your provider's actual policy.

1. Supply sizes, response limit, replication mode and transform ownership
   via `H!Request` and `H!Size`. Set the subnet's current permissions,
   configuration and price quotes on `H!Subnet`. `H!Begin` separates
   preflight failure from an admitted request. Only release the reservation
   on independent evidence that no effect occurred. A generic reject
   cannot establish preflight failure.
2. Model the server effect independently of the response. `H!Response`
   checks raw size and the result of a transform on each honest node.
   Use distinct vote labels for different encoded replies or rejects.
   The response limit is not a buffer size. The reviewed replica allows
   1,024 extra bytes for Candid encoding and a separate reject message
   of up to 1,024 bytes. See `H!ReplyBound` and `H!RejectMessageBound`.
3. Give `H!Candidates` one vote per distinct signer, elapsed whole seconds
   and the funding decision. For an open request, choose at most one
   result. Scheduling may delay it. `H!Decide` follows the ordinary
   builder's timeout preference after 60 seconds. `NeverAgedQuorum`
   also admits an otherwise valid funded response after that threshold.
   A management timeout differs from the caller's own `SYS_UNKNOWN`.
4. For legacy pricing, charge the quoted fee at admission. For enabled
   version 2, track the base charge, per-node allowances and unused
   payment independently. Use `H!Report` for the collective report and
   subsequent individual reports. `H!ReleaseMissing` starts its clock at
   response delivery. A pooled credit still requires successful routing.
   Check `H!Accounting` as well as your settlement rules.

The model assumes accurate sizes, verified vote identities and correct
funding inputs. It omits network and cryptographic implementations,
equivocating signers and exact pricing. For `flexible_http_request`,
use [ICFlexibleHttp](../../targets/ic/ICFlexibleHttp.tla) separately.
[FlexibleDesk](../../targets/ic/examples/FlexibleDesk.tla) checks disagreement,
duplicate answers and empty success. It also tracks a provider effect across a
timeout and a local reply decode failure. The caller keeps the operation on
hold until it receives authenticated evidence. The `DecodeAsPreflight` control
exposes the unsafe assumption that an unreadable reply rules out an effect.
The model assumes authentication. See the
[reviewed rules and scope](../../../research/verification/experiments/2026-12-17-ic-services/outcalls.md).

## Management calls

[ICManagement](../../targets/ic/ICManagement.tla) handles
`stop_canister`, `start_canister`, `canister_status` and `deposit_cycles`.
`M!Target` describes one target and its effective policy. Pass the
authenticated caller separately to `M!Apply`. The management address is
`aaaaa-aa`. The payload selects the target. An incorrect target binding
invalidates a model. An absent route is a modeled failure.

Use `M!AcceptsCalls` for new ordinary requests. Keep processing responses
while stopping. At each round end pass **both** open contexts and callbacks
to `M!EndRound`. Each stop has its own deadline. A busy target can remain
stopping after its last waiter times out. A start cancels outstanding
stops. A status observation can already be stale when the caller uses it.

[ManagementDesk](../../targets/ic/examples/ManagementDesk.tla) exercises these
cases with two waiters, a withdrawal callback and three rounds.
[StopDuringHttp](../../targets/ic/examples/StopDuringHttp.tla) composes a
pending GET with stop, optional restart and callback success or trap.
It fixes a short run with no stop timeout. Use the [platform models](ic-platform.md)
for installation, snapshots, provisioning and other management decisions.
Subnet migration remains outside these examples.

## Two outstanding callbacks

[ICContext](../../targets/ic/ICContext.tla) tracks an incoming update
with multiple child calls. `C!Enter` takes the incoming attachment and
IDs of successful dispatches. `C!Callback` consumes one outstanding ID
even if the callback traps. Supply fresh child IDs and the amount accepted
before staging a reply. Apply `C!Commits` and `IC!HandleResponse` to the
same application turn. A successful cleanup can write after a trap.

In [ContextDesk](../../targets/ic/examples/ContextDesk.tla), the first callback
can trap and the second can still reply. A reply can also reach the caller
before another sibling commits a write. Check `C!Drained` separately
from response production. The fixture has two siblings, at most one
additional child and one guaranteed-response parent. See the [cycle
profiles](ic-cycles.md) for acceptance after a reply and unknown outcomes.

## Check the suite

Run in fresh directories from this repository with the pinned JAR and
[PocketIC prerequisites](../../../tests/pocketic/README.md).

```sh
python3 -B tools/test.py run --task tla:ic-services --output tmp/service-designs
python3 -B tools/test.py run --task downstream:ic-services --output tmp/service-probes
```

The [runner](../../tools/ic_services.py) requires a full finite search,
a fixed state count, each named reachable schedule and the intended failure
of every fault. The second task runs the eight [installed designs](../../../tests/pocketic/README.md)
and matches the complete set of projected rows for each one. The
transform, heap growth and duplicate-payment controls exercise additional behavior.
To select designs or run independent searches in parallel, use
[`--design` and `--jobs`](ic-platform.md#check-the-coverage-of-a-design).

Run either task alone for full checks of its selected designs. In a plan
containing both tasks, `tla:ic-services` runs every witness and fault.
The installed task reruns each safety search to get fresh observations
and records `coverage: projection` in its summary. The plan requires both
results. The [probe checker](../../tools/ic_probes.py) compares hashes of
the server, WAT source, runner, shared helper and session code before and
after each run against the receipt produced by that run.

The [reference inventory](../../tools/ic_services.toml) records the source
bytes inspected during the [service](../../../research/verification/experiments/2026-12-17-ic-services/README.md)
and [platform](../../../research/verification/experiments/2026-12-17-ic-coverage/README.md) reviews.
The default run works offline without those checkouts. Add any of
`--replica`, `--spec`, `--gateway` and `--protocol` to the Python runner
to recheck their bytes. The spec root is `docs/references` in developer-docs.
The other roots are the IC, ic-gateway and ic-http-gateway-protocol
checkouts. `checkedSourceFiles` lists only comparisons actually performed.
A byte match does not prove that the replica implements a TLA+ rule.
