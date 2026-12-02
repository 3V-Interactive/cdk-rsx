# CDK RSX CLI

`cdk-rsx` creates a canister project, builds installable Wasm and IC Wire
clients, finds documentation for resolved SDK packages, and installs their
agent skills. Its upgrade preflight checks the compiler policy recorded on
completed build artifacts.

Download the native CLI from the matching SDK release or install it through
Cargo with the pinned Rust nightly. Use the version for the app's SDK release.
Run `cdk-rsx new --help` for packaged examples and `cdk-rsx --help` for
commands and flags.
[Agent quickstart](../cdk-rsx/docs/consumer.md#agent-quickstart) ·
[Build compatibility](../../../docs/compatibility.md)

For host tools that use the generic IC Wire codec, `cdk-rsx tool wire-runtime-js`
exposes the [Wire runtime exporter](../cdk-rsx-wasm/README.md).
