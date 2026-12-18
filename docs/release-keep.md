# SDK release KEEP gate

Every release needs a tested way to retain the state of supported predecessors.
When the app has not changed its stored contract, do not introduce an app
memory version or converter for the SDK bump. If the SDK changes a retained
contract it owns, supply a supported migration and qualify it before release.
[Store upgrade rules](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)

## Freeze the inputs

Keep the original published `.crate` archives and their SHA-256s, installed
CLI, app sources and locks, and completed Wasm manifests and clients at their
recorded paths. Stage new archives against the actual hosted bytes of
unchanged crates. Archive proofs belong outside the checkout.
[Exact archive staging](building.md#publish-the-cargo-release)

The maintained wasm64 chain starts with the published `0.1.2` artifacts for
four apps. Quickstart tests the original public counter and controller writes.
Ashroot tests mixed storage, all four populated tables, indexes and
relationships. Takt tests retained decisions and new execution IDs. Rechain
tests old clients and certified history through its shared Reactor runtime.
Do not treat this matrix as qualification of another memory profile or custom
persistence policy. Add coverage for any additional supported release path.

## Qualify each app's exact SDK transition

Copy the frozen app sources. Update the SDK and matching Wire pins and lock.
Keep the app's target, Cargo features, owner declarations and source frozen.
For both Rechain 0.1.4 → 0.1.5 pairs apply only the
[three-line direct reducer port](../cdk-rsx/crates/cdk-rsx/docs/migrating-0.1.5.md#port-a-direct-rechain-reducer)
to the candidate copy of `src/notices/mod.rs`. The chain checks the exact
file hashes on each side and compares every other app source. Leave both
predecessors untouched. Use that ported source for subsequent releases.

For the mixed Ashroot fixture, Store includes every byte of the database and
Minima declaration files in the installed catalog. Even adding a read-only
method to one of those files changes admission. Keep the 0.1.4 declarations
intact. The [Ashroot build script](../cdk-rsx/crates/cdk-rsx-ashroot/build.rs)
compiles private extensions alongside the database and points Store at the
original declaration. Check the Minima policy records in all four mixed
images. Matching those records alone cannot establish catalog compatibility.

The 0.1.4 → 0.1.5 Wire check expects the [new default frame and
traversal budgets](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)
on the constructor and every side of a method that used the complete old
default. It compares all other fields exactly, including custom limits.
Exercise both generated clients with their own budgets. The fixture's
small responses establish no compatibility for larger application replies.

Set a private
`CARGO_HOME` and `CARGO_TARGET_DIR` per app, using the candidate's exact
staged Cargo directory source. Build the unqualified image and run the
registry qualification using the original completed baseline.

```sh
python3 tests/tools/qualify-sdk-release-lane.py \
  --lane quickstart --app /fixtures/counter-app \
  --baseline /saved/counter-app.manifest.json \
  --cli /candidate/installed/bin/cdk-rsx \
  --archives /candidate/package-target/package \
  --pocket-ic "$POCKET_IC_BIN" --output /evidence/quickstart
```

Repeat for `ashroot`, `takt` and `rechain`. The lane driver tests the
unqualified image and layout, meaning and late-trap controls. Review the
scoped changes before recording approvals with the
[compatibility tool](compatibility.md#compare-test-approve). An empty
review template or provisional build cannot pass the release gate.

Rebuild each app using its reviewed registry and the same CLI, sources,
target and dependencies. Keep the approved registry detached so adding a
review does not change the archive or executable it applies to.

```sh
cdk-rsx build --offline --locked --manifest-path /fixtures/counter-app/Cargo.toml \
  --out-dir /evidence/quickstart-approved \
  --compatibility-package-archives /candidate/package-target/package \
  --upgrade-from /saved/counter-app.manifest.json \
  --compatibility-registry /evidence/reviewed/approved.json
```

## Run and record the chain

Run [the gate](../tests/tools/rehearse-sdk-upgrade-chain.py) against the
original release and every successor up to the candidate. The JSON spec has
format `cdk-rsx-release-upgrade-chain-v1`, an ordered `releases` array and
a `lanes` object keyed by the four app names. Pin file records by `path`
and `sha256`. Paths can be absolute or relative to the spec.

- A release row has `version`, a pinned `inputs` staging receipt, the
  `archives` directory and one or more pinned installed CLI `builders`.
- Each lane has `images` keyed by SDK version. Give it the original
  baseline build and each ordinary predecessor-bound successor. Supply a
  `rejections` entry for at least one lane on each hop, keyed by successor
  version with the pinned `image` and expected trap text `expect`.
- Starting with the third release, give each lane a `fresh_predecessors`
  pair for each new hop, keyed by successor version with pinned `baseline`
  and `candidate` manifests. A fresh predecessor may not have the same
  effective identity as canisters brought forward from the oldest release.

```sh
python3 tests/tools/rehearse-sdk-upgrade-chain.py --spec /evidence/chain.json \
  --pocket-ic "$POCKET_IC_BIN" --output /evidence/release-keep
```

Each chain uses one canister. It checks all accumulated state with original
and successor clients, then writes more data for the next release to retain.
The gate also checks rollback on a rejected image and tests the fresh
predecessor pairs separately. Keep the passing `release-keep-chain.json`,
the spec, receipts and archive checksums for the next release. Do not tag or
publish a candidate without a passing report for its exact release inputs.
