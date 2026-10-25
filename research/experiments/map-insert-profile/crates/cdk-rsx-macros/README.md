# cdk-rsx-macros

Part of cdk-rsx: wasm64 canisters with Store persistence.
See [the fork guide](../cdk-rsx/README.md) and [source provenance](../cdk-rsx/UPSTREAM.md).

`#[query]` and `#[update]` generate typed IC entrypoints, including their wasm64
compilation boundary. Applications do not wrap methods in architecture `cfg`
blocks. Native builds still validate macro arguments and signatures, but omit
endpoint bodies; exercise ordinary domain functions natively and check transport
functions through actual wasm64 builds and PocketIC.
