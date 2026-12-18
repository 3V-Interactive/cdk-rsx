# Author Ashroot tables in Rust

Ashroot is optional. Applications can continue to use SDK collections directly.
For managed tables, Ashroot owns a private database module and all of its private
table modules. Application code attaches one opaque `cdk_rsx_ashroot::Memory<YourDatabase>`
child and binds a transient `Database<YourDatabase>` service. It receives no table
MemoryKey, mutable stored row, raw index or individual table attachment.

The [native leaderboard example](../examples/leaderboard.rs) shows complete
installation, binding, insertion, replacement and a descending score query.
The [runnable canister](../../../../tests/canisters/ashroot-probe/README.md) adds a
domain-owned layout, provider setup, exact version selection and complete
one-upgrade converters. Start there for an application lifecycle.
The [integration fixture](../tests/tables.rs) adds multiple tables and foreign
keys. These native examples do not establish actual canister KEEP or rollback.
Read the [authoring obligations](convention.md) before implementing unsafe table
or index contracts, and the [engine guide](engines.md) before selecting storage.

## Declare a row, projection and table

Declare schemas with ordinary Rust. The primary ID is a separate operation
argument; replacement keeps it.
Keep these declarations in the owning domain's `memory/v1.rs`, following the
[layout convention](convention.md#keep-managed-tables-in-their-domains-memory-version).
For resource-free fields, the small declaration helpers remove mechanical
implementations while keeping the ordinary traits available:

```rust,ignore
use cdk_rsx_ashroot::{Descending, I0, Text};

const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("v1.rs");
cdk_rsx_ashroot::record! {
    struct Player { name: Text<24>, score: u32 }
}
cdk_rsx_ashroot::projection! {
    ByScore for Players [I0] -> u32 {
        dependencies: [POLICY], project: |row| Ok(Some(row.score)),
    }
}

// SAFETY: Player has no independently mutable aliases; validation/projection
// are pure, and the declared policies include their complete interpretation.
cdk_rsx_ashroot::table! {
    unsafe Players {
        key: u64, row: Player, backend: cdk_rsx_ashroot::backend::Nyxus,
        position: I0, indexes: cdk_rsx_ashroot::list![Descending<ByScore>], policy: POLICY,
    }
}
```

`record!` supplies immutable resource-free row contracts for the enabled engines.
An owning Nyxus row can instead derive `NyxusData`; Hylix owning rows use their
real scoped constructors. Neither kind needs `Clone`. `projection!` captures its
inline body; its dependencies capture external helpers and configuration.
Write the `table!` fields in the order shown, with `backend` before `position`.
When the service lives outside `memory::v1`, put visibility **after**
`unsafe` in the macro, for example `unsafe pub Players { ... }`. Use
`pub ByScore for Players` in `projection!`, `pub struct Player` in
`record!`, and mark only the fields the service needs. The owner module
still controls access to the database. For a complete public table declaration,
locate the packaged example with
`cdk-rsx docs cdk-rsx-ashroot examples/treasury/wallet/memory/v1.rs`.
An optional `validate: |row| ...` after `policy` returns
`cdk_rsx_ashroot::Result<()>`. The macro emits the candidate-validation method
and captures the inline body alongside the supplied table policy. External
helpers and configuration still belong in that supplied policy.
`record!` preserves ordinary field attributes, including Serde/Wire annotations.
Conditional `cfg`/`cfg_attr` fields reject at compilation; use an ordinary struct
with explicit engine implementations for conditional persisted layouts.

If a Hylix row such as `details: Text<MAX_DETAILS>` triggers a compiler
`AliasConst` ICE during const evaluation of `DeclaredMemory::__CDK_RSX_ABI`,
spell the same width as a literal in the row, such as `details: Text<3072>`.
Let the row field infer the type at `Text::new` call sites and build the
canister for wasm64 to exercise its admission metadata.
[Store authoring and compiler workarounds](../../cdk-rsx-store/docs/authoring.md#work-around-pinned-reflection-compiler-failures)

`POLICY` is a frozen source contract, not an arbitrary version number. Include
additional interpreting sources explicitly and actually select their policies
in the owning declarations. Use `semantic_contract` to include compiled
configuration or feature choices that alter a captured file's interpretation.
See the
[complete interpretation obligation](convention.md#freeze-complete-interpretation-policies).

For a record also used in public Wire messages, add the SDK's DTO attribute:

```rust,ignore
cdk_rsx_ashroot::record! {
    #[cdk_rsx::dto]
    pub struct Ballot { pub proposal: u64, pub yes: bool }
}
```

`dto` supplies the ordinary Serialize, Deserialize and WireType derives with the
SDK's Serde path. It affects message encoding; the selected engine still owns
the row's storage representation. Use it on public DTOs without `record!` too.

`TableSpec` is unsafe because engine data admission alone does not establish row
immutability. Shared aliases must not change a stored row's logical contents or
projected/reference keys. For example, putting an independently writable stable
cell behind an indexed value violates this contract. Projection and validation
must be pure, deterministic, bounded functions of the immutable candidate row.
They may return ordinary validation errors before mutation; they cannot perform
external effects or reenter table mutation. Copying a struct or satisfying
`NyxusData`/`HylixValue` does not by itself prove these stronger properties.

## Compose indexes and a closed database

An `cdk_rsx_ashroot::list![...]` of indexes may contain `Ordered<P>`, `Descending<P>`,
`Unique<P>` and `Foreign<P, Target, Rule>`. Each projector selects its actual list
position with `I0`, `I1`, or `Next<Previous>`. Tables likewise declare positions
matching the database list. `list![]` is empty; there is no fixed product arity
limit. `positions!` can name larger sets of positions. Schema checks run when
creation/binding is instantiated; a foreign target must be the exact table type
at its declared position. Bounded deletion planning handles cascade cycles and
deduplicates rows before mutation.

```rust,ignore
cdk_rsx_ashroot::database! {
    Leaderboard { key: u64, tables: [Players], policy: POLICY }
}
```

The shared primary-key representation is explicit for a database. Typed table
selection prevents reading another row type through that key, but the current
API uses the same Rust key type across its tables. Domain-specific ID newtypes
can implement the key contract; selecting different key types for different
tables in one database is not supported by this compact planner.

Keys are resource-free fixed `Copy` values with canonical encodings and total
`Ord`: fixed-width integers, bool, unit, tuples, `Text<N>` and `Desc<K>`. Portable
`usize`/`isize` keys are deliberately absent. `PrimaryKey` additionally requires
actual minimum/maximum values; `Text<N>` is currently a secondary-key type rather
than a supplied primary-key implementation. `Text<N>` counts UTF-8 bytes and
rejects overlength input; it never truncates text. Its encoded zero padding is
validated on decode. Encoded integer byte order is not the index sort order.

## Install and bind through the owning application

Use the SDK's `cdk_rsx_store::module_memory!` for an owner's named opaque
attachments. Each field names a module memory type; the helper supplies its
accounted `ChildSlot`:

```rust,ignore
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [ROOT_POLICY];
    pub(crate) struct Memory;
    pub struct Children {
        pub(in crate::root) board: cdk_rsx_ashroot::Memory<Leaderboard>,
    }
}
```

The helper retains the SDK's complete physical/ownership certificates. Its
internal generic parameters normalize child projections for the pinned
reflection compiler; callers use ordinary `Memory`,
`Actor<Memory>`, the owner-private module `KEY` and named attachment fields. It
also accepts ordinary SDK module memory markers in the same child group. Use
it at each ancestor with named slots when an attached child contains an Ashroot
database. This includes the application root when the database is nested in
another domain's memory.
The direct attachment above allows the root to bind the database. If a
child must enforce its own write rules, give it a private key even when
all its data lives in tables. In `src/board/memory/v1.rs` use the following
declaration instead, and give the root a slot of type
`crate::board::memory::v1::Memory`.

```rust,ignore
cdk_rsx_store::module_memory! {
    owner = crate::board, data = (), dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::board) tables: cdk_rsx_ashroot::Memory<Leaderboard>,
    }
}
```

When the service lives in `board/mod.rs`, write `pub Leaderboard` in
`database!` and give the service access to the row fields and markers
as in [the table declaration](#declare-a-row-projection-and-table).
Only `board` uses its generated `KEY` to reach `tables`. A public alias
for `cdk_rsx_ashroot::Memory<Leaderboard>` would let a parent with that
reference call `Database::bind` itself. Expose a service that creates
the child, attaches the database and reopens it after KEEP. Introducing
a new owner around an installed database changes the retained tree.

In the same Store write scope, create the database with
`Database::<Leaderboard>::create(scope, &resources)` and attach its returned
ticket. On startup/rebinding, obtain that opaque child reference from the root's
children and call `Database::bind(access, reference, resources)`.

Keep the application's MemoryKey private as in the SDK conventions. The database
key and all table keys stay private inside Ashroot. Root code composes attachments
and services; business methods can live in separate service modules holding the
bound database. A cloned database service is nonowning. It does not preserve a
detached database or expose one table's ownership.

All foreign references stay inside one closed database. Moving or retiring the
opaque whole database moves or retires every source and target together. Two
database instances cannot silently combine tables, even when their schema and
numeric IDs match. Strong references between independent databases or canisters
are outside this API's integrity guarantee.

## Read, write and page results

Use the application's existing Actor scope:

```rust,ignore
// Inside an existing write Scope:
board.insert::<Players>(scope, 7, player)?;
board.replace::<Players>(scope, 7, replacement)?;

// A read or write scope can lend read access:
let score = board.with_row::<Players, _>(access, 7, |row| row.map(|p| p.score))?;
let exists = board.contains_key::<Players>(access, 7)?;
```

`with_row` lends an immutable row only for its callback. Return an owned DTO or
small copied fields; use `row.copied()` for a `Copy` row. The callback result is
returned unchanged: a callback returning `Result<T>` produces `Result<Result<T>>`.
Use `read::<Table, _>` when an operation needs the table's indexes or several
reads in one frame. No row reference, table/index view, Store guard or borrowed
plan crosses await. Queries cannot acquire a write Scope. The database gate also
rejects reentrant writes while its rows/indexes are being read or maintained.

Query an index by its projector type. `scan((lower, upper), after, output)` fills
caller-owned `(projected_key, primary_id)` entries in key/ID order. Bounds use
`core::ops::Bound`. Pagination's `after` is the complete last returned pair, so
equal projected-key ties are neither skipped nor repeated. `Descending<P>` uses
`Desc<P::Key>` query bounds/output. `first(key)` returns the first matching primary
ID; the row stays in primary storage.

Use ordinary synchronous iterators when mapping rows into DTOs. Mapping runs
only as `next()` advances; neither the iterator nor a borrowed row leaves the
`read` callback:

```rust,ignore
board.read::<Players, _>(access, |table| {
    table.index_rows::<ByScore, _>(
        (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
        None, 100,
        |id, player| Ok((id, player.score)),
    )?.take(100).collect::<cdk_rsx_ashroot::Result<Vec<_>>>()
})?;
```

`rows(bounds, after, max_visits, mapper)` seeks once and walks primary rows
directly in ID order. `index::<P>().entries(bounds, after, max_visits)` yields
ordered key/ID pairs. `index_rows::<P, _>(...)` joins those IDs to primary rows
inside the same read frame, with one primary lookup for each secondary entry.
`lookup(&mut ids, max_visits, mapper)` preserves input order and passes missing
rows as `None`. `contains_key(id)` checks one primary identity without decoding its row.
Hylix searches keys; Minima also validates the live slot generation. Presence
checks do not validate the row's payload codec; reading the row still does. The callback-only
`visit_rows` and caller-buffer `scan`/`scan_keys` remain useful for allocation-free
output processing.

The return shapes are explicit; the table and index operations below run inside
`Database::read`:

| Operation | Return value | Missing row or match |
| --- | --- | --- |
| `db.with_row::<T, _>(access, id, callback)` | `Result<R>` | Callback receives `None` |
| `db.contains_key::<T>(access, id)` | `Result<bool>` | `Ok(false)` |
| `table.rows(...)`, `table.lookup(...)` | `Iterator<Item = Result<R>>` | `lookup` mapper receives `None` |
| `table.index_rows::<P, _>(...)` | `Result<Iterator<Item = Result<R>>>` | No matching index entries yields an empty iterator |
| `table.index::<P>().entries(...)` | `Result<Iterator<Item = Result<(IndexKey, ID)>>>` | Empty iterator |
| `table.index::<P>().first(key)` | `Option<ID>` | `None` |

For fallible iterator construction, the outer `?` opens the cursor; each item
still has its own result. `collect::<cdk_rsx_ashroot::Result<Vec<_>>>()` stops on the
first item error. A secondary entry pointing to a missing primary row is
corruption, not an ordinary absent match.

The hard `max_visits` cap counts candidate rows or IDs before caller `filter`,
`take`, `map` and `fold` combinators. Filtering ten candidates does not authorize
reading more than ten to fill a page. A zero cap reads no rows; an error is
yielded once and ends that iterator. Mappers return owned application values or
copied fields; returning borrowed stored rows is rejected by the compiler. The
query layer creates no complete result array; `collect` allocates only when the
caller requests a collection. Existing backend cursors can use bounded scratch
space for their seek/traversal state. No iterator, scope or resource loan crosses
await.

Reusable helpers need only the public `TableIn<D>` membership bound. The library
derives this sealed proof from the closed schema; applications do not implement
it or name internal table traversal traits:

```rust,ignore
fn get<D: cdk_rsx_ashroot::DatabaseSpec, T: cdk_rsx_ashroot::TableIn<D>, R>(
    db: &cdk_rsx_ashroot::Database<D>, access: &impl cdk_rsx_store::Access,
    id: T::Key, read: impl FnOnce(&T::Row) -> R,
) -> cdk_rsx_ashroot::Result<Option<R>> {
    db.with_row::<T, _>(access, id, |row| row.map(read))
}
```

`insert` rejects duplicate primary IDs; `replace` requires an existing ID.
`upsert` handles either case and returns `PutOutcome::Inserted` or `Replaced`.
`update_with::<Players>(scope, id, |old| Ok(replacement))` lends one immutable
current row and calls the factory once to construct a correctly owned replacement.
A missing ID rejects before calling that factory. Rows need no `Clone`; a Hylix
factory returns an actual scoped owning input rather than copying a decoded
descriptor. A factory rejection leaves the old row intact.

These writes preflight row validity, projections, uniqueness and outgoing foreign
references before changing table/index contents. Replacement removes/adds only
changed projections; changing an unindexed field does not rebuild all indexes.
When several constraints would reject one input, the first error can follow the
declared index order; applications must not rely on a global error-priority rule.
There is no mutable row guard whose Drop repairs indexes, no `get_mut`/`entry`
escape and no public raw table constructor.

`insert_many`, `replace_many` and `upsert_many` take a caller-owned mutable iterator
of `(primary_id, input)` and a `max_items` cap. They reuse one synchronous database
gate/context and process a successful prefix. Success returns `BatchCounts {
inserted, replaced }`. An expected failure returns `BatchError { completed, key,
error }`: earlier successes remain, the failed item was consumed and disposed
according to its ownership contract, and the unconsumed suffix stays in the
caller's iterator. A gate/access refusal consumes nothing and reports `key: None`.
A zero cap consumes nothing; reaching the cap does not probe one extra item.
These prefix operations do not validate an entire input stream in advance.

For atomic business work, use `database.atomic(scope, |database, scope| { ... })`.
The closure returns `cdk_rsx_ashroot::Result<R>`; success returns `R`, and an error traps
the whole IC execution, including earlier writes in that execution and writes
to other modules. Writes happen directly; this wrapper turns a returned error
into a trap. It adds no overlay, deferred commit or local transaction boundary.
Code that already guarantees a trap on every failure needs no extra wrapper.
Convert a batch failure with `?` when that failure should abort its successful prefix.
This uses IC execution rollback and supplies no local savepoint or undo journal.
No scope, callback or input owner crosses await. Native hosts must discard or
restore the whole Store and providers after a caught failure; the database is
poisoned before the error trap and cannot be treated as rolled back.

An expected single-operation `Err` preserves that operation's rows and indexes.
Commit/storage failure traps for IC rollback. Returning an `Err` from an outer
Store closure alone does not reverse earlier writes; use the explicit atomic
wrapper when a business rejection must abort the complete IC execution.

Check caller authorization, balances and other expected business refusals before
the first write. Then coordinate managed rows and separate raw owners in the
same synchronous Actor scope. The [treasury example](../examples/treasury/main.rs)
and its [transfer operation](../examples/treasury/wallet/mod.rs) show that sequence
with ordinary SDK state and indexed rows. Run it with `cargo run --manifest-path
cdk-rsx/Cargo.toml -p cdk-rsx-ashroot --example treasury --features hylix`.
Each owner keeps its key private; rollback follows the IC execution, not database membership. This native
example checks business preflight and successful writes, not IC rollback.

## Check inserts before admission

When a reducer or ordinary module must return a business rejection before
its first write, let the private table owner check the complete group.
Two individually valid rows can claim the same unique key.

```rust,ignore
let players = [(4, first), (5, second)];
board.check_inserts::<Players>(scope, &players, 8)?;
// Finish all other checks here. A Rechain owner can now admit the action.
board.atomic(scope, |board, scope| {
    for (id, player) in players {
        board.insert::<Players>(scope, id, player)?;
    }
    Ok(())
});
```

`check_inserts` accepts read or write access. It borrows the inputs, including
scoped Hylix owners. Choose an application work bound for `max_items`.
Exceeding it returns `Error::Limit` without checking a prefix. A single row
uses scalar index preparation. Larger groups retain primary IDs and typed
index deltas in temporary memory proportional to the row count.

The check covers validation, primary IDs, index projections, unique keys
against storage and each other, and outgoing foreign references. A parent
in the same table can already exist, be the row itself, or appear earlier
in the slice. Parents in other tables must already exist. Custom indexes
must uphold the [batch contract](#custom-index-capabilities). If a custom
constraint depends on intermediate states, the owner must also establish
that each insert in order is admissible.

One check covers one table. Group all inserts that share constraints under
one owner. Independent calls reserve nothing, even inside one action. Keep
the inputs and relevant state unchanged through admission, then perform the
ordinary checked inserts in order. Never carry the plan across an await.
An unexpected write failure after admission must trap the whole IC execution.

## Compose a table reducer

For one action that also updates a counter or another owner, implement
Store's `Prepare` and `Commit` on a private binding. In this example the
thunk authenticates the request and selects the player ID. The board
checks the name and ID in its own database. Use the Nyxus `Player`,
`Players` and `Leaderboard` declarations above with the visibility needed
by the board service.

```rust,ignore
use cdk_rsx_ashroot::{Database, Error as DbError};
use cdk_rsx_store::{Scope, reducer::{Commit, Local, Prepare}};

struct Register { id: u64, name: String }
enum Refusal { NameTooLong, IdTaken }

#[derive(Clone, Copy)]
struct Registration<'a, 's> {
    db: &'a Database<Leaderboard>,
    scope: &'a Scope<'s>,
}

impl Prepare<Register> for Registration<'_, '_> {
    type Error = Refusal;
    type Plan = (Self, u64, Player);

    fn prepare(&self, action: &Register)
        -> cdk_rsx_store::Result<std::result::Result<Self::Plan, Refusal>>
    {
        let Ok(name) = Text::new(&action.name) else {
            return Ok(Err(Refusal::NameTooLong));
        };
        let rows = [(action.id, Player { name, score: 0 })];
        match self.db.check_inserts::<Players>(self.scope, &rows, 1) {
            Ok(()) => {
                let [(id, row)] = rows;
                Ok(Ok((*self, id, row)))
            }
            Err(DbError::DuplicatePrimary) => Ok(Err(Refusal::IdTaken)),
            Err(DbError::Store(error)) => Err(error),
            Err(error) => panic!("unexpected board error: {error:?}"),
        }
    }
}

impl Commit<Register> for Registration<'_, '_> {
    fn commit(&self, (owner, id, row): Self::Plan, _: &Local)
        -> cdk_rsx_store::Result<()>
    {
        owner.db.insert::<Players>(owner.scope, id, row)
            .expect("admitted registration must succeed");
        Ok(())
    }
}
```

The plan keeps the original database and scope through admission. The
checked insert maintains the score index. Propagate a failed commit or
trap as above. Returning success after a failed insert can leave the
counter advanced without its row. Map any additional expected failures
such as `Unique` or `MissingParent` to domain refusals during preparation.

To compose this board with a private counter, put `Register` and
`Refusal` in the parent and import them in the board module. The board
can lend a reducer without exposing its database.

```rust,ignore
pub(super) struct Board(Database<Leaderboard>);

impl Board {
    pub(super) fn reducer<'a, 's>(&'a self, scope: &'a Scope<'s>)
        -> impl Commit<Register, Error = Refusal>
    {
        Registration { db: &self.0, scope }
    }
}
```

In the parent's write view, borrow both private fields in the current
frame. The Store service macro supplies `self.access()`.

```rust,ignore
let counter = self.service.count.view(self.access()).reducer();
let registration = self.service.board.reducer(self.access());
let tree = (counter, registration);
```

Both receive the same action. For local work call
`cdk_rsx_store::reducer::dispatch(&action, &tree)`. For
recorded work give the action its bounded Wire contract, wrap the tuple
with `cdk_rsx_rechain::reducer::recorded` and dispatch through history.
Test a duplicate ID after the counter accepts. Check the count, rows,
indexes and history remain unchanged, then register a fresh ID.

### Replace an indexed row

For a single table update, `update_with` can construct a replacement from
the current row. When another owner must agree before the write, prepare
the replacement first. Reuse the private `Registration` binding above.
Here an award changes only the non-unique score index. The player name
and primary ID stay fixed.

```rust,ignore
struct Award { id: u64, expected: u32, add: u32 }

#[derive(Debug, PartialEq)]
enum AwardError { Missing, Stale, Overflow }

impl Prepare<Award> for Registration<'_, '_> {
    type Error = AwardError;
    type Plan = (Self, u64, Player);

    fn prepare(&self, action: &Award)
        -> cdk_rsx_store::Result<std::result::Result<Self::Plan, AwardError>>
    {
        let old = self.db.with_row::<Players, _>(self.scope, action.id, |row| {
            row.map(|p| (p.name, p.score))
        });
        let (name, score) = match old {
            Ok(Some(pair)) => pair,
            Ok(None) => return Ok(Err(AwardError::Missing)),
            Err(DbError::Store(error)) => return Err(error),
            Err(error) => panic!("read player: {error:?}"),
        };
        if score != action.expected {
            return Ok(Err(AwardError::Stale));
        }
        let Some(score) = score.checked_add(action.add) else {
            return Ok(Err(AwardError::Overflow));
        };
        Ok(Ok((*self, action.id, Player { name, score })))
    }
}

impl Commit<Award> for Registration<'_, '_> {
    fn commit(&self, (owner, id, player): Self::Plan, _: &Local)
        -> cdk_rsx_store::Result<()>
    {
        owner.db.replace::<Players>(owner.scope, id, player)
            .expect("admitted award must succeed");
        Ok(())
    }
}
```

The plan owns a replacement for this dispatch only. A recorded action
carries the expected score and increment. Check that the old index entry
disappears on a score change and the new ordering matches a fresh scan.
A stale or overflowing award must leave the row, index and history intact.

An expected score detects a different value. If intervening writes can
restore that value and still invalidate a quote, check a monotone revision
as well. `check_inserts` is specific to inserts. A replacement that changes
a unique key or parent needs its own admission checks for expected conflicts.
Keep the checked writer in commit and propagate any unexpected failure.

## Foreign keys and bounded deletion

A foreign projector returns `Some(primary_id)` for a reference and `None` for a
nullable/sparse edge. Declare the actual target table and `Restrict`, `Cascade`
or `SetNull`. The complete foreign index both validates source writes and supplies
reverse lookup for target deletion; ordinary reads do not infer relationships
from numeric values in unindexed fields.

`remove::<Table>(scope, id, limits)` plans a complete bounded deletion before any
destructive change and returns the deleted count. `remove_with_effects` and
`remove_many` return `RemoveOutcome { deleted, nullified }`; the multi-root call
prepares one complete relationship graph rather than committing a prefix of
independent deletions. A missing requested identity rejects the whole plan.
`clear_table::<Table>` uses the same relationship rules for that table's roots.
Diamonds and cascade cycles deduplicate rows. Existing restrict references block
deletion even when their source would also be cascade-deleted; this is immediate
restriction, not deferred SQL constraint behavior. A row/edge/byte refusal returns
`Error::Limit` without a destructive prefix. Limits count examined roots,
distinct affected rows, examined reverse entries and logical planning/staging
bytes. They do not bound allocator overhead, spare Vec capacity or arbitrary
application preview allocation. `clear_all(scope, limits)` is an explicit bounded
whole-domain reset and includes referencing/referenced rows together. It
preflights total counts, then clears each private table's rows and indexes in
bulk with actual owning-value retirement. The existing logical byte admission
charge is twice `size_of::<RowId<Key>>()` per row; it no longer allocates a row-ID
staging array. This charge is a work rule, not physical allocation accounting.

For a `Copy` row with direct boolean/key fields, use the
[`nullable_projection!` example](convention.md#keep-validation-projection-and-mapping-pure)
to generate `Projection` and `NullableProjection` together. Other `SetNull`
projectors require an unsafe `NullableProjection` implementation. Its pure
`preview` lends a well-formed, ownership-valid prospective row with this
reference absent; `clear` must change only the resource-free reference fields to
that same logical value. A preview of one reference need not satisfy business
validation while other selected clears are still pending. The library composes
all selected clears of that row, validates the complete candidate, and prepares
all derived index changes before commit. The action preserves unrelated logical
fields and existing owning resources. A changed field must not silently alter
another foreign reference.
Include preview/clear helpers and their interpretation in the projection policy;
the compiler checks the interface, while the author proves these obligations.

External effects belong after the completed operation, or in a durable workflow
with its own effect identity. No callback, storage/provider loan or scope crosses
await during relation maintenance.

## Engine-specific rows and resources

The library's adapter boundary preserves three distinct representations. Selecting
a backend does not automatically give an arbitrary row the other engines' data
or ownership contracts. Use and qualify the exact enabled feature/backend pair.

| Selection | Row/storage obligations | Transient resources |
| --- | --- | --- |
| `backend::Nyxus` | Admitted native rows; owned input moves into retained maps | `Resources::default()` |
| `backend::Hylix`, feature `hylix` | Fixed codecs and Hylix ownership; input transfers a scoped owning row, decoded reads remain snapshots | The Actor's attached Hylix provider |
| `backend::Minima`, feature `minima` | Fixed-width resource-free row encoding and actual mutable stable storage; current ordered indexes are retained, making the representation explicitly hybrid | A matching Minima root/provider and reused synchronous workspace |

Hylix owning fields must be moved/retired correctly; cloning a decoded offset
record does not create a new owning row. Ordinary stable-value Drop is inert.
Resource-free index keys do not remove the row's independent ownership rules.

| Row or operation | Input construction |
| --- | --- |
| Nyxus or Minima resource-free row | Pass the owned `Row` directly |
| Hylix resource-free `record!` row | Inside `ownership::scope`, pass `row.into_stable(owners)` |
| New Hylix row derived with `OwnedRecord` | `Row::from_owned_fields(owners, RowFields { ... })`; each field is an actual owner, such as `owners.plain(value)` or `owners.blob(bytes)` |
| Move fields from an existing Hylix owner | `Row::split_owned(owner)`, then build the target from the moved field owners |

`OwnedRecord` supplies field moves and construction; it does not supply
`into_stable`. That convenience belongs to resource-free `record!` rows.
`ownership::scope` creates a lexical ownership brand, not a write overlay or
transaction. Insert/replace consumes the temporary owner; unused owning fields
retire on ordinary Drop. See the SDK's
[owning-record example](../../cdk-rsx-collections/tests/hylix_named.rs)
for complete nested field moves.

Minima cannot present a frozen hash map as a mutable primary table. Its retained
descriptors and actual stable blocks participate in ownership/admission.

`Resources::minima(root, provider)` verifies that the supplied provider belongs
to the supplied root, and borrowing remains synchronous. When Hylix and Minima
coexist, one Minima stable authority must provide Hylix's virtual byte image;
independent allocators cannot both claim physical stable memory. Reconstruct
transient provider bindings after KEEP and qualify the actual installed artifact.
See the SDK [engines guide](../../../../docs/engines.md).

## Custom index capabilities

`index::Definition<S>` is the unsafe infrastructure extension point. It selects
its own admitted `Storage`, stack-copyable `Delta` and borrowed `Query<'a>` read
capability, with exact prepare/commit/clear operations. It does not require an
ordered map, range scan or equality query. `table.query::<Grid>()` can therefore
return a rectangle-query view while `table.index::<Score>()` continues to expose
the built-in ordered API. The [spatial test](../tests/spatial.rs) implements a
maintained grid alongside a unique index and checks moves, rejection and deletion.

A definition must certify pure preflight/queries, complete exact maintenance,
correct disposal, no mutable-view escape and the full semantic policy. Its state
must satisfy the owning table memory's actual engine admission; arbitrary native
state cannot be inserted into a Hylix record. Native custom index state can also
accompany a hybrid Minima primary. A directly Minima-resident custom index needs
an explicit provider/context adapter. No built-in R-tree or HashMap backend is
claimed by this initial crate.

## Versions and migrations

Choose supported baselines with the
[application evolution guide](../../../../docs/evolution.md). Freeze each
supported schema's row, projection, comparison, relationship and backend
contracts. Adding or changing an index, projection or delete policy changes
the recorded interpretation even when row widths stay equal.

Reopen an unchanged database contract during SDK KEEP. For an admitted schema
conversion, use `migration::Reindex` to move primary storage and rebuild target
indexes, including relationship indexes. It requires the same key, row and
backend types. Use `migration::Recode` to transform row values or build them for
a different backend. A Recode mapper keeps the key type and stores exactly one
target-owned row per source row with `Sink::store`.

`migration::migrate` consumes the detached source database and returns the
target ticket inside the parent's SDK owner-local converter. Target-ordered
actions name source tables with `from::<OldTable,_>(mapper)`, or add a table with
`New` or `Seed`. Tables can be reordered, added and removed; relationships and
indexes can change. Mapped rows preserve primary IDs. `NativeValues` and
`HylixValues` move owning fields when adding/removing row fields. Every target
foreign key is checked against the complete new database before publication.
`migrate` traps on refusal or failed conversion, including new uniqueness
conflicts. The IC rolls back the upgrade. A native harness must restore or
discard its entire affected state after a failed conversion. The trap retains
its phase, available zero-based source and target table positions, and the
original error. For example, `Ashroot migration validate
failed (target table 1): MissingParent { table: 0 }` identifies a target foreign
validation failure instead of collapsing it into `Conversion`.
See [engine changes](engines.md) and the
[versioned domain converter](../../../../tests/canisters/ashroot-probe/src/fleet/memory/v2.rs)
used by the [maintained lifecycle fixture](../../../../tests/canisters/ashroot-probe/README.md).

Keep the complete target action list, bounds and mapper helpers in that target
`memory/vN.rs`; the root's converter delegates to its exact version. The selector
`memory/mod.rs` contains no conversion code. Additional helper files must be
wired source/dependency inputs. Follow the
[layout and policy conventions](convention.md#keep-managed-tables-in-their-domains-memory-version)
instead of relying on transitive Rust imports to capture their meaning.

The owner converts its own memory and delegates opaque children. Recode mappers
construct target inputs and use their Sink; they must not consult siblings,
clocks or external state, perform unrelated writes or issue external effects.
Rust does not statically prove this authoring rule. Migrations finish in one
upgrade, with DTS allowed to span scheduler rounds. Application continuation
messages, background migration jobs and migration-denial flags are outside the
chosen architecture. Actual populated KEEP, wrong-contract
rejection and trap rollback are separate qualification gates. See
[SDK upgrades](../../cdk-rsx-store/docs/upgrades.md).

### Rehearse a populated migration

Run `cdk-rsx new maintenance-desk --example ashroot` to materialize the
versioned fixture and its generated-client assertions. Follow the generated
README to run Reindex, Recode, and a rejected unique-index migration through
`cdk-rsx upgrade rehearse` with a local PocketIC executable.

For your own app, run `cdk-rsx docs cdk-rsx docs/consumer.md` and see
**Rehearse locally with an app scenario**. Seed rows and relationships,
check both primary and index reads after conversion, and include refusal
and fresh-write checks in the rollback scenario.
[Local rehearsal contract](../../cdk-rsx/docs/consumer.md#rehearse-locally-with-an-app-scenario)

## Check authoring boundaries

From the harness root, source the pinned environment and select a target directory
owned only by this process plus a fresh result directory:

```sh
source tools/env.sh
python3 cdk-rsx/crates/cdk-rsx-ashroot/tests/tools/check-ashroot-authoring.py \
  --target-dir "$PWD/tests/tmp/ashroot-authoring-target" \
  --output "$PWD/tests/tmp/ashroot-authoring-run-001"
```

The checker compiles and runs a valid ordinary client before accepting any
negative result. It checks private keys/storage/permits, mutable access escapes,
the unsafe schema declaration, query/scope borrowing and rejected closed schemas.
Failures must contain the intended compiler diagnostic; an unrelated build failure
does not count. Generated clients, resolved lockfiles, commands and complete logs
remain in the result directory. Native compile checks do not replace runtime,
engine ownership or IC lifecycle qualification.
