# Generated view constructor diagnostic

A `MemoryContract` field named `__from_bound` previously generated a field getter
with the same name as the generated view constructor. Rust rejected the duplicate
methods. The derive now rejects that field during expansion with:

> memory field `__from_bound` collides with the generated view constructor; rename the field

The diagnostic points at the field name and also handles `r#__from_bound`. This
only improves a contract that already failed to compile; valid contracts produce
the same generated API and runtime code. There is no runtime check or persisted
format change. One permanent compile-fail case was added beside the existing
generated-setter collision case in `check-codec-contracts.py`. Its location does
not overlap the upgrade lane's generic adapter fixture changes.

Focused actual-build verification passed using the pinned compiler and warm
`target/codec-contracts` cache: the permanent negative fixture and raw-identifier
variant both fail with the exact rename message, without E0592. The checker's
existing valid private-child service program compiles and runs its generated
constructor, field write and read assertions. The derive crate's formatting check
and `git diff --check` pass. No broad suite or Wasm build was rerun for this
compile-time-only change.

```sh
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export CARGO_TARGET_DIR="$ICRUSTMEM_VER1/target/codec-contracts"
python3 research/experiments/2026-10-17-store-next/lifetimes/verify-constructor-diagnostic.py \
  /path/to/a/new/output-directory
```

The verifier uses actual `cargo build`, not `cargo check`, for failures and
`cargo run` for the existing valid control, with an explicit host target, jobs 6,
incremental 0 and dev/test debug 0. Final source pins, compiler, fixture source,
stdout/stderr and result codes are in `evidence/constructor-diagnostic-final/`.
Terminal blank lines were trimmed from the committed stdout/stderr files;
diagnostic content is unchanged.

The first verifier setup attempt failed before SDK compilation because its
temporary manifest had no target when generating the lockfile. The harness now
creates `src/main.rs` before that command. Its compiler receipt remains under
`evidence/constructor-diagnostic-setup-failure/`; this was test harness setup,
not a failed SDK behavior test.
