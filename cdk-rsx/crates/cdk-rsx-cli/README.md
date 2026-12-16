# CDK RSX CLI

`cdk-rsx` creates a canister project, builds installable Wasm and IC Wire
clients, finds documentation for resolved SDK packages, and installs their
agent skills. Use `cdk-rsx build --upgrade-from <predecessor.manifest.json>`
to check the target, app package, library and resolved Cargo features before
compilation. Use `cdk-rsx upgrade preflight` to compare compiler policies on
two completed builds. [Build a supported KEEP candidate](../cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate)

Install the CLI through Cargo using the pinned toolchain for your SDK release.
The host CLI also builds with stable Rust 1.100 or newer. Run
`cdk-rsx new --help` for packaged examples and `cdk-rsx --help` for commands and flags.
[Agent quickstart](../cdk-rsx/docs/consumer.md#agent-quickstart) ·
[Build compatibility](../../../docs/compatibility.md)

For an optional dependency, pass the same Cargo features to `docs`,
`skills sync` or `skills install` as to `build`. For example, if the
`workflow` feature enables Takt, run
`cdk-rsx docs --features workflow cdk-rsx-takt docs/authoring.md`.

For host tools that use the generic IC Wire codec, `cdk-rsx tool wire-runtime-js`
exposes the [Wire runtime exporter](../cdk-rsx-wasm/README.md).
