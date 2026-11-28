# Marketplace round 3

The round-two checkout used the Takt result as its paid-order record. This
round puts the paid record in the Nyxus Sales owner and exercises automatic
Takt expiry against both a normal payment and a recovered payment. The app
is in ignored `playground/xx3-round3/`. It reuses the prior app's one-listing
business rules, authenticated Reactor ledger and bounded Wire receipt call.
[Round 2 marketplace](../round-2/xx3-marketplace.md)

The pinned archived unified commit was
`4c57b5943ff45130649d3e46429c7601939cbaa8`, SDK tree
`087b314d4f2d7a8b0a4a1b9f403a340497304803`. I compared 1,745 selected SDK,
guide, Heavy16 canister, host helper and environment files with their Git
blobs. The private Cargo home contains seed files copied from the completed
round-two lane. The round-three target and artifact directories are fresh.

## Sales and workflow ownership

The same local Takt node records the sale for each successful path:

- For a normal reply, the remote operation's mapper validates the effect ID,
  buyer, asset and amount. Takt then schedules `RecordSale`.
- For a malformed business reply, the ledger has committed while Reactor
  drains its transport. The buyer's reconciliation asks the configured
  ledger for the authoritative receipt. It carries owned values across
  await, then reopens a frame and compares the same saved operation key.
  `EngineView::resolve` accepts the receipt and continues to the same
  `RecordSale` node.
- `RecordSale` is a synchronous typed Local handler. It borrows Sales from
  the scheduler's existing frame and validates the configured ledger,
  asset, price, buyer and original reservation ID. It changes the retained
  listing from `Held` to `Sold`, storing payment identity and settlement
  time. A matching existing sale is an idempotent success with its original
  timestamp. A contradictory reservation traps at the handler boundary.
- The public order status and sale receipt read the authoritative Sales
  state. The separate review endpoint calls `EngineView::snapshot` directly
  to check whether an execution still exists. The expiry oracle therefore
  observes actual result removal, including after restore. A deadline-based
  visibility filter does not answer that question.

This follows the authority split in Heavy16. Its Local handlers dispatch typed
actions to owner-private ledger state via a borrowed service. The ledger
validates and commits domain records and Rechain maintains its recorded
history. Heavy16 progress can carry a committed block reference, while the
ledger owner remains authoritative. The marketplace only needs one owner-local
write and one durable receipt. Its local handler uses Sales directly.
[Heavy16 Local handlers](../../../../benches/rrt/canister/src/workflows/local/operations.rs) ·
[Heavy16 ledger](../../../../benches/rrt/canister/src/ledger/mod.rs) ·
[Takt authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)

## Shortest runnable recipe

1. Add an explicitly tagged business state that describes reservation and
   settlement separately. Keep its durable receipt shape in the owning
   module's memory version. Treat execution ID 0 as a valid ID.
2. Keep Takt JSON authoritative. Point both normal and explicitly resolved
   outcomes from the Remote node to a synchronous Local handler, then a
   terminal state. Update the definition signature admitted by the root.
3. Make the generated operation bindings hold a borrowed Sales view.
   Register a `DefinitionFactory` that owns an `Rc<Sales>` and projects the
   borrowed view for each provided write scope. Submit the same generated
   definition from an existing frame. Release the reservation guard
   before `EngineView::send`.
4. Resolve only a blocked and uncertain operation after matching the exact
   configured peer receipt. Reacquire the scope after awaiting. Keep
   the owner-local sale commit idempotent through the original ID and
   confirm that the ledger applied one debit and one attempt.
5. Exercise the installed Wasm with generated bindings. Query the exact
   execution before the five-minute expiry deadline, advance PocketIC
   past it, and prove `snapshot` is absent while the authoritative sale
   remains unchanged. Exercise KEEP with the live terminal result and
   again after expiry. [Orchestration](../../../../docs/orchestration.md) ·
   [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)

From the enclosing repository root with the prepared private dependency cache:

```sh
snapshot="$PWD/tmp/ai-app-trials-round3/source"
lane="$PWD/tmp/ai-app-trials-round3/xx3"
app=playground/xx3-round3
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target" TMPDIR="$lane/temp"
export CARGO_BUILD_JOBS=3
source "$snapshot/tools/env.sh"
cargo check --manifest-path "$app/Cargo.toml" --offline --locked --all-targets
python3 "$snapshot/cdk-rsx/tools/build-app.py" --manifest-path "$app/Cargo.toml" \
  --out-dir "$lane/artifacts-new" --name tripod-market-r3 --offline --locked
env -u RRT_PIC_SERVER_URL -u RRT_PIC_STATE_DIR \
  node "$app/verify.mjs" "$lane/artifacts-new/tripod-market-r3" \
  "$PWD/tmp/pr-benchmark-server-download/pocket-ic" "$lane/result-new.json"
```

## Authoring findings

The first native check passed with the pinned compiler and the copied
dependency seed. The largest new integration choice was changing a pure
workflow definition into a factory for scope-bound service views. The Local
operation example in the Takt guide is sufficient to draw the graph. The
Heavy16 service binding shows where a borrowed writer belongs in its runtime.
A smaller documented pattern could put these two pieces together for a
single app owner. The factory holds only a bound service handle, and both
the admission and scheduler paths construct the same generated definition.

Observe the retention boundary through `snapshot(id)` in lifecycle
tests. `status(id, now)` applies a visibility filter at expiry. An absent
value from that API can precede physical removal. The sale read and the
workflow probe should have different data sources so a single bug cannot
make both sides of the expiry assertion agree.

## Installed result

The first canonical wasm64 build and first installed test passed. The
generated-client harness verified 1,630 build records and used the pinned
PocketIC 16.1.0 binary with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Path | Observed business and lifecycle result |
| --- | --- |
| Normal reply | Execution 0 settled asset 328 for 58 sandbox credits. Its Takt snapshot existed one second before the saved deadline. Advancing simulated time and ticking made the raw snapshot disappear. The sale's buyer, asset, amount, ID and settlement timestamp stayed unchanged, and the outsider still had no receipt access. |
| Malformed reply | The ledger committed one debit on one attempt. Marketplace order 0 was pending, blocked and reconcile-ready with one pending workflow while logical calls, physical callbacks and both peers' inbound/outbound queues were zero. The sale endpoint returned no paid record. KEEP rejected the pending work and its status was unchanged. |
| Authorized recovery | The original authenticated receipt passed the match and resolved the original node. One sale was queryable. Repeated reconciliation returned false. Drained same-artifact KEEP preserved the sale and the exact future result-expiry deadline. Takt then removed the snapshot naturally at expiry. A second KEEP reopened the sale with the execution still absent. |
| Duplicate and bounds checks | Repeated checkout returned ID 0 without another sale or debit. Each ledger ended with one committed debit and one attempt. The inherited Rust Wire probe still rejected at 1 KiB allocation and encoded the same two-byte argument at 32 KiB under the same 128-byte cap. |

Both pairs contained exactly one execution each. The runner used clock
advancement and regular scheduler ticks, with no explicit forget or new
execution to evict the result. It exercised actual same-image KEEP within
round three. Storage migration from rounds one or two, a multi-listing
ledger, and physical loss of a Reactor reply were outside the slice.

Final prepared wasm64 SHA-256
`7f4609ce2b553bec5516408d8201296c3035514ebdadd444ee72943021db21ac`.
The generated Wire schema SHA-256 is
`448a389605b154861ebe2b3e77c7116dd102bca116bbf12ba51616094f3ed5b2`.
Canonical manifest SHA-256 is
`05cd3a827289d3899e194d74973ad901600b16b95b01a1f234969c7f9511781f`.
The manifest includes 1,589 selected SDK source entries with inventory
digest `1440781717bb0e5aa0fc961d63ad3b5d420a4ca207b2abcd876fb4697f9841e1`
and 21 app entries with inventory digest
`6cc95a63dcd58d1585bc519478f0adf5bf38d71d578f4631b853e5e849a492cc`.
For each inventory digest, sort by relative path and hash the UTF-8 lines
`<file sha256><two spaces><path><newline>`. Artifacts and the raw verification
report live in the private ignored lane. The test represents a lifecycle
and authoring result.
