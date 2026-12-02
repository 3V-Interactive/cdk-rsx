# CDK RSX CLI

`cdk-rsx` creates a canister project, builds installable Wasm and IC Wire
clients, finds documentation for resolved SDK packages, and installs their
agent skills. Its upgrade preflight checks the compiler policy recorded on
completed build artifacts.

Install the CLI through Cargo with stable Rust 1.100 or newer. Use the version
that matches the app's SDK release. The CLI selects the pinned nightly when
building canisters. Run `cdk-rsx new --help` for packaged examples and
`cdk-rsx --help` for commands and flags.
[Agent quickstart](../cdk-rsx/docs/consumer.md#agent-quickstart) ·
[Build compatibility](../../../docs/compatibility.md)

For host tools that use the generic IC Wire codec, `cdk-rsx tool wire-runtime-js`
exposes the [Wire runtime exporter](../cdk-rsx-wasm/README.md).
