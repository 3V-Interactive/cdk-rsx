# Initial typed-header cache qualification

Eight tests passed against the staged candidate and the same eight passed against
registry Candid 0.10.38. The registry build disables only the candidate cache API
assertions; its byte, value, error, reentrancy and dynamic-schema checks remain.
Both builds enable Candid's default features plus `value`.

The candidate was tested before activation using explicit Cargo patch overrides
to `artifacts-header-cache-work/check/candid` and its derive snapshot. It includes
the staged header cache and the other source changes listed in
`source-receipt.json`. This is a source-specific native result, not a claim about
all later combinations of the decoder and cache experiments.

`source-receipt.json` records exact commands, compiler identity, package features,
upstream VCS provenance, all Candid/derive Rust source hashes and probe hashes.
The test-output logs contain the successful results. The registry log omits the
initial compiler prelude captured before the command yielded.

The tests cover:

- Exact fresh-builder bytes for recursive and borrowed arguments through owned
  and reference helpers, including changed values across hits.
- Custom argument encoders with changing arity, which remain uncached.
- Type, value and writer failures without publishing an absent header; failed
  values after population leave the completed entry usable.
- Reentrant value callbacks, plus writer callbacks that encode the same tuple
  key during first publication and hits.
- Exact retained header counts and bytes for primitive and empty tuples.
- Dynamic `IDLValue` encoding and explicitly uncached runtime-dependent schemas.

The private target directory was used to avoid the endpoint-build target and is
discardable. The ordinary scripts in this probe run against the active vendored
candidate and unpatched registry baseline. They should be rerun after source
changes. No Wasm size, IC instructions, query persistence, rollback, or total
memory-residency claim follows from this native qualification.
