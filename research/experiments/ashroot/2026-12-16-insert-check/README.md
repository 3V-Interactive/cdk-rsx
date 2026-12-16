# Checking coordinated inserts before history admission

Source review started at harness `2bec26c64e677e4d5bebfcafc2ac4a2e14d67713`,
SDK tree `c9c1108afbc944f8595b7c4b29b1d6140e6a4f71`. The original
[database](../../../../cdk-rsx/crates/cdk-rsx-ashroot/src/database.rs)
checks each scalar insert during mutation. Calling the prefix writer during
preparation would publish the first valid row even if the second row
violated a unique constraint. Checking each candidate independently against
old storage would miss two new rows claiming the same key.

Use the existing database read gate and
[typed index preparation](../../../../cdk-rsx/crates/cdk-rsx-ashroot/src/index.rs).
For a single row, the normal insert check suffices. For several rows, retain
the new identities and typed deltas transiently. Run batch validation over
these deltas with no old identities marked for removal. A same-table parent
must already exist, be the current row, or precede the dependent row. This
preserves the order needed by subsequent scalar inserts.

The check borrows inputs and never publishes or reserves state. The private
owner groups all inserts that share constraints. Separately checked plans
can still collide. Recheck through normal writes and trap on an unexpected
failure after admission. Neither preflight nor the SDK's scalar proof covers
arbitrary application index semantics or general transactions.

## Review and checks

`Database::check_inserts` is the only addition to `database.rs`. Removing the
method and its documentation reproduced the original file byte for byte.
The [owner rebuild pin](../../../../verification/tools/ashroot_rebuild_owner.toml)
now tracks SHA-256
`798dbd2c2888c155a49e3e3238060edf5af4db465b6f4e220497bf038b6163c5`.
All 132 selected fragments and the canonical verification Rust source
remained identical. The 69 Ashroot verification tooling tests passed.
This confirms the existing extraction. It supplies no new solver result
for coordinated inserts.

All 116 Ashroot tests passed with `--all-features --locked --offline`.
Coverage includes a pair that passes separately and fails together, a stale
plan refused by the ordinary writer, ordered self-references and custom
spatial validation. Hylix kept both scoped inputs alive through rejection.
Minima allocated no blocks during the read checks. The default-feature
build check, locked metadata and crate formatting passed.

The local changes were tested alongside other SDK development at the base
above. Before and after the final run, the 19 local Cargo dependency tree
packages including Ashroot, plus the SDK workspace manifest and lock,
covered 290 files. SHA-256 of sorted repository-relative `sha256sum` lines
in path order was
`52b89317d1f2c26339921670840a29b06625ccf4274c447251e5e79a1c532386`.
This includes tracked and non-ignored untracked files. No Wasm cost or
upgrade compatibility claim follows from the native tests.

## Differential checks

The [mutation](../../../../tests/fuzz/src/targets/ashroot_mutations.rs)
and [relationship](../../../../tests/fuzz/src/targets/ashroot_relations.rs)
streams now check proposed groups of up to three rows against sequential
inserts on a disposable model. They audit the original state after both
acceptance and refusal. Multiple conflicts can surface in a different
order. In particular, a missing parent can precede a collision between
two new unique keys, which the batch checks after per-row validation.
The comparison therefore checks admission and the allowed refusal kinds.

The tests committed in `d8e2f2ac0be91e0b3beca081661cb24d0b52fc81` used
SDK tree `59ec4809b81fc2e9929eca7eb3e088faf4a261bd`. Both targets
passed their new seeds and 17,408 generated cases each
across two fixed seeds in optimized native builds. Migration passed a
64-case smoke check. These were deterministic runs. No coverage-guided
or sanitizer campaign was performed.
