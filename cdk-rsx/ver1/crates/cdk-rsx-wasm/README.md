# Canonical Wasm artifact tools

`cdk-rsx-wasm`

Validates and prepares SDK Wasm artifacts, checks compatibility metadata and exports origin information. This build-host package is not published. Applications use the canonical builder described in [building](../../../../docs/building.md); it owns startup preparation, validation and Wire artifacts rather than deploying raw Cargo output.

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../../docs/README.md).
