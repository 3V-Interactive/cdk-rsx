# Integrity, authority and lifecycle review

Read-only design research, 2 November 2026. This is a proposed contract and an
adversarial review, not an implemented API, passing test result or performance
qualification. Only this review document was written in this lane.

## Recommendation

Build two layers: an opaque indexed table, and a small statically composed
integrity domain coordinating related tables. The domain is a real trusted
owner of the participating module attachments. Tables may keep separate private
memories and services beneath it. Static traits and explicit adapters are enough;
a small Rust declaration macro may remove repetition but is not a prerequisite.
Do not add callbacks or integrity hooks to the existing SDK collections.

The useful guarantee is conditional and precise: every successful supported
operation of a closed integrity domain leaves its primary rows, indexes and
declared references coherent. Ordinary refusals occur before the first mutation
of that operation. Internal failures during commit trap for IC rollback. This
does not sandbox arbitrary code inside the trusted memory owner or prove that
arbitrary application projection/comparison code is pure.

## Sources and existing behavior

Reviewed source identities:

| Repository | Revision | Review scope |
| --- | --- | --- |
| Harness | `b2cb4b9fb01073a3cd55131362fc226355b65853` | Current instructions and Ashroot design brief |
| SDK | `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b` | Store, bindings, memory/service macros and collection mutation surfaces |
| Neighboring Motoko Ashroot | `4f38466b3cef32c41e157383b2001921a531b771` | Clean tracked working tree; source and tests read only |

The SDK Nyxus Map intentionally dereferences mutably to BTreeMap and supports
mutable iteration. See
[collections.rs](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs),
lines 43–95. Wrapping only `insert` and `remove` cannot observe inherited
`entry`, `get_mut`, `iter_mut`, `retain`, `clear`, `append`, `split_off` or
`IntoIterator for &mut Map`. The Hylix Map likewise exposes edits and structural
operations in
[map.rs](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/hylix/map.rs),
lines 474–548 and 693–725. These APIs are appropriate below Ashroot and must not
be exposed through its public table surface.

Store already supplies one root, accounted child attachments, generation and
binding-epoch checks, and synchronous frame loans. A copied ModuleRef does not
own or pin a module. Detaching an owner can invalidate all transient table
bindings at frame end. See
[Store children](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/src/children.rs),
[Store scope](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/src/scope.rs) and
[binding tests](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/tests/binding.rs).
`execute_write` finalizes even when its callback returns Err; Ashroot must not
interpret Err as rollback.

The neighboring Motoko implementation is useful behavioral evidence:

- `ashroot/src/table_ops.mo:10–23` explicitly preserves the successful batch
  prefix and stops at the first ordinary error.
- `generator/gen_aggregate.ts:800–900` checks direct restrict rules before
  destructive policies and traps on nested cascade/set-null errors.
- `generator/gen_schema.test.ts:590–658` rejects self/multitable all-cascade
  cycles and permits cascade diamonds independently of relation declaration
  order.
- `SPEC.md:884–901` documents the same single/bulk and message-segment failure
  boundaries. Its complete semantics should not be inferred from a top-level
  Result type alone.

These are local primary-source observations. No neighboring source was edited,
and no test or benchmark was rerun.

## Smallest strong architecture

### Table owns its primary and every index

The retained table contains only admitted data: the primary and the static
index-storage tuple. Bindings, projection implementations, relation adapters,
views, locks and operation plans remain transient. There is no retained closure,
vtable, runtime schema registry or table discovery scan.

The table's raw fields are private to the implementation. Its ordinary surface
contains `insert`, `replace`, `remove` and explicitly specified bulk operations.
Primary identity is immutable under replace. Rekeying is a separate relation
operation and should be omitted initially rather than silently implemented by
remove-plus-insert.

An ordered nonunique index stores `(projected_key, primary_id)`. A unique index
stores a direct unique-key owner or an equivalent ordered-set representation.
An R-tree adapter stores a stable row ID plus an immutable envelope snapshot;
it must support exact removal using that same identity/envelope. It must never
retain references to moving primary rows. Every row update computes all old/new
projections before changing any index, skips equal projections, and applies only
the exact delta. Optional and multikey projections need explicit deduplication
and cardinality bounds. Absence is not an implicitly invented SQL null rule.

Backend traits expose their actual query capabilities. Equality-only storage
must not pretend to support ordered range queries. A spatial implementation
needs genuine retained ownership/layout proofs; placing a Global-owned R-tree
behind an admitted-looking marker is not support. Custom adapter correctness is
part of the trusted surface. Prefer a small closed set of reviewed adapters for
the initial integrity guarantee.

### Related owners share an integrity authority

A domain owns opaque table-module attachments and coordinates operations using
the caller's existing Actor Scope. Participating modules keep their Data and
MemoryKey private; the coordinator calls typed preparation/application ports,
not sibling records. No nested `Actor::with` call is needed or allowed.

Low-level write ports require an opaque capability tied to the domain instance
and current operation/frame. Only the coordinator constructs that capability.
The public business view exposes checked operations, not the permit or a raw
mutable table. Table schema types and relation tuples provide static dispatch.
Do not require application authors to duplicate a source table's FK check and a
target table's delete hook independently; one declared edge must install both
directions and its supporting reverse index.

All incoming/outgoing relations belong to the domain's closed schema. A source
write checks that each present target exists. Target deletion uses a complete
reverse index, such as `(target_id, source_id)`, rather than scanning the source
table. Reuse an existing compatible index only when the complete relation prefix,
cardinality, ordering and ownership contract is statically established. A
dedicated hidden reverse index is simpler than clever reuse for the first
implementation; its extra storage/write cost must be disclosed and measured.

The domain takes an exclusive transient operation borrow while planning and
committing. Reentrant writes are rejected. Query callbacks, arbitrary effects
and user observers must not run while only part of the plan is published.
Application effects occur after successful integrity commit and after guards
are released. They do not become part of a distributed transaction.

### Lifecycle is part of authority

A CRUD capability alone is insufficient. A caller with DataMut can replace or
drop a complete Table. A parent can detach a table module. A converter can omit
old table ownership. None of these operations calls ordinary row deletion.

For strong relations, the integrity owner must own and hide the relevant
attachments, table constructors/replacement and memory keys. Checked clear,
table replacement, participant retirement and migration are part of the domain
surface. Outside parents receive only the opaque complete domain attachment,
not individual table attachments. Retiring the whole domain is safe for its
internal relations because all participants disappear together. Strong FKs may
not cross that boundary without a higher common integrity authority.

Even this design has a trust boundary: owner implementation code with the
private key can intentionally replace its fields. Rust visibility protects
callers outside that boundary, not arbitrary trusted owner/converter code.
Documentation must not promise automatic FK enforcement against arbitrary
Store lifecycle operations. No Store retirement callback or SDK change is
needed when ownership is arranged correctly.

### Reviewed alternative: borrowed Parts and nonempty-retirement fences

Root proposed a particularly small implementation: each private owner lends a
`Part<'scope, Schema>` while holding its actual Data guard; Database binding
requires exactly the closed domain's participant tuple in one Actor frame;
only the resulting Database writes. A common DomainKey and static table slots
give one bounded `(slot, key)` cascade worklist. This is a good concrete route
for the operation layer. Holding every actual participant guard excludes
concurrent field replacement and alias queries while bound; the binding must
reject missing/duplicate/wrong-domain participants and foreign Store frames.

A nonempty-table Drop trap for native Nyxus and a nonempty
`HylixValue::retire` refusal can detect accidental destructive lifecycle paths.
They are a useful additional fence, not a proof that replacement is impossible.
Safe `mem::replace` or `mem::take` can move the old nonempty table into a
transient owner while publishing an empty replacement. No destructor has run
at that point. Keeping the old value, `mem::forget`, `ManuallyDrop`, or swapping
two live tables can avoid the fence altogether. The borrowed Parts prevent
this while Database is bound, but do not prevent it between operations.

Thus select either a genuinely opaque integrity owner controlling the field
and attachment lifecycle, or the explicit contract that owning module and
conversion code is trusted not to move/replace/forget managed tables outside
the checked lifecycle. Do not claim the fence protects against arbitrary safe
owner code. A runtime table/domain identity can detect some later rebinding
mistakes but does not retroactively prevent already published broken references.

The Hylix fence must apply to semantic retirement, not normal Drop of decoded
table values. The SDK explicitly drops transient decoded snapshots and requires
Hylix module data Drop to be inert; see
[hylix.rs](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/src/hylix.rs), lines
147–150, 195–197 and 241–251. A generic nonempty Drop implementation for both
engines would trap during legitimate reads, frame cleanup or encoded ownership
transfer. Native panic/unwind behavior also needs an explicit test: field
destructors must not create a second panic while unwinding a lifecycle refusal.

## Read access can also bypass integrity

`&Row` is not proof of logical immutability. An admitted row can contain a shared
owner or interior-mutability wrapper whose safe methods change an indexed/FK
field through a shared reference. Returning an owned-looking clone may still
share that mutable owner. The same concern applies to index keys whose ordering
changes after insertion.

The initial implementation must choose and state a row contract: projection,
primary identity and FK-relevant fields are immutable except through Ashroot;
comparison/hash behavior is stable; no shared alias can change those facts.
Application-private rows can expose independent DTO snapshots or restricted
read projections. Public arbitrary `&mut Row` is always excluded. Public
arbitrary `&Row` requires this explicit contract and cannot honestly be called
safe for every `NyxusData` type without an additional proof mechanism.

A read callback also does not prove effect-freedom. Projection/validation
callbacks run only before mutation, under the domain operation borrow, and must
be deterministic and free of external effects. Sealed static field projections
provide a stronger supported subset than unrestricted application callbacks.
Do not add a Drop-based edit guard: it has no useful way to report an ordinary
validation refusal, and `mem::forget` defeats deferred index repair.

## Planning, commit and ownership

For one insert/replace/delete:

1. Acquire the operation authority and current same-frame access.
2. Read source facts; validate row, immutable primary key, target existence,
   uniqueness and operation limits. Materialize exact old/new projection deltas.
3. Finish all expected rejection paths and drop preparation guards.
4. Commit the closed plan with internal adapters. An impossible missing old
   index entry, stale authority or failed storage operation now traps.
5. Release displaced owners using the correct engine ownership rules, release
   guards, and return the public result/deferred application actions.

The plan is transient preparation, not an undo log. It must not contain aliased
owning Hylix decode snapshots or consume the old persistent row before validation.
Nyxus moves, Hylix owned transfers and Hylix borrowed decoded views require
different adapters. Displaced Hylix owners must retire exactly once, after the
relevant publication/guard ordering. A generic Clone-based replace algorithm is
not an ownership proof.

Prefer plan-and-apply inside one public method. If a plan is exposed, it is
opaque, single-use, instance/frame-bound and checked before the first mutation;
it cannot outlive the scope or cross await. No user code runs between its
validation and application. Allocation/capacity can still fail during commit:
trap rather than returning a partially applied ordinary error. Native tests
need their explicit simulated rollback harness when claiming rollback; native
panic alone does not restore a Store.

## Bounded relationship deletion

Select complete bounded read-only cascade planning before deletion. This makes
`CascadeLimit` and restrictions ordinary refusals with no destructive prefix.
The alternative of discovering fanout after mutation can only trap; it cannot
return a clean limit error.

Initial schemas should reject all-cascade self-cycles and multitable cycles,
matching the useful Motoko restriction. General relation cycles containing
restrict edges are allowed. Diamonds are allowed and each `(table, primary_id)`
is planned/deleted once. Use an iterative worklist plus visited identities, not
unbounded recursive callbacks. A static table graph/topological order can reduce
dispatch overhead for the acyclic cascade subset.

Bound scanned relationship entries, planned rows, index deltas and plan bytes,
not merely the number of requested roots. A limit of N deleted rows does not
bound scanning N million rejected/duplicate relation entries. Custom callback
cost remains an author contract; report that bound separately from library
traversal bounds. Plans need no retained journal or resumable rollback state.

For mixed cascade/restrict graphs, select deterministic final-plan semantics:
an incoming restrict edge blocks when its source survives the complete cascade
closure. If a source is already being deleted through another cascade path,
it is not a surviving reference. Evaluate restrictions only after closure.
This avoids declaration/DFS-order dependence. It is an explicit Rust design
choice; do not claim exact Motoko error-order parity for every mixed-edge graph.
If strict immediate restrict behavior is desired instead, name and test that
choice before implementation.

Do not continue a strict atomic cascade over await. A durable deletion job or
tombstone design changes read/write semantics and is a separate future feature.
For now an oversized deletion is refused before mutation.

## Bulk semantics and initial scope

Keep a simple prefix bulk API first, explicitly named/documented as such. Each
item delegates to a complete checked operation; on ordinary error earlier items
remain and the suffix is not executed, matching the Motoko source. Include the
completed count in the error/result instead of losing useful prefix information.
A commit trap still rolls back the entire current IC message segment, including
earlier items in that same segment.

An all-or-nothing batch is a different API: uniqueness swaps, references to
newly inserted rows, duplicate commands and relation actions must validate
against a specified final state. Do not label a loop of checked single writes
an atomic batch. Defer this richer API unless required by the first examples.

`clear`, range deletion and retain-like behavior cannot bypass the mutation
kernel. Initially use bounded checked deletion with explicit prefix semantics,
or a bounded atomic multi-root deletion plan; state which one applies. A full
domain clear may discard every internal participant together, but its physical
retirement costs are still real and must fit the invocation.

For the smallest generic graph representation, choose one bounded primary-ID
representation per relation domain and wrap it in typed table IDs. Standalone
tables can remain generic over keys. Heterogeneous domain keys require an
explicit typed sum/worklist adapter or per-table plan tuple; they do not justify
serializing arbitrary keys or building a runtime type registry. This tradeoff
must be resolved in the selected API, not hidden in an erased trait object.

## Static checks and persistence

Force static schema validation to evaluate at instantiation/build time. Validate
unique table/index/relation IDs, typed edge endpoints, target uniqueness,
supporting index completeness, duplicate edges and cascade acyclicity. An unused
associated validation constant is not evidence that the compiler checks it.
Run-time validation remains for changing rows, ownership, live versions and
operation bounds.

Freeze primary/index representation, projection/helper/comparator/hash meaning,
FK null and action semantics, static schema and migration inputs in admission.
Changing projection code without rebuilding an existing index is a semantic
change even if layouts are equal. Individual owner converters must not read
arbitrary siblings. The integrity owner delegates explicit frozen participant
conversions and binds/publishes the new domain only after its supported relation
contract is established. Rebuild into unpublished target indexes before
publication; a failed conversion traps. Arbitrary populated table migration
must not be advertised until its actual owner/attachment path is qualified.

## Decisive adversarial tests

| Test | Required observation |
| --- | --- |
| Raw entry/get_mut/iter_mut/clear access | Does not compile through public Ashroot views |
| Changing PK in replace | Ordinary refusal; row and all indexes unchanged |
| Unique conflict in last index | No primary/index/reverse-index changes |
| Unchanged projection | No remove/insert in that index; other changed indexes update |
| Optional/multikey duplicates | Exact absence/deduplication/cardinality contract |
| FK insert/update to missing target | Ordinary refusal before mutation |
| Parent restriction | Complete incoming support checked; no destructive prefix |
| Cascade diamond/reordered relations | Same deletion set, each row once |
| Cascade self-cycle/multitable cycle | Static failure whose validation is actually evaluated |
| Mixed restrict/cascade cycle | Declared final-plan behavior, independent of traversal order |
| Limit at rows/edges/bytes boundary | Ordinary refusal with identical persistent state |
| Wrong domain/frame capability | Refusal before storage mutation |
| Reentrant projection/validator | No nested operation or half-published observation |
| Interior-mutability/shared-row alias | Rejected supported row shape or explicit contract-negative example |
| Module detach/table replace/conversion | Cannot bypass declared relationship lifecycle through public APIs |
| Prefix batch fails at item k | Exactly k prior successes, no suffix; result exposes progress |
| Fault after each commit stage | Actual IC trap restores primary, every index and FK reverse indexes |
| Hylix replacement/drop | No leaked/double-retired owner; committed record matches indexes |
| Projection/relation contract change | Rejected admission without supported conversion |
| Populated rebuild/KEEP/rollback | Exact rows, indexes, relations, owner identities and source receipts |

Use a small deterministic reference model for command sequences and recompute
every expected index/reverse relation from primary rows after each accepted or
refused operation. Include compile-fail boundary checks and actual IC rollback;
neither substitutes for the other. Performance controls must do equivalent useful
work and enforce the same relations/lifecycle contract. Native timing and a
faster unchecked map do not qualify the integrity layer.

## Rejected shortcuts

- Observing selected SDK map methods while exposing native mutable APIs.
- Repairing indexes on edit-guard Drop or on a later read.
- Checking only child writes or only parent deletion.
- Claiming CRUD permits protect arbitrary owner/module retirement.
- Returning Err after commit starts and assuming Store rolls it back.
- Using a copied Hylix owning snapshot as an ordinary cheap Row clone.
- Calling business callbacks while primary and indexes disagree.
- Scanning whole child tables for each FK delete without explicit work bounds.
- Silently weakening exact integrity to cross-message eventual repair.
- Adding a runtime schema registry, retained callbacks or undo journal to avoid
  a small static domain adapter.
