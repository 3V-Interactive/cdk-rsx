# Wire Rechain lifecycle host closure

The lifecycle hosts previously called the removed generic `Block::validate`. They now import only their producers' shared Action DTO source and decode each payload using its concrete Wire schema. The ledger, basic, object and audit schemas have unchanged fields, variant order and Serde declarations. No full canister crate is linked into the hosts.

All three runner binaries passed native locked offline `cargo check --bins` in 19.17 seconds; the three affected producer libraries passed in 3.21 seconds. The 477 guarded source inputs stayed unchanged. The [receipt](receipt.json) pins commands, logs and the source guard. Public query/control/management Candid remains appropriate; parent hash, exact saved bytes and certificate checks are retained. No actual IC execution or performance claim is added.
