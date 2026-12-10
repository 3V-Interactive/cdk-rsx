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

The TypeScript outputs support `erasableSyntaxOnly`. The builder expands the
pinned IC Wire codec's constructor parameter properties into explicit fields
and assignments without changing the codec logic. To check a complete generated
client with TypeScript 5.9.3, run
`node tests/generated-client.mjs /path/to/cdk-rsx-wasm /path/to/typescript/lib/tsc.js`
from this crate with Node.js 24 or newer.

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../docs/README.md).
