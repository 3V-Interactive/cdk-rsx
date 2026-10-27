# OwnedRecord ownership cleanup

Implemented directly in `/dev/shm/newstack-takt-ux-20261027/integration/cdk-rsx`.

`cdk-rsx-collections-derive` now owns the `OwnedRecord` proc macro. Collections
depends on that local package and reexports it through the existing normal
`cdk_rsx_collections::hylix::OwnedRecord` API. The Hylix engine and its derive
crate no longer export or implement `OwnedRecord`; no compatibility alias remains.
Engine `Codec` and `HylixValue` derives are unchanged. Engine `RecordSelf` and
the syn `visit-mut` feature remain necessary for Codec field projections.

The moved macro, expansion and required helper source are identical to the
original source. Generated guards, generic bounds, Self substitutions, empty
record handling, owning-field transfer order and rejection diagnostics remain
unchanged. No persisted representation or runtime check changed.

Collections' build policy now includes the new derive crate's Cargo manifest
and source, so its generated owning-field interpretation remains source-qualified.
The engine policy continues to cover engine derives without collection-only code.
Collections, Hylix and the new derive crate have crate-specific ownership notes.

Root integration owns the workspace member and all lockfiles. New package
dependencies are proc-macro2 1, quote 1 and syn 2 with full and visit-mut.

Static review: exact source comparison succeeded; the engine source differs
only by removal of the OwnedRecord block; targeted `git diff --check` passed.
No Cargo commands, builds, behavior tests, cache operations or commits were run
by this lane. Root's single gate should exercise the existing Collections
hylix_named ownership/conversion coverage and documentation links.
