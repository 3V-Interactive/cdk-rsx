# Can an app check its business rules without IC libraries?

We exercised the [proof target catalog](../../../../verification/contracts/targets.toml)
with the checkout, an offline installation of the CLI and a disposable third
target. The [authoring guide](../../../../verification/docs/workstreams/app-kit.md#add-a-proof-target)
covers registration. No canister runtime code changed.

## What the boundary protects

The portable export contained 29 files. It ran the seven-state Notices
model and 30 collection laws with 16 reachable examples and 25 deliberate
faults. The [DEX example](../../../../verification/docs/workstreams/dex-bids.md)
explored 199 states using the portable kit. The faulty cancellation
preserved the private wallet invariant but violated the joint backing
invariant. Both targets matched all 105 transitions of the Bank example
and detected the four native faults. A portable check of the IC query
example failed at its missing IC dependency.

Rechain previously imported `ICRules!Commit` with the budget test fixed to
true. The shared rule now selects the old image on a trap and the proposed
image on success. A host must provide this atomicity for the whole owner
and history update. Applications still need to account for other host
effects and show that their implementation meets the model.

We repeated a three-state dispatch under both targets. A private row
started at 0, an unrelated row at 9 and the log was empty. One action
added 1 to the private row. An app-owned host module passed to `--module`
either took the entire result of `Rechain!Dispatch` or retained its
tentative row write on a trap. The invariant checked the initial image
while pending and `Rechain!Frame` after dispatch. The first draft checked
a pending value as a completed result, which failed on the initial state.
With that distinction in place, the atomic model reached both commit and
trap. The partial-write model failed in one step with row 1 and an empty
log after a trap. Neither safety search loaded `ICRules`. We supplied the
partial-write behavior in the model. This trial made no observation of
IC execution.

The IC kit retained its 766-state Market starter. Its service suite ran
25 safety searches, 236 reachability checks and 252 fault controls.
PocketIC matched 61 service and 12 cycle observations. The installed
nested-owner path matched eight transitions, and reversing the preference
at the endpoint produced a counterexample despite a matching native graph.
The installed owner proof and its fresh recheck both recorded `ic` and
remained conditional.

## Rechecking the target on a real workflow

We built the [Chat fixture](../../../../tests/canisters/rrt-chat/Cargo.toml)
with the delivery pilot enabled against the staged registry packages.
The installed CLI ran `prove --target ic` for the send workflow with
`ChatDelivery.tla` and the `NeverRefusedDelivery` witness. The implicit
default produced an identical report on recheck. All 25 searches were
bounded. The two claims remained conditional with 29 assumptions and
unresolved implementation correspondence. Changing only
`inputs.proofTarget` to `portable` made `prove --check` reject stale inputs.
The Wasm SHA-256 was
`9d122e7ca8f5037b589ee9034704bdf23e69c3004f61e3065bb1a7c0dd63e2a5`.
We did not install this Chat image.

## Trial of another target

In a separate copy of the packaged CLI crate we added a two-state counter with a
`Tick` module, a config, a manifest and catalog entries. We selected the
manifest and rule by filename and the examples by directory. The first
trial on `83a6e490caad0d12db75d651878d1bd33c746ff6` exposed a mismatch. The Rust exporter included the
files but Python only recognized an entire target directory. The corrected
runner recognizes both forms. The initial test run also caught an outdated
transaction expiry test inventory after the TLC validator moved.
We corrected that inventory and added a regression that runs the
advertised witness for every starter. An empty witness suffix failed
the CLI build. A misspelled IC witness failed before TLC ran.

The new target and an unmodified portable CLI using `--module` both
reached one tick. Changing the invariant to forbid that tick produced
the expected failure. The target needed no change to the CLI or runner
code. This exercise covered the model interface alone. A new platform
still needs its own execution rules, correspondence evidence and installed
runner before offering build-bound checks.

## Reproduction identities

We checked commit `1d37e2cf18522d32a2500e7f63036e054960ea94` with SDK tree
`b11b7b22f88b92023ae65fd41db99d425a109af1`. All 190 selected tasks passed, including 1,615
verification tests, the static and TLA+ suites, native CLI tests and the
downstream checks above. The [archive tools](../../../../tests/tools/rehearse-packaged-sdk.py)
staged 67 crates using `cargo package --locked --offline --no-verify`.
We installed the host CLI from a local vendor directory in a fresh Cargo
home outside the checkout with `cargo install --locked --offline --debug`.
This trial did not qualify or publish an SDK release.

| Input | SHA-256 |
| --- | --- |
| SDK source manifest, 2,219 files | `79c7f687bbfa45bda6e233ae69ab9865d24cf911693ddac645822c32a1a4fafb` |
| SDK tools archive 0.1.5 | `ade17c380b5886552ef5259b49ca868c940c84e15e56d21e70de14380dd5e2ed` |
| CLI crate 0.1.5 | `d268558dc5a72159d00169c28ef3238e02187a586652e747b80b1e8e4c0acb6e` |
