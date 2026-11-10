# Structurally scalable schema lists

Selected design, 2 November 2026. This supersedes the initial eight-element table/index tuples. Implementation and qualification follow this research; no performance result is inferred from this design.

The user requires removal of the table/index arity limits, not raising them to another number. The representation must still provide concrete persistent fields and compile-time checks for positions, target identity, duplicate declarations and declared policy metadata.

## Selection

Use a sealed recursive type list with `Cons<Head, Tail>` and `Nil`. A public `list![A, B, ...]` type macro emits a `List<Cons<A, Cons<B, Nil>>, N>` envelope, where N is the exact source-item count calculated by macro expansion. There is no generated implementation per length and no external generator or registry. Named schema/projection declarations remain ordinary Rust or small Rust macros.

The count envelope is deliberate: ordinary const parameters can size `[Meta; N]` without enabling generic-const-expression support or relying on a new compiler capability. Library-only chain implementations build a const linked description. A const flatten function verifies its length and emits the exact array. Existing `Tables::METADATA` and `Indexes::METADATA` stay static slices, preserving the current runtime and migration consumers. A user-supplied wrong count cannot silently truncate a schema because flattening asserts exact agreement.

Persisted index state and mutation deltas are recursive pairs `(HeadStorage, TailState)` and `(HeadDelta, TailDelta)` with unit tails. This avoids tuple trait arity limits while retaining the SDK's existing concrete pair codec/ownership proofs. The type-list marker and metadata stay compile-time/transient; no table registry, erased storage pointer or callback is persisted. Root table attachments likewise recurse into existing concrete `ChildFields<Memory, Tail>` rather than storing associated projections in reflected fields.

`TableAt` and `IndexAt` recurse through `I0` and `Next<P>`. Existing small position aliases may remain convenient names, but they do not define capacity. Export `Next` and supply a count-based position macro so an author need not manually write deeply nested types. Closed chain and lookup traits are sealed; downstream code cannot invent metadata or associate an unrelated table/index with an arbitrary position.

## Static checks

For a database with N tables, validation checks every declaration and relation target against its exact type and position, checks index positions, and rejects repeated table types. Cascade cycles are allowed: the bounded runtime deletion planner deduplicates actual row identities, so it can traverse cycles and diamonds without repeated destruction. Whether a live restriction blocks an operation is a runtime fact. The earlier proposal to reject schema cascade cycles was removed after user steering widened the supported policy graph.

The checks need no graph matrix or per-table graph scratch. Duplicate-declaration validation is O(N²), and index/target checking is O(E) once exact metadata is flattened. It has no product limit; ordinary compiler memory, recursion/const-evaluation limits and the SDK's independent physical-catalog capacities remain real toolchain limits to report honestly. An empty database and empty index list are coherent base cases.

Runtime table/index identities use `usize`, matching compiled positions. A schema count must never be narrowed with an unchecked `as u16`; errors, planner identities and migration metadata must use the same representation. This is an unreleased format/API replacement, so superseded tuple-only implementations and compatibility adapters should be removed together with their fixtures.

## Integration and qualification

- Schema/index lists: replace finite tuple implementation macros with recursive chain implementations and exact const metadata arrays.
- Database owner: map `List<L, N>` to recursively composed child attachments/handles; existing `Find<I0/Next>` dispatch can remain.
- Mutation preflight: remove the fixed eight-reference staging array. Ordinary writes validate outgoing references directly through callbacks using the same synchronous Context; no foreign-check staging buffer remains. All checks still precede mutation.
- Migration: retain slice metadata, replace fixed target-count scratch with list/exact-sized or bounded dynamic structures, and preserve explicit source/target identity and ownership rules.
- Declarations/tests: use `list!` and inferred/named positions. Compile and exercise at least 17 tables and 24 indexes, including selecting indexes after eight and CRUD/query/cascade behavior involving later table slots. Test empty lists plus negative compile checks for late-position mismatch, missing target, duplicate table and cyclic cascade execution beyond the old boundary.

Native successful compilation is not a KEEP or IC performance claim. New canonical artifacts and qualified old/new lifecycle tests must identify the changed representation and exact schema closure. Raising an SDK physical-catalog capacity is a separate SDK change and is not authorized implicitly by removing Ashroot's artificial arity cap.
