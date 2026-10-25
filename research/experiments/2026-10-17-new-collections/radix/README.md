# RadixMap candidate

New collection sources, not a replacement BTree wrapper. No canonical files are
changed by this directory. Integration copies these files into the collections
crate and owns central module/binding registration:

- `src/radix.rs` → `ver1/crates/cdk-rsx-collections/src/radix.rs`
- `src/binding/radix.rs` → `ver1/crates/cdk-rsx-collections/src/binding/radix.rs`
- `tests/radix.rs` → `ver1/crates/cdk-rsx-collections/tests/radix.rs`

The generic public Store constant `PRIVATE_SLOT_ALIGNMENT = 8` is supplied by the
integration overlay and used as a compile-time tagging proof. No Store dependency
on RadixMap or privileged access path is added.

Design/research: `research/2026-10-17-radix-map.md`.

Status: independent source review passed for the exact hashes in `manifest.json`;
15 native tests and both compile-fail doctests passed in the central integration
workspace. Explicit static fixtures also verified the intended E0080 bound
assertions. Wasm execution qualification remains pending. Native output is in
`../integration/native-collections.log`, `native-doctests.log`, and the two
`static-radix_*` logs. Use the integration
owner's single assembled workspace; do not launch per-author builds or mutate
canonical source while the optimization measurement owner holds it.
