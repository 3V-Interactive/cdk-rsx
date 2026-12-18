# Choose the IC rules your application needs

Start with an operation that can fail between two canisters. Keep
each canister's durable state, the messages in flight and the caller's
evidence separate. Model both a successful path and a path that loses
the response. Then choose the extra IC actions that can break the
business invariant. The [SDK guide](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-ic-services)
maps the libraries to editable examples.

## Can restoring the sender pay twice?

Run this with the [pinned TLC JAR](async-delivery.md#run-the-checks) in
`jar` and fresh output directories. It needs no Rust project.

```sh
cdk-rsx model export --target ic kit
examples=kit/verification/targets/ic/examples
cdk-rsx model check --target ic --model "$examples/SnapshotDesk.tla" --tlc-jar "$jar" \
  --witness NeverReplay --witness NeverExpired --out-dir restore
cdk-rsx model check --target ic --model "$examples/ClockDesk.tla" --tlc-jar "$jar" \
  --witness NeverLate --witness NeverWaiting --out-dir clocks
```

1. In [SnapshotDesk](../../targets/ic/examples/SnapshotDesk.tla) a backup
   contains a pending payment. A pays B and then restores the backup.
   Open `restore/NeverReplay.log`. B sees two calls with the same key
   and applies one effect. Only A's image went back in time.
2. Change `Fault = "None"` to `Fault = "NoReceipt"` in a copy of the
   configuration. Pass that copy with `--config`, omit witnesses and use
   a new output directory. The counterexample to `Once` shows two
   effects. The [installed control](../../../tests/pocketic/ic-snapshot/README.md)
   exercises both receiver policies.
3. B can discard a receipt **after** it stops accepting every copy
   of this operation. `NeverExpired` covers the rejection. Preserve the
   immutable expiry and the exact operation across retries and restores.
   [ClockDesk](../../targets/ic/examples/ClockDesk.tla) advances the clocks
   independently. A's timeout can precede B's first effect. A missing
   receipt after pruning cannot justify releasing A's reservation.

For a real app, replace the fixed key with the authenticated issuer,
operation ID, terms and expiry. Bind a stored result to the same terms.
If B can also roll back, add that transition. Require independent
reconciliation or block admissions until B's history is safe again.
The example assumes B retains its history until expiry.

For imported backups, [ImageDesk](../../targets/ic/examples/ImageDesk.tla)
uses the mixed catalog in [ICImageTransfer](../../targets/ic/ICImageTransfer.tla).
Use its `Take` and `Load` together. The `NeverPartial` witness loads valid
code with a missing receipt byte. The controller checks independent
evidence before allowing the restored receiver to serve. Validate memory
and metadata in addition to the code hash. Isolate other writers while
checking and loading. The [local probe](../../../tests/pocketic/ic-image/README.md)
also distinguishes a supplied timer from an omitted one.

## Compose a handler

| Decision | Operators and obligations |
| --- | --- |
| Can this endpoint run? | Check [envelope identity](../../targets/ic/ICEnvelope.tla) and [ingress](../../targets/ic/ICIngress.tla) admission separately. Recheck permissions in the update. A peer can bypass inspection. |
| Is the System API available here? | Use [ICSystemAPI](../../targets/ic/ICSystemAPI.tla) with an import name, execution mode and pointer width. `Access("call_new", "C", 32)` yields `"trap"` for cleanup. `"absent"` means unavailable at this width. Treat `"ambiguous"` as unresolved. A listed operation can still fail. |
| Which calls escaped? | Build each request with [ICCallBuilder](../../targets/ic/ICCallBuilder.tla). Pass only `Finish(...).sent` to [delivery](async-delivery.md). Track each callback with [ICContext](ic-services.md#two-outstanding-callbacks). A failed second perform can leave the first send intact. A trap rolls the turn back. |
| Will the peer execute? | Apply [ICCycles](../../targets/ic/ICCycles.tla) `Admit` with the receiver’s current minimum before entering a replicated query or update. An underfunded call and a trap can both yield code 5 and a full refund. |
| What survived? | Apply a single commit decision across application state, [stable writes](../../targets/ic/ICStable.tla) and outgoing messages. Handle a refused grow explicitly. [Query frames](../../targets/ic/ICQuery.tla) have separate rules, including replicated cycle acceptance. |
| Can work resume? | Store jobs durably. Choose [system tasks](../../targets/ic/ICSystemTasks.tla) separately from callbacks. A timer can be consumed before a trap. Refresh the low-memory condition after applying execution results, even on failure, and after settings changes. Add explicit funding and fairness conditions for progress. |
| Which image sees a late reply? | Apply [installation](../../targets/ic/ICInstall.tla) and [snapshot](../../targets/ic/ICSnapshot.tla) actions between dispatch and delivery. Keep callbacks outside the saved user image. Check drain or compatibility of pending state, callback indices and signatures. |
| Is a worker still available? | Treat [metrics and listing](../../targets/ic/ICObservations.tla) as observations. Recheck authority, capacity, funding and [heap limits](../../targets/ic/ICResources.tla) at execution. A callback can grow past the limit for the next update. |
| What authorizes settlement? | Recheck the intended principal, order, grant and terms after suspension. [Certification](../../targets/ic/ICCertification.tla) takes verified inputs. Check the exact path, request and freshness. A valid certificate alone can refer to an older business record. |

When a design includes a specification and a replica profile, explore
both before relying on one. [QueryDesk](../../targets/ic/examples/QueryDesk.tla)
tests a bounded replicated query. [ApiDesk](../../targets/ic/examples/ApiDesk.tla)
tests caller information in an HTTPS transform. Keep the conditions
that distinguish those behaviors visible in your model.

## Check the coverage of a design

```sh
python3 -B kit/verification/tools/ic_services.py --jar "$jar" \
  --design ApiDesk --design QueryDesk --jobs 2 --output selected
```

Use the exported runner to reproduce the original examples. Omit
`--design` to run all service designs. The summary records the selected
designs, import table digest for ApiDesk, fixed safety state counts,
witnesses, expected failing mutations and a kit-wide management inventory.
The inventory lists partial projections and excluded methods even if only
one design ran. The [source review](../../../research/verification/experiments/2026-12-17-ic-coverage/README.md)
identifies unresolved rules. The [repository suite](ic-services.md#check-the-suite)
also compares selected examples to fresh installed canisters.

For application changes, keep the modified model and configuration in
your app, add local modules with `--module` and use `model check`.
Confirm the loaded modules in the report. Require a witness for each
branch that matters and a failing control for each important assumption.
Compare actual app actions and installed observations separately.
All these design checks remain bounded and non-importable.
