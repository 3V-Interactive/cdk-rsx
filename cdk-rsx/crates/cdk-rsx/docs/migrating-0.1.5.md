# Move an existing RSX app from 0.1.4 to 0.1.5

Start with the app you have. If it implements Rechain reducers directly,
the smallest port changes three lines per reducer. Keep the existing action
encoding, chain IDs, history mode, memory keys and retained layouts.
You can refactor the business rules separately after the port passes.

| If your app uses | What to change |
| --- | --- |
| Rechain `Prepare` or `Commit` | [Specify the dispatch authority](#port-a-direct-rechain-reducer) |
| Private Store owners, nested reducers or the preview `pure` helper | [Choose which actions enter history](#keep-decisions-private) |
| Hylix Map or Set ranges | [Borrow keys that cannot be copied](#check-range-queries) |
| Wire clients, Takt tasks or proof scripts | [Review the affected boundaries](#check-clients-workflows-and-proofs) |
| Any populated installation | [Rehearse the upgrade](#verify-the-port) |

## Update the build together

1. For a supported installation, freeze the current source, lockfile,
   prepared Wasm, build manifest, clients and their runtimes first.
   Record the target, features and storage engine.
2. Select the matching 0.1.5 CLI and SDK crates, including build dependencies.
   Use the candidate archives during review. After publication follow the
   [CLI setup](consumer.md#agent-quickstart). Change direct `ic-wire` pins
   from `=0.34.0` to `=0.34.10`. Resolve the new dependencies, inspect the
   lockfile diff and commit it with the port.
3. Refresh the installed skills with `cdk-rsx skills sync --agent codex`
   or `--agent claude`. From the updated app, reopen this guide with
   `cdk-rsx docs cdk-rsx docs/migrating-0.1.5.md`.

## Port a direct Rechain reducer

The old notices starter used a separate block argument. Apply this edit in
`src/notices/mod.rs`. Keep the existing `prepare` body, Reactor `Result`,
plan, refusal type and caller.

```diff
-impl<A: Access> Prepare<ClosureNotice> for View<'_, A> {
+impl<A: Access> Prepare<ClosureNotice, CommitToken> for View<'_, A> {
     // type Error, type Plan and fn prepare stay the same
 }

-impl Commit<ClosureNotice> for View<'_, Scope<'_>> {
-    fn commit(&self, number: u64, _block: u64, _authority: &CommitToken) -> Result<()> {
+impl Commit<ClosureNotice, CommitToken> for View<'_, Scope<'_>> {
+    fn commit(&self, number: u64, _authority: &CommitToken) -> Result<()> {
         self.memory.write()?.last_number = number;
         Ok(())
     }
 }
```

Import `Commit`, `CommitToken` and `Prepare` from `cdk_rsx_rechain`.
If you used `block`, name the argument `token` and use `token.block()`.
Update generic bounds such as `R: Commit<C::Action, CommitToken>` and
forward the same borrowed token through custom wrappers. Rechain creates
the token on admission. Keep calling `history.dispatch`.

Missing the second type argument selects Store's local authority. This can
show up as `E0053` on `prepare` because Store and Reactor have different
failure types. An extra block argument gives `E0050` on `commit`.

## Keep decisions private

For owners that need only their own state and the action, the new Rechain
starter shows how to share a rule between the app and its tests. A thunk
can read several selectors, choose actions and return a response. Each
owner independently accepts or refuses its action and applies its plan.
Keep caller, time and other external decisions outside the reducer. Put
the inputs needed for replay in the action.

```rust
use cdk_rsx_rechain::{DispatchResult, reducer::recorded};
use cdk_rsx_store::reducer::pure;

fn decide(state: &Mem::Data, action: &ClosureNotice)
    -> std::result::Result<u64, Refusal>
{
    if action.number == 0 || action.road.trim().is_empty() || action.road.len() > 96
        || action.reason.trim().is_empty() || action.reason.len() > 512
    {
        return Err(Refusal::InvalidNotice);
    }
    if action.number <= state.last_number {
        return Err(Refusal::NumberAlreadyUsed);
    }
    Ok(action.number)
}

fn apply(state: &mut Mem::Data, number: u64) {
    state.last_number = number;
}

impl View<'_, Scope<'_>> {
    pub(crate) fn publish(
        &self,
        history: cdk_rsx_rechain::View<'_, Scope<'_>>,
        notice: &ClosureNotice,
    ) -> cdk_rsx_reactor::Result<DispatchResult<Refusal>> {
        let reducer = recorded::<RoadClosures, _>(pure(self.memory, decide, apply));
        history.dispatch::<RoadClosures, _>(notice, &reducer, 0, |_, _| Ok(()))
    }
}
```

Import `RoadClosures` alongside `ClosureNotice`. Call
`app.notices().publish(app.history(), &notice)` inside the existing
`root::with`. If you tried the preview Rechain `pure` helper, remove
its chain parameter and import it from Store as above.

- For nested owners, build a tuple such as `(orders, (balances, indexes))`
  inside the module. Each owner occurs once. Use one action and a common
  refusal type. All children prepare before the first write. Keep indexed
  lookups and bounded Ashroot checks inside the responsible owner.
- For recorded actions, wrap the whole tree once with `recorded::<Chain, _>`.
  Keep the raw tree private. History records the accepted action. The
  transient plan and individual memory writes stay out of the action log.
- For an intentionally unlogged change, use
  `cdk_rsx_store::reducer::dispatch(&action, &tree)`. Local writes can
  still be durable. Never use this path to bypass required history.
- End every view and loan before an await. A later callback is a new turn.
  Recheck the relevant conditions before dispatching again.

## Check range queries

For Hylix `Map::range`, `Map::range_keys` and `Set::range`, keep non-`Copy`
keys alive for the scan. Use `map.range(&low..&high)` in place of
`map.range(low..high)`. Copyable keys and `..` still work. For a generic
`R: RangeBounds<K>`, pass `(bounds.start_bound(), bounds.end_bound())`
or require `cdk_rsx_collections::hylix::KeyRangeBounds<K>`. Preserve
inclusive and exclusive endpoints in pagination tests.

## Check clients, workflows and proofs

- Fix Wire derives before regenerating clients. If an ordinary `[u8; N]`
  used fixed-array Serde encoding, remove a stray `#[wire(bytes)]` to
  keep that representation. For an intended byte buffer use
  `#[serde(with = "cdk_rsx::wire::bytes")]`. Adding this adapter to an
  old fixed array changes framing. Do not combine a byte adapter with
  `#[wire(as = ...)]`. Other custom encodings need
  `#[wire(as = ActualWireType)]`. Put a variant adapter on a single-field
  tuple variant or its field, only once.
- Regenerate Wire bindings and test byte buffers and both message
  directions. The default encoded frame budget grew from 400 KiB to
  2 MiB. Keep replies within every supported client's limit. An older
  client can fail to decode a reply **after the update committed**.
  Query its outcome before retrying. Keep transport headroom and
  application-specific bounds. Use a simple artifact name such as `roads`
  if a generated client import would be invalid.
- For Takt, rebuild from the workflow JSON. Use declared module aliases
  for types in `Call.Interface`, `RequestType`, `ReplyType` and
  `Dispatch.ActionType`. Reserve `ops.*` for operations. Inspect older storage-limit
  blocks before recovery using `cdk-rsx docs cdk-rsx-takt docs/evolution.md`.
  Inspect terminal status for `Failure::Capacity` when a prepared request
  exceeds its bound or `Failure::Timeout` on expiry before the first attempt.
  An oversized immediate reply can require explicit resolution. Check
  for effects before supplying a fitting result.
  Preserve saved requests, operation identities and deadlines. Test a
  missing reply and a late callback against a populated instance.
- Keep your own proof files. For multi-claim workflow commands, associate
  each witness explicitly, for example `--witness Paid=NeverPaid`.
  For `--qualify`, explain a different workflow operator or set of
  induction guarantees in the corresponding check's `mapping`. Run
  temporal claims with ordinary `proof check` and review fairness separately.
  Rerun model checks and compare the migrated implementation with the
  same business rules. [Proof workspaces](consumer.md#turn-an-idea-into-an-app)
  are optional for existing apps.

## Verify the port

1. Run `cargo test --locked` and `cdk-rsx build --locked` in the updated
   app with its original target and features. Test acceptance, refusal
   without a write, duplicate delivery, history order and replay. If an
   app has a proof workspace, run `cdk-rsx proof doctor`, then
   `cdk-rsx proof check`. Use `--qualify` to require linked installed
   evidence for each claim.
2. For supported state, rehearse KEEP locally from the exact predecessor.
   The Store implementation fingerprint changed. Follow the
   [upgrade procedure](consumer.md#build-a-supported-keep-candidate) and qualify the exact
   pair. A signature edit alone requires no new app memory version.
   Never relabel a layout, bypass a rejected identity or reinstall to
   make the rehearsal pass.
3. Read the old data and history with both supported clients, append a
   new action, then check old and new records. Verify that a rejected
   upgrade leaves the old instance usable. Measure the same populated
   workload before and after the change. Obtain separate authorization
   for any live upgrade.
