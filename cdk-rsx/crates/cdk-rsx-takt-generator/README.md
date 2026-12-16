# cdk-rsx-takt-generator

Compile format-1 `.takt.json` graphs into typed Rust and source maps. Handwritten
`memory/vN.rs` owns the complete persisted contract and derives
`cdk_rsx_takt::Progress` on its carrier. JSON lists stage names; payload types
come from that enum. Every prebuilt `Operation` node declares `Input` and `Output`.

Register graphs in `build.rs` with compiler-tracked source contents:

```rust
use cdk_rsx_takt_generator::{build_workflows, workflow};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    build_workflows([workflow!("src/workflows/local/local.takt.json")])?;
    Ok(())
}
```

Registration resolves relative JSON modules in the inferred Rust workflow scope;
`.scope(...)` and `.module(alias, path)` handle explicit layouts and shared aliases.
In the workflow module, `cdk_rsx_takt::workflow!("local")` includes the generated
definition from `OUT_DIR`.

In an app, use `cdk-rsx takt` to select the generator from the locked
build dependency. The underlying `takt-gen` binary provides `check DOCUMENT.takt.json`,
`check-project --manifest-path Cargo.toml [-- CARGO-CHECK-ARGS...]`, and
`scaffold DOCUMENT.takt.json [--scope crate::workflows::name]`. Project checking
compiles Rust and maps generated errors to JSON; scaffolding preserves existing
files and leaves complete schemas and adapter choices to the author.

See [Takt authoring](../cdk-rsx-takt/docs/authoring.md) for commands, file roles
and compiler-check boundaries, and [RRT](../../../docs/orchestration.md) for lifecycle guidance.

## Export workflow proof inputs

Run the app's locked generator from the package directory. Choose a new or
empty directory for each export.

```sh
takt-gen proof src/workflows/send/send.takt.json target/send-proof
```

Mirror any build script overrides with `--scope crate::workflows::send` and
`--bindings bindings.json`. The latter accepts a RustBindings object such as
`{"modules":{"R":"crate::shared::rules"}}`. Tools can also call
`Workflow::proof()` followed by `write_proof(directory, &proof)`.

* `workflow.json` maps zero-based node IDs and obligations to JSON pointers,
  one-based source positions and Rust paths. Its BLAKE3 digests cover the
  source, Rust output and generated line map. Match all three and the module
  bindings against the active Cargo build's `CDK_RSX_TAKT_REGISTRATION_*`
  entry. Old registrations can remain on disk after a build script changes.
* `WorkflowData.tla` contains ordered states, edges and policies. In TLA+
  strings, percent, double quote, backslash, control and non-ASCII bytes use
  `%HH` escapes. Durations and retry counts use decimal strings. Import the
  module from a separate app specification to add app invariants.
* Each `checks` entry names a TLC configuration. The safety check must finish
  without errors. A witness or mutant must violate its exact named invariant.
  An unreachable witness leaves the requested coverage open.

The finite model starts at an unknown remote outcome and checks one retry
decision. It considers all participant safety modes and possible Rust expiry
values. It uses the first rule for an unknown outcome and distinguishes an
available budget from an exhausted one. The model varies the due time and
actual wake around the expiry boundary. It does not evaluate Rust predicates,
derive entry reachability, calculate absolute backoff times or execute peers.
Opaque policy values appear under `unsupported`. A peer claiming idempotency
must preserve the same operation identity and receipt through the last
possible delivery, including a request sent just before expiry and delivered
later. Supply evidence for those obligations separately.

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
