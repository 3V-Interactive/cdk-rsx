# Canonical Wasm artifact tools

`cdk-rsx-wasm`

Validates and prepares SDK Wasm artifacts, checks compatibility metadata, and
exports origin information. The [canonical builder](../../../docs/building.md)
uses the matching tool to prepare startup, validate the Wasm, and generate
Wire artifacts before installation.

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../docs/README.md).
