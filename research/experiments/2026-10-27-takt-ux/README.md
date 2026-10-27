# Takt authoring improvements

The selected design keeps JSON as graph owner and complete handwritten
`memory/vN.rs` contracts as persisted-type owners. The
[current authoring guide](../../../docs/takt-authoring.md) describes the API.

The implementation replaces duplicate payload and build-script port maps with
compiler-proven projections from `#[derive(Progress)]`. JSON still names its
stages and declares each operation's input/output. Conventional registration
resolves actual module paths, and Cargo checks the generated definition against
handwritten rules, operations and memory. Scaffolding creates missing drafts;
it never invents a stored schema or overwrites application source.

The diagnostic driver runs the application's real Cargo check. It maps verified
generated spans back to JSON locations and retains rustc's details. Source,
map and output hashes prevent stale maps from inventing locations. Declared
Operations names are resolved, while the actual concrete implementation is
checked through generated Bindings; the name declaration alone does not prove
an arbitrary generic family. Type checking cannot establish a custom size
estimator's purity or truthful bound.

## Evidence and boundaries

- [Carrier design](carrier.md), [registration](registration.md),
  [compiler validation](validation.md), [source/IC review](ic-review.md).
- [Original inputs](source-inputs/): archived upstream corpus and independently
  pinned pre-change Fourcans graphs, build registration and memory contracts.
  Active Rust fixtures are explicitly adapted inputs, not byte-identical
  upstream fixtures.
- [Source verifier](verify_authoring.py) compares ordered graph semantics and
  exact permitted memory-token changes against those original bytes. Its
  negative mutations check that reordered states, branches, policies, changed
  handlers, schema fields or operation ports are rejected.

The new metadata, type witnesses, registration and diagnostics execute during
builds. The runtime include macro expands to the existing generated module.
No runtime schema registry, reflection table, compatibility format or migration
adapter was added. Compiler/native tests and source equivalence are separate
from actual IC execution; fresh matched Heavy16 evidence is recorded in the
[benchmark report](../../benchmarks/heavy16/bench-2026-10-27-takt-ux.md).

Integration surfaced fixture declaration omissions and outdated compiler
snapshots. These were corrected after checking their actual diagnostics; a
failing generation or compiler test was not treated as a benchmark result.
