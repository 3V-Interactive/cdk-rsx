# Canonical Wasm artifact tools

`cdk-rsx-wasm`

Validates and prepares SDK Wasm artifacts, checks compatibility metadata, and
exports origin information. The [canonical builder](../../../docs/building.md)
uses the matching tool to prepare startup, validate the Wasm, and generate
Wire artifacts before installation.

Run `cdk-rsx-wasm wire-runtime-js OUTPUT_DIRECTORY` to generate the generic
Wire adapter and codec for host programs. It exports `.mts` sources and uses
Node.js 24 or newer to produce the matching `.mjs` modules. The `wire-runtime`
command exports the TypeScript sources alone.
For a typed interface, `wire-bindings INTERFACE.json CLIENT.ts --javascript`
also produces the client-specific JavaScript runtime and codec.
Leave `#`, `?`, `%`, tabs and line breaks out of the filename stem so Node
and TypeScript resolve the generated module imports to the same files.

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../docs/README.md).
