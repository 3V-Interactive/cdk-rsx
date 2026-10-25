# Focused Takt retained-state checks

This standalone package includes actual Takt memory and DTO source and depends
on the actual scoped Reactor crate. Its six native tests cover full physical
graph compilation, retained admission/sharing, exact request capture/metadata,
optional projections, borrow exclusion and forgotten-guard accounting.

Use pinned `ver1/tools/env.sh`, an exclusive target,
`CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and `CARGO_BUILD_FINGERPRINT=content`.
From the repository root:

```sh
cargo test --locked --offline -p srrt-takt --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/Cargo.toml
cargo test --locked --offline --lib --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-takt/tests/state-contract/Cargo.toml -- --nocapture
cargo check --locked --offline --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-takt/tests/state-contract/Cargo.toml --example query-write
cargo check --locked --offline --manifest-path research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-takt/tests/state-contract/Cargo.toml --example guard-escape
```

The first command passes 52 native tests. The second passes six. Query-write
must fail with E0308, expected Scope/found ReadScope; guard-escape must fail its
lifetime check. Deliberate forgotten-guard panics are caught by the native test.
The negative examples intentionally do not compile; use --lib for positives.

The latest [receipt](../../src/memory/binding-evidence/receipt.json) covers all four
commands, pinned compiler, exact input hashes and 512 unchanged guarded source
files. Native scalar workflow/runtime physical graphs have 237/39 types. Native
x86_64 head sizes are State232, Execution184, Node432, Task264, SavedRequest128,
and StoredOption<u64>16. These are layout diagnostics, not Wasm performance.

The original evidence/ packet remains the frozen first state-only slice at
51fbbabe (seven tests, including two borrowed-wire cases). It is historical;
current checks use the real Reactor dependency rather than source-module aliases.
Actual IC lifecycle/callback behavior and Heavy16 remain integration gates.
