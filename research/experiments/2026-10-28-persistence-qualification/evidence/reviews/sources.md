# Frozen sources for actual compatibility qualification

Frozen UTC: `2026-10-28T22:35:08.528282+00:00`. These are source fixtures, not build or lifecycle results. Root owns all builds and runtime qualification. No Cargo, rustc, server or cache command was run while preparing them.

The campaign root is `/dev/shm/newstack-compat-qualification-20261028`. Each fixture has its own `tests/Cargo.toml`, `tests/Cargo.lock` and complete `tests/canisters/` copy from the primary harness. The baseline copy contains 113 files and 186,049 bytes. No target, tmp, artifacts, node_modules or cache content was copied. All fixture feature selections are `[]`; package feature declarations and Cargo manifests/locks are byte-identical. Copies were compared with the primary before and after copying to reject concurrent source changes.

## SDK snapshots

- Baseline: `/dev/shm/newstack-compat-qualification-20261028/baseline/cdk-rsx`, detached commit `84bfeb47f509230d073338d75b64bf7e91497359`, Git tree `c760c3e193f6b6d5760bba9272178a1ba313558d`.
- Candidate: `/dev/shm/newstack-compat-qualification-20261028/candidate/cdk-rsx`, detached commit `babd5999c0cffce868fbbd2541b264351cf6fa9d`, Git tree `378d65ae0b836d11b65367bdf1e432cfdfceff02`.
- Both worktrees have ignored `ver1/.rustup` and `ver1/.cargo-home` symlinks to the primary physical directories. Preparing the links neither modified nor copied either cache.
- Layout, meaning and trap each have a sibling `cdk-rsx` symlink whose literal target is `../candidate/cdk-rsx`.

The candidate changes exactly one line in `ver1/crates/cdk-rsx-engine-nyxus/src/allocator.rs`: `NonNull::slice_from_raw_parts(pointer, size)` becomes `NonNull::slice_from_raw_parts(pointer.cast::<u8>(), size)`. The helper argument is already `NonNull<u8>`; this identity cast preserves its pointer, provenance and length and performs no memory access. The pinned core implementation supports this source-level equivalence. Actual artifact/codegen and KEEP qualification remain root-owned. The selected Nyxus SDK leaf and the conservative tooling/compiler closure both include this source, so their raw fingerprints must change and require explicit candidate-context qualification. Physical and application owner checks are untouched.

Candidate patch: [source-patches/candidate-nyxus-cast.patch](source-patches/candidate-nyxus-cast.patch), SHA-256 `38c2ef0405c4bd243680856978132d109e1026f16f5a33bfcad2e71cb708a1ec`.

## Independent application negatives

| Fixture | Frozen tests tree SHA-256 | Changes from baseline tests |
| --- | --- | --- |
| baseline | `9ba94d0297f70bba484e59a395155a5b0c623ed3e294df73ec159272e464bacd` | unchanged harness copy |
| candidate | `9ba94d0297f70bba484e59a395155a5b0c623ed3e294df73ec159272e464bacd` | unchanged harness copy |
| layout | `1375568ef51913c11f8298fb0b812b128f71772299cb33995cb628ca23084e21` | payloads/memory/v1.rs, payloads/mod.rs |
| meaning | `3cedbcf40c3c6691593d73af80772aa1f19f3868eba1f28fa0072d32dafa7cd2` | payloads/memory/v1.rs |
| trap | `d34b6896182dde9585f5dafc9f15a8e701cb06b243abebb47ee6e81de0d9d3e8` | lib.rs, root/mod.rs |

- `layout`: payload memory `revision: u64` becomes `u128`; the DTO getter casts back with `as u64`, and the bounded rewrite salt is assigned using `salt.into()`. Existing zero initialization fits. This intentionally changes the payload representation and owner declaration, without a migration.
- `meaning`: only the payload memory dependency's ordinary branch changes from `[0xe0; 32]` to `[0xe2; 32]`. No fields, features or layout declarations change.
- `trap`: the existing trap-restoration function and root restore trap branch use always-true `#[cfg(not(any()))]`; the ordinary successful restore return uses always-false `#[cfg(any())]`. All memory files remain byte-identical. The existing restoration function mutates both engines before trapping, so the gate can test rollback of the complete old image.

Each negative has a separate tests tree and patch under [source-patches](source-patches/). All changed-file sets were checked exactly against the lists above. Baseline and candidate tests hashes are equal. Both SDK tracked worktrees were clean after the candidate commit. Source files are frozen after this note; build outputs do not authorize source mutation.

The complete per-file byte counts, hashes, tree digest recipe, source roots, SDK trees, toolchain symlink destinations and patch hashes are in [source-hashes.json](source-hashes.json). That manifest records the primary harness commit only as provenance; its per-file hashes identify the actual copied fixture bytes, including any primary working-tree edits.
