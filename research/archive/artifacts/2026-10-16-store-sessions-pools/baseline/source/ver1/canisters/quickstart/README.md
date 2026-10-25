# Quickstart canister

A complete cdk-rsx canister with a persistent map of player scores.
[src/lib.rs](src/lib.rs) contains typed query/update functions; the SDK handles
Candid, exports and the IC compilation boundary.

```rust,ignore
#[update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
```

[root/mod.rs](src/root/mod.rs) marks the single actor root. Its memory folder
owns the constructor and selected version. Business methods and admission limits
live in [scores.rs](src/scores.rs); root only attaches the Map and binds Scores. `root::with` lends a view of the startup-bound service,
runs the operation and releases Store access. Its `put` method updates the scores map
in one write scope; no save or flush call follows.
Queries use `root::read`, which supplies an immutable service view.

The map uses retained storage and allows 4,096 distinct players. Controllers may
put/remove scores; public queries return owned values. Shop and workflow show
stable child modules, and Shop shows shared service dependency injection.

The `revision-two` binary changes its code marker while retaining the memory
contract. Generated hooks reopen the root during keep-memory replacement.
Native tests cover map behavior; `tools/run-examples.sh` exercises typed endpoints,
malformed input, authorization and real upgrades in PocketIC.
