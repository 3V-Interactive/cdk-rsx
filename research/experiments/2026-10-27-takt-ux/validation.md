# Takt authoring validation and source diagnostics

Source work starts at Newstack `0363af02`. This lane changes the RRT and RRts
generator crates only; the root integration owns application/fixture input
migration, derived carrier metadata, build registration, regenerated artifacts
and all execution. The SDK and neighboring Motoko repositories remain read-only.

## Current authoring contract

`Progress` is an ordered, unique JSON array of enum variant names. The selected
version-owned enum supplies payload types through the build-time `Progress`
derive's sibling metadata module. For example, `Types.Data = M.v1.Progress` and
stage `Request` emit
`<Progress as M::v1::__takt_Progress::Request>::Payload`. The exhaustive carrier
match remains: extra variants, missing variants and missing derive metadata
must fail Rust compilation. Generated code does not own a second carrier enum
or stored layout.

Prebuilt `Operation` nodes declare `Input` and `Output` directly. Emission derives
each operation method's associated stage types from those declarations and
rejects reuse of one method with conflicting node kinds/stages. `RustBindings`
contains only module aliases; the separate operation-port map is removed.
No prior object-shaped `Progress` or operation-port binding mode is retained.
The definition fingerprint domain/algorithm are unchanged, but these changed
authoring inputs deliberately produce new signatures.

## Rust reference checks

Every declared module still produces a Rust import. `Types.Operations` now also
produces an erased import of its complete name. This proves name resolution and
accessibility, without instantiating a scoped/generic Operations family. It does
not prove that the declaration is a type or force the concrete supplied `Ops`
to belong to that family; the actual `Workflow<Ops>` still requires the generated
`Bindings` implementation and statically typed connections.

A private, uncalled method type-checks symbolic `Defaults`, every default retry
predicate/backoff, and `Coordination.Reactor`, even when there is no task or every
task overrides that default. It also declares any required scoped dependencies.
Numeric backoff overflow is rejected during generation even for unused defaults.
Existing used handlers, requests, replies, routes, contracts, bounds and
inspection functions continue to resolve through their actual generated uses.

Scoped method declarations retain their originating JSON pointer. Their first
signature is authoritative and rustc checks every use; projections for different
stage names may resolve to the same concrete payload. Async remote handlers
explicitly type-check each declared output before the existing successor type
check. No textual comparison attempts to decide Rust type equality.

These witnesses add no execution path, parser, type registry, persisted metadata,
timer, participant call or dynamic source-known check to the canister. Policy
safety, deadline handling, remote identity, certainty and physical/logical call
accounting code is preserved.

## Author-facing commands

`takt-gen check DOCUMENT.takt.json` remains the language/schema/graph check.
`takt-gen generate DOCUMENT.takt.json RUST-BINDINGS.json OUTPUT.rs` remains useful
for inspecting target generation. Both print source filenames, JSON pointers
and line/column locations for graph errors.

`takt-gen check-project --manifest-path Cargo.toml [-- CARGO-CHECK-ARGS...]`
invokes Cargo check with its normal application build script. Registration owns
generation, so authors do not repeat the JSON, module bindings or output path.
Cargo flags such as target/features/offline/locked may be passed after `--`.
The command owns Cargo's JSON message format and preserves Cargo failure.

`takt-gen scaffold DOCUMENT.takt.json [--scope crate::workflows::name]` exposes
the registration lane's scaffold plan and create-only writer. Existing files
are reported and preserved. Scope inference uses a relative `src/...` document;
other layouts supply `--scope`.

## Mapping and freshness

The deterministic `*.rs.map.json` remains the existing generated-line to JSON
pointer array. A separate ephemeral `*.rs.source.json` records the canonical
document path plus BLAKE3 hashes of the source JSON, generated Rust and map.
The descriptor is written last. Remapping requires all three hashes to match,
so an edited same-size source, replaced generated file or altered map cannot
borrow a previous source location. These descriptors contain absolute local
paths and must be ignored rather than committed as fixture snapshots.

The build-only source-location index understands decoded JSON keys, pointer
escaping, arrays and Unicode columns; missing properties use their nearest
present parent. It does not replace strict parsing or validation. Syntax
failures use serde_json's line/column. Rustc primary, secondary, child and macro
expansion spans are mapped when a matching descriptor exists. Original rustc
rendering, notes and suggested fixes remain available. Handwritten Rust and
missing/stale descriptors keep rustc's own source locations.

## Verification scope and integration handoff

This lane ran rustfmt parsing/formatting and `git diff --check`. It did not run
Cargo, tests, Wasm compilation, PocketIC or benchmark commands. Added source
tests cover stage arrays/projections, conflicting operation declarations,
previously omitted references, decoded source locations, macro/child source
maps, retained compiler notes and stale source/code/map rejection. Existing
behavior/deadline/compiler tests remain in place for the root execution owner.

Before compiling, integration must export the new `diagnostics`, `Workflow` and
registration APIs, migrate active JSON/binding inputs, add the enum derives and
regenerate all generated Rust/maps and trybuild diagnostics. Adapted upstream
corpora use `adapted-projects.json` and `adapted-validation.json`; original
source captures are archived separately, with provenance preserved. The prior
fixed fingerprint vector was tied to the removed authoring shape and is removed;
formatting/order/policy/target sensitivity checks remain.

Root qualification should include actual failing project checks for a missing
Operations leaf, taskless symbolic default, overridden missing/wrong-signature
retry predicate, and unused missing/wrong-trait coordinator. Freshness checks
must retain the separate same-size/older-mtime Cargo content-tracking regression.
No native, IC or performance result is claimed by this source change.

## Source-review followup

Review caught one dispatch associated-error declaration that still inserted the
old string value into the new source-aware method map; it now uses the shared
method helper and retains its `Dispatch.Submit` pointer. Typed planner/reply
annotations also enforce `RemotePlan<RequestType, DeclaredOutput, Error>`,
`DispatchPlan<ActionType, DeclaredOutput, Error>` and each declared callback
`Reply<DeclaredOutput, Error>` before successor mapping. A typed endpoint alone
did not constrain the separately encoded arguments of a module-valued planner.
These annotations resolve that source-known schema gap without changing the
saved bytes or effect path. Root owns compilation and regenerated fixtures for
this followup as well.
