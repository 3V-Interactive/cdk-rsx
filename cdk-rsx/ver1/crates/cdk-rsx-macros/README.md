# cdk-rsx-macros

Part of cdk-rsx: wasm64 canisters with Store persistence.
See [the fork guide](../cdk-rsx/README.md) and [source provenance](../cdk-rsx/UPSTREAM.md).

`#[cdk_rsx::root(state = App, init = install, restore = reopen)]` marks
`pub mod memory`. It generates app storage, scoped `read`/`with` accessors,
the rooted catalog and lifecycle exports. Construction, conversion and service
binding remain owner code; domain drain/shutdown callbacks and additional
transient roots are explicit. See [conventions](../cdk-rsx-store/docs/authoring.md)
and [upgrades](../cdk-rsx-store/docs/upgrades.md) for complete authoring rules.

`#[query]` and `#[update]` generate typed IC entrypoints, including their wasm64
compilation boundary. Applications do not wrap methods in architecture `cfg`
blocks. Native builds still validate macro arguments and signatures, but omit
endpoint bodies; exercise ordinary domain functions natively and check transport
functions through actual wasm64 builds and PocketIC.
