# Selected architecture — 2 November 2026

Status: reviewed design selected for implementation; performance remains a
hypothesis until matching-artifact measurements. See the four independent reviews.

## Selection

Ashroot owns one private SDK memory module per table and one small composition
module per database. Application code attaches the opaque database Memory marker
and binds transient Database/Table services. Table state and MemoryKeys remain
inside the library. The application can retain entirely separate ordinary SDK
memories and use existing collections without Ashroot.

This replaces the initially proposed app-owned Table field. That design leaves a
safe whole-value escape: mem::replace plus mem::forget can publish an empty table
without running a nonempty Drop fence. Owner-private library memories remove
that access. A table is one Store module, never one module per business row.
The database owns the complete closed tuple of table attachments; it cannot be
partially wired or combined with tables from another database instance.

Row types, schema markers, indexes and foreign projections are ordinary Rust.
A small Rust declaration macro may emit typed tuple positions; there is no JSON
schema, external generation step, runtime schema registry or stored callback.
Root wiring stays declarative. Business services can hold restricted read/table
capabilities over separate private table modules.

## Small common contracts

- Each database declares a closed ordered tuple of table schema types. Table
  IDs/positions are statically checked and are part of interpretation.
- Each table selects a row type, storage backend and tuple of index definitions.
- Ordered/unique indexes store (projection, primary key). Foreign indexes are
  ordinary complete ordered indexes carrying target and delete policy. Their
  definitions supply both validation and reverse lookup, avoiding duplicate trees.
- Projections return optional keys for sparse/nullable entries. Validation may
  reject out-of-bounds key material before any table mutation.
- Initially use fixed resource-free Copy ordered keys, including bounded inline
  text and tuples; row payloads may own arbitrary admitted nested data. This is
  an explicit safe key contract, not a Row:Clone requirement. Database primary
  keys share a generic bounded key representation; table identity stays typed.
- Backend adapters retain native versus stable ownership. Native inputs are
  owned rows; stable inputs are existing scoped Owned<Row> values. Rejected
  candidates are disposed or returned according to the published method API.
- Query capabilities preserve actual backend features. Descending storage keys
  support efficient top-N even for the current forward-only Hylix iterator.
- Third-party primary/index adapters are trusted storage infrastructure with
  explicit contracts; existing SDK currently supplies ordered backends, not an
  admitted R-tree or native HashMap. No unsupported backend is advertised.

## Mutation and relationships

Ordinary insert/replace reads old state once, derives a stack tuple of old/new
keys, preflights uniqueness and outgoing references, then commits only changed
index projections. There is no graph-plan allocation for ordinary writes and no
mutable persisted row/index escape. A database access guard excludes reentrant
observation/mutation while checks and commit execute in the same Actor frame.

Remove/clear computes a bounded iterative cascade plan identified by table and
primary key, deduplicates diamonds, checks all restrictions before mutation and
then deletes through the same index kernel. Initial policy supports Restrict
and Cascade; cascade cycles reject at compile time. Restrict means immediate
restriction on existing references, including rows also reachable through a
cascade. This intentionally avoids silently implementing deferred SQL semantics.
Bounds cover visited rows/edges and temporary plan space, not only chunk size.
Oversized work is refused before destructive changes. Prefix batches explicitly
retain successful earlier items on expected error. Arbitrary atomic write batches
and cross-message deletion jobs are separate semantics, not hidden shortcuts.

Expected rejections leave table contents and indexes unchanged. After commit
begins, unexpected storage/invariant failure traps; IC rollback supplies atomicity.
Native caught failures quarantine affected state rather than claim rollback.
No local undo journal, await or arbitrary application callback occurs in commit.
Pure validators/projections are an explicit author contract; a gate rejects
reentrant attempts. External effects belong to durable application workflows.

## Lifecycle and migrations

Nonempty relation-managed native table retirement traps; stable semantic retire
rejects nonempty tables while ordinary decoded stable-value Drop stays inert.
Checked clear leaves tables empty so whole database/module retirement is safe.
Application code cannot extract, swap or replace private table state. Safe leaked
service handles remain nonowning; forgotten detached tickets remain frame-owned.

Owner-local migration moves unchanged primary allocations and rebuilds indexes
from authoritative rows. Expected target uniqueness/projection errors are checked
before activating the new representation. Preserve primary identity/reference
meaning in ordinary per-table rebuilds; changes to relationship identity need an
explicit prior coordinated maintenance boundary. Converters never inspect sibling
services to decide conversion. New contracts publish only through existing root
admission after successful conversion and binding. Actual populated two-image
KEEP, wrong-contract rejection and trap rollback are required qualification.

All schema/projection/helper/order/null/unique/relation/backend rules and active
semantic configuration enter explicit interpretation recipes. Type markers alone
do not discover arbitrary helper semantics. Physical admission follows actual
table modules, native/private collection nodes and stable encoded payloads.

## Performance and acceptance

Keep storage helpers generic on actual stored types; thin typed schema shells
may specialize projections. Share bounded cascade mechanics across schemas where
that reduces prepared code size without extra work. No blanket inline(always),
boxed action graph, runtime registration, full-row clone or hidden reverse tree.

Compare zero-index, indexed and relationship workloads against equal handwritten
work in the same engine. Record actual complete update instructions, page fees,
result/work equality, grown capacity and raw/prepared/code/gzip Wasm sizes. The
new optional dependency must not change any existing SDK consumer or source pin.

## Primary-source checks

- Rust BTreeMap documents mutable entry/value APIs and total-order obligations:
  <https://doc.rust-lang.org/std/collections/struct.BTreeMap.html>.
- Rust explicitly permits forgetting values; destructor execution cannot underpin
  an escaped mutable-row guarantee:
  <https://doc.rust-lang.org/std/mem/fn.forget.html>.
- PostgreSQL distinguishes RESTRICT from deferred NO ACTION and does not create
  referencing-side indexes automatically:
  <https://www.postgresql.org/docs/18/ddl-constraints.html>.
- IC rollback applies to the current execution segment; asynchronous calls split
  that boundary:
  <https://docs.internetcomputer.org/guides/security/inter-canister-calls/>.

These sources inform design choices; actual SDK contracts and frozen PocketIC
artifacts govern implementation and measurement here.
