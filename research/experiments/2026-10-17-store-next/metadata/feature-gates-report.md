# Native test feature isolation

The parent native check stopped with exit 101 at its collections
`--no-default-features` phase. Its first compiler error was E0432 at
`raw_updates.rs:4`: the test imported the optional `Persistent` derive and used
`MemoryContract` derives without enabling the collection's `derive` feature.
The [original error excerpt](evidence/feature-gates-original-error.txt) is retained.

The fix adds the existing suite convention `#![cfg(feature = "derive")]` to
[raw_updates.rs](../../../../ver1/crates/cdk-rsx-collections/tests/raw_updates.rs).
It changes only this integration-test crate. No dependency, production feature,
runtime check or test behavior changes when derive is enabled.

The related Principal test files were inspected. Store's `principal_fields.rs`
and `principal_layout.rs` already require both `derive` and `principal`.
Collections' `principal_map.rs` requires only `principal` and does not use derives;
it remains runnable without the default feature. No Principal source edit was
needed.

Verification used the main worktree at SDK commit
`3eb4eb5f7a42207397caeecd6f1710d0a04e68d6`, with only this test-gate change in the
runtime/test source tree. This is before the parent's final fallback integration.
Commands sourced `ver1/tools/env.sh`, cleared native `RUSTFLAGS` and
`CARGO_ENCODED_RUSTFLAGS`, used the pinned compiler and explicit host target,
jobs 6, incremental 0, dev/test debug 0, `--offline --locked`.

| Targeted command after common flags | Result | Receipt |
| --- | --- | --- |
| `cargo test -p cdk-rsx-collections --no-default-features` | 320 passed, including 9 compile-fail doctests | [full phase](evidence/feature-gates-collections-no-default.log) |
| `cargo test -p cdk-rsx-collections --no-default-features --features principal --test principal_map --test raw_updates` | 3 Principal tests passed; derive fixture has 0 tests | [Principal only](evidence/feature-gates-collections-principal-only.log) |
| `cargo test -p cdk-rsx-collections --no-default-features --features derive --test raw_updates` | the raw-update regression passed | [derive enabled](evidence/feature-gates-raw-updates-derive.log) |
| `cargo test -p cdk-rsx-store --no-default-features --features principal --test principal_layout --test principal_fields` | both derive fixtures compile with 0 tests | [Store isolation](evidence/feature-gates-store-principal-only.log) |

All four commands exited 0. Zero failures or ignored tests were reported. The
zero-test fixtures demonstrate feature exclusion, not behavioral coverage; the
derive-enabled raw-update command confirms that the regression remains active.
The already completed parent phases were not repeated. These targeted receipts
do not replace the parent's final integrated native gate.

[Receipt hashes and command details](evidence/feature-gates-qualification.json)
pin the changed file, inspected Principal fixtures, error excerpt and logs.
Only trailing blank lines in native text logs were normalized for versioning.
