# Concrete compiler admission and declaration helper

Source diagnosis on 2 November 2026, using SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b` and its pinned reflection compiler.
This records a compiler integration constraint, rather than a change to the SDK
memory rules. No SDK source or source pin changed.

## Observed failures

An ordinary generic Rust implementation can type-check while the reflection MVP
cannot discover its complete declaration witness. Two independent cases appeared:

1. A persisted marker constrained by an associated equality, such as
   `S: TableSpec<Backend = Nyxus>`, was not discovered as an admitted module.
2. A monomorphic parent child field containing a schema-associated projection
   stayed unresolved during physical ownership traversal. Wrapping that field in
   a nominal alias/carrier with a projected default did not resolve it.

Replacing the full owning graph with a summarized certificate, manually approved
digest or empty children would discard the very protection Ashroot needs. None
of those workarounds was selected.

## Selected normalization

Backend memory declarations carry concrete row and index-state types as actual
generic parameters: `DeclaredMemory<Schema, Rows, IndexState>`. The user-facing
alias computes those types through ordinary Rust. The marker's declaration has
no associated equality bound. Physical traversal still visits all actual stored
fields and collection allocations.

The database marker similarly carries its actual child group as a generic
parameter, with the closed table tuple as its default. The application parent
uses a generic owning group and generic memory declaration. At instantiation,
the compiler normalizes the real children before traversing their ownership.

`ashroot::memory!` hides only this repetitive declaration pattern. Its named
fields expand to real `ChildSlot<ActualMemory>` fields; `ModuleChildren`
delegates every field exactly once and `CatalogGroup` keeps full field traversal.
The root declaration includes both application dependencies and the Ashroot
implementation policy. Its module `KEY` forwards the SDK's associated constant
with the same owner-private visibility. Applications continue to use
`Actor<Memory>` and named `.fleet.attach/reference/take` operations.

The helper adds no dynamic registration, persisted executable address, runtime
schema discovery, memory access waiver or altered lifecycle semantics. Existing
raw SDK declarations remain unchanged. An application may spell the equivalent
generic SDK declarations by hand.

## Verification

The isolated diagnostic discovered all six modules of the four-table native
database and evaluated a nonzero root catalog digest with the complete owning
graph. The actual [table integration suite](../../../../cdk-rsx/ver1/crates/cdk-rsx-ashroot/tests/tables.rs) then compiled
and passed twelve tests with the helper, including the six-module catalog and
ordinary indexed/related writes. The native leaderboard example also installed
and ran with a caller-buffer top-100 query. Later backend/index additions and
actual-target qualification must retain those checks.

A separate test-only `Option<u64>` row field subsequently failed the SDK's native
enum admission rule. That was a real representation rejection and was replaced
with an explicitly tagged nullable row representation; the projection can still
return ordinary transient `Option<u64>`. Resolving the compiler normalization
problem does not make otherwise unsupported persisted layouts admissible.

Diagnostic attempts and compiler outputs were retained locally under
`ashroot/tmp/reflection-audit`; runnable integration tests are the maintained
regression evidence. No old absolute-path build receipt is treated as a fresh
artifact qualification.
