# cdk-rsx-takt-generator

Validate format-1 `.takt.json` graphs and generate typed Rust definitions plus
source maps. JSON selects application-owned memory/data/error declarations;
generated ports alias those declarations. The generator owns no saved layout.

Use `build()` from an application's build script and include the generated file
from `OUT_DIR`. The `takt-gen` binary also exposes `check` and `generate`.
The generated code targets the current scoped `cdk-rsx-takt` APIs only.
Validation rejects duplicate decoded keys, unknown schema fields, invalid graph
edges, incompatible ports and unused target bindings. Rust compilation checks
actual carriers and operation connections.

Tests retain the frozen source validation corpus and deterministic source maps.
All seven Fourcans graphs are regenerated from their original JSON. Source
changes are tracked by Cargo content/checksum freshness and explicit build inputs.
See [RRT](../../README.md) for lifecycle and memory-contract boundaries.
