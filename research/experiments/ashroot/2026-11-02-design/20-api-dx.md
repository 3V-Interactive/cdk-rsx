# Ashroot Rust API and authoring review

Date: 2 November 2026. Status: design research; examples are proposed APIs, not
implemented or compile-checked code. Read with [the brief](00-brief.md).

## Recommendation

Use an opaque `Table<S>` with a small handwritten schema trait. The schema
selects its primary storage, an ordered tuple of index specifications, and
explicit interpretation policies. Projection markers are ordinary zero-sized
Rust types implementing a trait. A small Rust declaration macro may remove tuple
access boilerplate; it must expand to the same public traits a user can implement
without that macro. Do not require a separate schema language, build script,
source generator, runtime registry, string field names or erased callback list.

Keep two independently useful layers:

1. A local table maintains its primary map and secondary indexes together.
2. A statically bound relation service coordinates participating owner ports in
   one Actor frame. A related table's mutation authority comes from that
   composition, rather than an unrestricted local writer.

Existing SDK collections remain available directly and acquire no Ashroot hooks.
Ashroot should be a consumer of Collections/Store capabilities, not a dependency
of Store or an engine selector. Store objects per row are unnecessary.

## Smallest useful authoring surface

An illustrative core contract is:

```rust,ignore
pub trait Schema: Sized + 'static {
    type Id;
    type Row;
    type Primary: PrimaryRows<Self>;
    type Indexes: IndexBundle<Self>;
    const POLICY: [u8; 32];
    fn id(row: &Self::Row) -> Self::Id;
}

pub trait Projection<S: Schema>: 'static {
    type Key;
    const POLICY: [u8; 32];
    fn project(id: &S::Id, row: &S::Row) -> Self::Key;
}
```

Put the required retained-data, codec, key-order and ownership bounds on each
storage adapter. Requiring `Clone` on every row would be wrong for Hylix owning
records and unnecessarily expensive for native records. `PrimaryRows` is an
adapter contract; it does not expose its mutable backing collection to callers.

For example, inside the People owner's frozen memory module:

```rust,ignore
struct People;
struct ByScore;
struct ByTenantCreated;

impl Projection<People> for ByScore {
    type Key = u32;
    const POLICY: [u8; 32] = SCORE_PROJECTION_V1;
    fn project(_: &PersonId, row: &Person) -> u32 { row.score }
}

impl Projection<People> for ByTenantCreated {
    type Key = (TenantId, Timestamp);
    const POLICY: [u8; 32] = TENANT_CREATED_PROJECTION_V1;
    fn project(_: &PersonId, row: &Person) -> Self::Key {
        (row.tenant, row.created)
    }
}

impl Schema for People {
    type Id = PersonId;
    type Row = Person;
    type Primary = NyxusRows<PersonId, Person>;
    type Indexes = (
        Ordered<ByScore, NyxusBTree>,
        Ordered<ByTenantCreated, NyxusBTree>,
        Unique<ByEmail, NyxusBTree>,
    );
    const POLICY: [u8; 32] = PEOPLE_SCHEMA_V1;
    fn id(row: &Person) -> PersonId { row.id }
}

struct Data { people: Table<People> }
```

`Ordered<ByScore, ...>` can store `Set<(u32, PersonId)>`; the row stays in the
primary map. A unique index naturally stores `Map<EmailKey, PersonId>`. An
unchanged projection performs no index mutation. Primary IDs remain immutable
through ordinary replacement; changing identity is an explicit delete/insert
operation with the corresponding relationship checks.

Prefer domain ID newtypes such as `PersonId` and `OrderId` to interchangeable
integers. A foreign key then uses `PersonId`, or `Option<PersonId>` for a nullable
reference. No sentinel value is necessary. A typed ID describes which logical
table a key belongs to; it does not prove that a current row exists.

Do not tie durable IDs unnecessarily to the versioned schema type:
`Id<PeopleV1>` versus `Id<PeopleV2>` makes unchanged references require conversion.
A stable domain ID newtype or table tag can survive owner-local schema versions.
Multiple instances of one table type still need an explicit endpoint identity;
the type alone cannot identify which bound People instance a foreign key targets.

## Typed index lookup without tuple tricks

A generic tuple cannot supply arbitrary `.index::<ByScore>()` through blanket
membership implementations without overlapping Rust impls. This is a real API
choice, not boilerplate that the compiler will infer automatically.

Two credible small options are:

- Handwritten schema-owned access implementations or named read methods. These
  select `.0`, `.1`, etc. privately and expose marker-typed results. This needs
  no macro and produces direct calls.
- A small `table!` declaration expands the concrete schema and concrete
  `IndexAccess<ByScore>` implementations. Because the receiver and marker are
  concrete, tuple positions do not need overlapping blanket impls. Duplicate
  markers can produce a source-level macro error.

Prefer the second for normal authoring, while documenting the handwritten
equivalent. For example:

```rust,ignore
ashroot::table! {
    People: PersonId => Person {
        primary: NyxusRows;
        id(row) = row.id;
        indexes {
            ByScore: ordered NyxusBTree => u32 = |row| row.score;
            ByTenantCreated: ordered NyxusBTree => (TenantId, Timestamp)
                = |row| (row.tenant, row.created);
            ByEmail: unique NyxusBTree => EmailKey = |row| row.email.key();
        }
        policy: PEOPLE_SCHEMA_V1;
    }
}
```

The syntax is an example, not a reason to build another language. Keep projection
bodies ordinary Rust expressions and let normal type checking diagnose them.
Do not promise useful source errors by first generating an opaque Rust file in
`OUT_DIR`. A declarative macro should preserve source spans where possible and
keep its expansion small. A derive is optional; it is not required for the core
traits or for binding private modules.

## Read and write facets

The owner's service should lend read access and perform writes internally:

```rust,ignore
people.with_person(id, |row| row.summary())?;
people.index::<ByScore>().range(20..=40, limit, |id| { /* consume ID */ })?;
people.insert(person)?;
people.replace(id, replacement)?;
people.remove(id)?;
```

Those are public service methods, not public access to the owner's `Data` or
MemoryKey. Inside the service, a read facet borrows `&Table`; a write facet
borrows the actual `&mut Table` obtained through a Store write guard and any
required relation authority. A query never obtains the writer. Borrowed rows,
facets, plans and workspaces cannot escape the Actor frame or cross await.

Start with full-row insert/replace/remove. Do not expose `get_mut`, `entry`,
`iter_mut`, `DerefMut<Row>`, mutable primary/index access, or an edit guard that
updates indexes on Drop. Forgetting such a guard is safe Rust and skips repair.
An owned detached draft followed by explicit replace is viable; a read snapshot
must never be mistaken for the owning Hylix row. Typed field setters can be
added later if they enter the same checked old/new update path.

The operation computes old/new projections and validates all expected failures
before mutation. A successful validation phase yields a private consumed plan
whose commit cannot return an ordinary rejection. Once mutation starts, failure
traps for IC rollback. Public users need not manipulate plan objects for normal
CRUD. Avoid arbitrary user callbacks between validation and commit; a public
`validate(); mutate(); commit()` sequence would reopen reentrancy and staleness.

Bulk API names must state their atomicity. A single-update atomic batch validates
its complete bounded overlay, including references to rows added/deleted within
that batch, before applying it. An explicitly prefix-committing iterator is a
different operation and must report the completed prefix. Do not accidentally
inherit a prefix contract from an `Iterator::try_for_each` implementation.

## Backend/query capabilities

Do not model every backend as a map with all query methods. Primary rows require
point access and owner transfer; unique indexes require uniqueness probes;
ordered indexes require exact deletion and ordered scans. Equality-only and
spatial adapters expose their own query capabilities. Both current SDK engines
have ordered maps/sets. There is no admitted current native R-tree to wrap.

An R-tree extension would need actual retained ownership and representation
proofs, exact removal identity, bounded query behavior and an explicit geometry
interpretation contract. It is an extension point, not implemented coverage.
Index return values normally contain primary IDs rather than row copies.

Composite keys use ordinary tuple/newtype ordering. A prefix scan cannot use a
`Borrow<Prefix>` implementation whose ordering disagrees with full keys, or
invent minimum/maximum generic IDs. If an adapter cannot seek by projected
prefix, expose exact supported ranges first or implement a true typed cursor.

Nyxus adapters move native owning rows and use ordinary Rust destruction. Hylix
adapters receive/transfer actual stable owners, retire displaced rows and keys,
and keep read snapshots inert. Stable keys containing resources need an explicit
copy/share/retire policy. Resource-free scalar/fixed composite keys are the
smallest initial implementation. Generic `Row: Clone`, byte-copy adoption of
decoded stable handles, and treating Drop as stable retirement are rejected.

## Relationships across private owners

Use explicit typed connection specifications plus a transient bound coordinator.
For example:

```rust,ignore
struct OrderCustomer; // declares Orders.customer -> People.id, Restrict

// Root construction/startup only wires services and narrow ports.
let relations = Relations::<(OrderCustomer,)>::bind((
    orders.relation_port(),
    people.relation_port(),
))?;

// Business methods reuse one existing Actor write frame.
relations.create_order(input)?;
relations.delete_person(id)?;
```

Each owner keeps its own MemoryKey and accesses only its own records. The bound
service calls narrow owner operations; root code does not interpret child Data.
Relation-bearing writers must require coordinator-issued authority, and all
affected source writes and target removals must use that path. A public local
writer for a related table would invalidate the cross-owner guarantee.

An existence boolean or freely held witness is insufficient. Another service
alias could mutate that table before commit. A witness must retain a real
appropriate borrow, or the coordinator must acquire the complete owner access
set and run closed validation/commit code without user callbacks. Hold no owner
guard across a reentrant call that needs the same owner; acquire/check required
access before any mutation. Related modules must belong to the same Actor for
this synchronous guarantee.

Every declared foreign key needs complete reverse information for target
restrict/cascade checks. Multiple references to the same target are distinct
relationship specs. Nullable references omit the edge. A cascade must be planned
under explicit node/edge/work limits, with deterministic deduplication for
diamonds and a reviewed cycle rule. A bound overrun is an expected preflight
rejection, not a half-applied delete. Affected restrict checks must account for
the complete planned deletion set. Avoid arbitrary user callbacks or external
effects during maintenance; return an owned outcome for effects afterward.

Binding must verify that an endpoint is the expected installed table instance,
not merely the expected Rust type. Rewiring an existing source to another target
instance with coincident IDs changes meaning and requires an explicit operation
and contract. Rooted type catalogs alone do not prove this instance topology.

## Lifecycle is a public API requirement

Opaque fields do not prevent an owner with `DataMut` from replacing an entire
`Table`, nor do they intercept Store module retirement. `mem::replace` and dropping
a child module can bypass a CRUD-only relationship checker in safe Rust. Clear,
whole-table replacement, bulk loading, table retirement, module retirement and
conversion therefore need actual gates, not a footnote asking users to behave.

The implementation must choose and qualify one of these boundaries:

1. **Enforced lifecycle:** a participating nonempty table rejects uncontrolled
   destruction. Coordinated clear/retire/migrate explicitly closes references
   and issues a consumed lifecycle permission. A custom destructor must neither
   repair cross-owner state nor return an ordinary error; IC failure traps.
   Native caught-panic behavior must quarantine the failed image, not continue
   using partially changed tables. Destruction of an empty endpoint still needs
   explicit coordinator rebinding/retirement so later operations do not silently
   consult stale ports.
2. **Trusted owner lifecycle:** Ashroot enforces supported CRUD/bulk operations,
   while owner construction/conversion/retirement code explicitly assumes the
   cross-owner invariant. This is simpler but is a narrower guarantee, and cannot
   be advertised as unrestricted safe table/module destruction with full FKs.

The brief asks for lifecycle participation. Prefer an actual reviewed gate;
if it cannot fit existing SDK ownership correctly, record that as an unresolved
design gate rather than ship unrestricted replacement under an integrity claim.
Do not add a destructor-driven cleanup coordinator or hidden global registry.

**A destructor fence alone is insufficient when applications hold raw mutable
table storage.** If another same-typed table is available, safe Rust can execute
`let old = mem::replace(&mut data.people, other); mem::forget(old);`. The old
nonempty destructor never runs. Swapping two installed instances similarly changes
which rows a service sees. Making the empty constructor private reduces the easy
case but does not prove that safe extraction/replacement is impossible.
Installed endpoint identity checks should reject accidental rewiring, but do not
alone repair an already replaced endpoint or authorize unchanged direct reads.

The structurally stronger alternative is for Ashroot to own the table memory
itself: a generic opaque `table::Memory<S>` with its MemoryKey private inside
Ashroot, and a transient `Table<S>` service for application owners. Applications
attach that child and call its public service; they never receive mutable
persisted table storage. Store retirement then reaches Ashroot's own fence, and
library migration moves private rows through a controlled path. This costs one
Store module per table, not one per row. It follows existing opaque child/service
composition, but adds table installation/startup/conversion wiring. Compare this
against app-owned `Data { table: Table<S> }` honestly: the latter necessarily
trusts the application owner holding that memory's key with whole-value lifecycle.

## Evaluated closed-domain authority variant

A small promising alternative binds mutation authority once per statically closed
domain. Each schema declares `type Domain`; the domain declares every required
table slot and relation. An owner lends a private `Part<'frame, Slot>` from its
actual mutable table borrow. Only `Database<Domain>` constructed from the exact
complete Parts tuple can issue writers. It has no public constructor omitting an
incoming relation. The persisted fields remain statically typed; erased routing
ports, if useful for code size, exist only in the synchronous transient facade.

This closes the easy incomplete-coordinator bypass and permits a shared bounded
delete-planning kernel. It does not by itself solve raw whole-value lifecycle
authority described above. Installed identities must still distinguish two
instances of the same schema/slot type, and the complete borrowed set must remain
exclusive from validation through commit.

Borrowed Parts cannot escape the owning Data guards. The true cross-owner usage
therefore resembles the following, unless a small composition macro supplies the
nesting:

```rust,ignore
people.with_part(|people_part| {
    orders.with_part(|orders_part| {
        Database::<Commerce>::with((people_part, orders_part), |db| {
            db.orders().insert(input)
        })
    })
})
```

Show this complete example before selecting the API. A `Part` returned after the
owner's callback would outlive its Data guard. Several tables in one owner record
must be split from one guard in one callback; repeatedly asking that owner for
another mutable Part would fail its Store borrow. Queries during a database write
should use the database's own read facets, since calling the same owner service
through another alias may conflict with those active guards.

A common internal `DomainKey = K` makes a shared plan such as
`Vec<(TableSlot, K)>` small. Preserve distinct public domain ID newtypes and make
the common representation explicit. It narrows support if heterogeneous primary
keys cannot map exactly into K; do not silently truncate/hash keys or erase their
public types. A one-table domain can provide a convenient standalone writer using
the same authority mechanism, without charging unrelated schemas or relations.

## Admission and migration implications

Physical admission includes actual primary/index storage layouts. The table's
semantic recipe must compose schema identity, primary and secondary projection
bodies/helpers, key comparison/encoding, uniqueness policy, relation/deletion
rules, backend interpretation and relevant configuration. A zero-sized schema
marker or derive name alone does not provide those dependencies. Do not rely on
physical reflection discovering arbitrary projection/Ord/Drop helper meaning.

Projection/order/uniqueness/reference-target changes are semantic changes even
when key and row layouts remain equal. Freeze V1 and V2 contracts, then perform
explicit owner-local conversion and index rebuild. Move unchanged owning primary
rows when possible; rederive indexes from authoritative rows rather than aliasing
the old policy. Rebuild helpers must not expose an unrestricted raw-primary
escape through the ordinary service API.

The owning converter reads only its own source memory. It cannot consult sibling
services to decide a conversion. Cross-owner relation changes therefore need a
prior explicit application maintenance boundary and a target construction plan
that respects each owner's conversion contract; a generic migration callback
with arbitrary access to all private tables is rejected. Large reindexing must
fit a qualified upgrade or separately designed bounded maintenance protocol;
online migration is not automatic SDK support.

## Expected compile errors and focused design checks

- Wrong domain ID, wrong projection key, missing backend capability and duplicate
  index marker fail at the declaration/call site.
- Read facets cannot write; callers cannot construct relation/lifecycle permits.
- Mutable row/index access and borrowed facet escape have no supported method.
- A projection into transient/unadmitted persistent storage fails the appropriate
  engine proof; Hylix owning values cannot be obtained by cloning read snapshots.
- Schema-contract construction requires explicit custom/helper interpretation
  dependencies; macro-generated spelling is not a blanket compatibility waiver.
- Generic index lookup must compile with two indexes whose key types are equal,
  repeated use of a reusable projection helper and multiple table instances.
- The honest adversarial examples include `mem::forget`, whole-table replacement,
  source/target module retirement, failed bulk operations, cascade diamonds,
  nullable references and reentrant service aliases.

## Cost and size choices to carry into implementation

Monomorphize small projection/index tuples and let Rust remove unused query
families. Share non-generic maintenance kernels where code duplication becomes
measurable; do not preemptively erase row ownership or add dynamic dispatch.
Avoid allocating vectors of boxed actions for ordinary one-row writes. Compute
small old/new key tuples once and commit only changed projections. Include actual
reverse-index work, validation, ownership transfer and all useful rows in matched
controls. Record prepared Wasm size as well as raw size; aspirational API brevity
is not evidence that monomorphization or protocol machinery is small.

Initial scope can be Nyxus ordered/unique adapters with closed local mutations,
followed by the reviewed same-Actor relation/lifecycle authority and Hylix
ownership adapters. Any staged result must state its real coverage. Do not claim
R-tree, cross-canister atomicity or complete retirement safety from that subset.

## Source anchors

- [Store private service bindings](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/src/binding.rs)
  keep keys with their owners and project services through one frame.
- [Nyxus containers](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs)
  expose raw mutation and therefore must be private inside the integrity wrapper.
- [Hylix ownership](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/hylix/ownership.rs)
  distinguishes stable owners, read snapshots and field transfers.
- [Upgrade admission](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/upgrades.md) and
  [physical/interpretation catalogs](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-memory-abi/src/lib.rs)
  establish complete carrier contracts without inferring custom business helpers.

Source links above are relative to this document in the harness; SDK revision is
the brief's `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. No runtime or performance
qualification was performed for this design review.
