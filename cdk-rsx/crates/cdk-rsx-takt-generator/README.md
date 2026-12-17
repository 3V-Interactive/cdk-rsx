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

For a `Local` state, choose a `Handler` to call a scoped application thunk,
an `Operation` to reuse a typed adapter, or a `Dispatch` recipe to select
and submit one action. The app supplies the services and authorizes the
operation. The generator does not create a Rechain history or enforce
purity. See [the handler example](../cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step)
and [dispatch recipe](../cdk-rsx-takt/docs/authoring.md#use-the-dispatch-recipe).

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

### Read the operation and participant bindings

For a remote state, `operation` identifies the prebuilt operation, handler,
native `Interface.Method` or Reactor `Endpoint`. A `Call` also lists the
request and reply mappings as separate obligations. Where available,
`generated.pointer` and `generated.lines` locate the Rust expression or
declaration in the source map. Several fields can share one recipe line.

An `ops.send` obligation with `bindingKind` set to `declared` uses the
`Types.Operations` name for navigation. Its `dispatch` field identifies
`<Ops as Bindings>::send`. The app chooses the concrete `Ops` when it builds
a `Workflow<Ops>`, and inspection uses its own `InspectionBindings`. The
implementation remains unresolved. Check the concrete thunk, owner
decisions and installed writes separately. Rust defaults or backoff values that
prevent the model from determining the retry policy appear under `unsupported`.

The canonical Wasm build evaluates each remote state's `ParticipantContract`
constant and records it in the private custom section
`icp:private cdk-rsx-takt-participants-v1`. Each record contains the 32-byte
definition signature, zero-based node ID, safety tag, evidence tag and
length-prefixed UTF-8 contract ID. Node IDs and byte lengths use little-endian
`u32`. The one-byte safety tags 0, 1 and 2 mean ReadOnly, Idempotent and
Reconcile. The corresponding evidence tags mean ReadOnly, Receipt and
Reconcile. The [CLI](../cdk-rsx-cli/README.md) matches records by signature
and node before restricting application checks to the compiled safety modes.
These records describe the declaration only. They supply no evidence of
peer behavior or of reaching that task from `StartAt`.

### Interpret the retry checks

The generic model checks one decision at a selected remote task across all
three safety modes. An unknown outcome selects the first retry rule. An
outstanding Reactor address takes a separate logical timeout transition
from `Calling` to `Blocked`, even for ReadOnly with retries remaining.
`pending` represents the address and its saved request. Manual retry is
denied while that address is live. A prebuilt Rust operation may select
its transport dynamically, so both cases remain possible in the model.
The [native fixture](tests/remote.rs) checks the saved request and address
against the engine after timeout and manual refusal.

The model varies the due time and actual wake around an optional expiry
boundary. It does not evaluate Rust predicates, calculate absolute backoff
times or execute peers. An idempotent peer must prevent another effect
through the last possible delivery. With bounded receipts, keep each one
until the receiver enforces the transaction's immutable expiry. Test a
request sent just before expiry and delivered after receipt eviction. The
sender's retry deadline alone cannot protect the receiver.

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
