# Focused Takt retained-state source checks

This standalone package compiles the actual `memory` and public `types.rs`
source while the engine/runtime module binding port is separate. Its Reactor
wire/settings modules point to their actual source (the two symlinks preserve
normal child-module resolution); there is no substituted DTO/error contract.
Two existing borrowed-wire tests run with the five focused state tests.

Use the repository's pinned `ver1/tools/env.sh`, an exclusive native target,
`CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and `CARGO_BUILD_FINGERPRINT=content`.
From the repository root:

```sh
cargo test --locked --offline --lib --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-takt/tests/state-contract/Cargo.toml -- --nocapture
cargo check --locked --offline --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-takt/tests/state-contract/Cargo.toml --example query-write
cargo check --locked --offline --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-takt/tests/state-contract/Cargo.toml --example guard-escape
```

The first command must pass all seven tests. The second must fail with E0308,
expected `&Scope`, found `&ReadScope`. The third must fail because the borrowed
guard cannot outlive its root frame. Deliberate forgotten-guard panics are caught
by the native test and must report `retained module invariant: Borrowed`.
These negative examples intentionally do not compile; use `--lib` for positives.

The [receipt](evidence/native-receipt.json) records the exact command/compiler,
content-cache selection, 520 unchanged source inputs and times: native 0.938 s,
query rejection 3.040 s, escape rejection 0.193 s. Complete logs and input hashes
are compressed beside it. Earlier fixture setup exposed a missing source-only
WorkPriority reexport; it was fixed without changing production behavior.

Native x86_64 sizes for scalar Data/Error are State232, Execution184, Node432,
Task264, SavedRequest128 and StoredOption<u64>16 bytes. These are diagnostics,
not a physical ABI proof or a Wasm performance result. The tests establish exact
request metadata/bytes (all byte values and expiry None/0/MAX), Rc clone identity,
shared nested map/trace updates, runtime borrow exclusion, and forgotten-guard
loan accounting. They do not qualify the unported engine, generic module
semantic/physical contracts, upgrades, callback recovery or Heavy16.
