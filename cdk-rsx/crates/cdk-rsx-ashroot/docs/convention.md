# Ashroot authoring conventions

These obligations apply to table schemas, keys, projections, custom indexes and
conversion mappers. Read them before writing an unsafe implementation. The
[authoring guide](authoring.md) supplies the API examples;
[engine selection and changes](engines.md) explains representation and ownership.
Using SDK collections without Ashroot remains a separate supported choice.

## Keep managed tables in their domain's memory version

Follow the SDK's canonical
[owner folder and version layout](../../cdk-rsx-store/docs/authoring.md#owner-folders-and-versions).
For a DAO, `governance/memory/vN.rs` owns its managed row/table/index/relationship
declarations, interpreting rules and complete target-version converter, plus
ordinary `Data` and `Children` when needed. Use a direct database attachment
only where the enclosing owner may bind the database. A [private child
slot](authoring.md#install-and-bind-through-the-owning-application) lets
governance enforce its own write and recording rules. `governance/mod.rs` owns
transient business methods. Endpoint handlers call those methods. There is no separate crate-wide
`schema/` layer, and `memory/mod.rs` only selects versions.

Keep a small version together. Split into `memory/vN/` subfiles only when useful,
with every interpreting helper/configuration source wired into the owning
contract's `sources` or `dependencies`. A declared but unused policy constant
does not affect admission. Frozen parents name exact child versions and
converters; their version numbers need not match.

## Keep ownership and mutation authority explicit

Ashroot owns the private table memories, primary rows and derived indexes of a
closed database. Application owners attach the opaque database and call its
services. Keep application MemoryKeys private, use the SDK's `module_memory!` for
named attachments, and preserve the library's private database/table keys.
Transient service sharing grants no persistent ownership or raw table access.
Sharing a bound `Database` does let a service use its checked write API
with a write scope. When an action must pass through a parent dispatch,
expose read selectors and a [bound reducer](authoring.md#compose-a-table-reducer)
to that parent. Keep the database and any alternate writers private.

All logical row changes go through the database's checked write operations.
Shared row reads and aliases must not mutate logical row contents, projected
keys or foreign references. In particular, an independently writable stable cell
cannot silently change an indexed value. Immutable shared payloads may follow
their engine's ordinary ownership rules; sharing is not permission to mutate
the logical row outside the table operation.

Read callbacks lend rows and query capabilities only inside the existing actor
frame. Return owned application values. No Store scope, row/index view, access
guard, provider/workspace loan or borrowed operation plan crosses await. Keep
the database gate held through its complete validation and commit; do not release
it to invoke arbitrary application code against half-published state.

## Distinguish compiler checks from author proofs

Move source-known checks into ordinary Rust types, declaration macros, derives
or forced constant evaluation. Verify those checks actually execute in the
construction/binding path. Do not defer a known schema mismatch to a normal
request or add per-call metadata reconstruction to validate fixed declarations.

| Contract | Checked mechanically | Author responsibility |
| --- | --- | --- |
| Schema and relationships | Typed row/key/backend connections and the compiled closed schema | Complete intended relationships and business meaning |
| Native or stable data | Required engine admission/codec/ownership traits | Correct manual opaque proofs and ownership transfer |
| Resource-free keys | Required `Key`/`PrimaryKey` bounds | Canonical encoding, equality/order agreement and actual extrema |
| Projections and validation | Declared argument/result types and selected index positions | Purity, determinism, bounded work and immutable inputs |
| Custom indexes and mappers | Required storage/query/delta and conversion interfaces | Exact maintenance, correct disposal and complete interpretation policies |

Runtime checks still handle changing inputs and state: bounds, capacities,
installed contracts, live identities, borrow conflicts, uniqueness and actual
reference existence. Those checks do not prove that arbitrary Rust code is pure
or that a helper's meaning has not changed. Passing tests or satisfying a gate
does not establish those author proofs either. Do not add runtime purity
monitoring as a substitute for the contract.

## Keep validation, projection and mapping pure

`TableSpec::validate`, index projections and custom index preflight/query code
must be deterministic functions of their admitted immutable inputs and supplied
read state. Do not consult clocks, randomness, external calls or mutable global
configuration. Do not perform unrelated writes, reenter mutation, publish
business events or issue external effects from integrity maintenance.

For a common nullable reference on a `Copy` row, declare the direct boolean and
primary-key fields with the safe helper:

```rust,ignore
cdk_rsx_ashroot::nullable_projection! {
    pub Owner for Cars [cdk_rsx_ashroot::I0] {
        present: has_owner, key: owner, dependencies: [CAR_OWNER_POLICY],
    }
}
// Cars selects Foreign<Owner, People, SetNull> at this same index position.
```

The macro checks the field types and derives both preview and commit from one
generated clear operation. Clearing sets the presence field to `false` and the
key to its `PrimaryKey::MIN`; unrelated fields stay unchanged. Include the row's
business interpretation and helper/configuration policies in the dependencies.
Manual `NullableProjection` implementations remain unsafe; table immutability
and custom key obligations also remain the author's responsibility. Every preview
must preserve a well-formed row and valid ownership. Business validity is checked
after all selected clears of that row have been composed: an intermediate
single-reference preview may fail `TableSpec::validate` when the complete grouped
candidate succeeds. Preview must never acquire, duplicate or retire an owning edge.

A conversion mapper reads its own supplied source value and constructs its
target value through the conversion interface. It must not inspect sibling or
ancestor services to choose the conversion, depend on another owner's conversion
order, or perform business effects. Preparing a target-owned value and handing
it to the library is distinct from modifying an unrelated owner.

Bounds on rows, edges and logical bytes cover the work named by that API.
`clear_all` retains its logical per-row admission charge while clearing storage
in bulk. Migrations enforce row/edge work and stream foreign references without
a collector; their shared `bytes` field is not an allocator or mapper-memory cap. They
do not bound arbitrary mapper allocation, custom comparisons, helper recursion
or execution instructions. Keep those implementations bounded and include their
cost in qualification. A custom index's unsafe proof covers exact insert,
replace, delete, clear and conversion behavior, including its owning resources;
an approximate candidate structure still needs exact confirmation wherever the
contract requires exact uniqueness or references.

A custom `Definition::BULK_CLEAR = true` is an unsafe promise that `clear`
preserves every query-visible result of ordinary deletion of all valid rows,
and that deletion preparation cannot refuse them. It defaults to false; include
the promise and its helpers in the interpretation policy. `clear_table` uses
bulk owner retirement only when every index opts in and the compiled database
has no incoming reference to that table. Outgoing FKs are removed with their
reverse entries; incoming and self-relations retain graph planning. Work limits
retain the same logical row/byte charges and positive edge-budget requirement.

## Freeze complete interpretation policies

Freeze each supported memory/schema version and its selected dependencies.
Include row validity, primary identity, key encoding/order/equality, projection
bodies and helpers, sparse/null behavior, uniqueness, relationship/delete rules,
custom index behavior and backend ownership. Pin configuration that changes
their interpretation, including choices selected outside a declaration's text.

A type marker, matching field width or derive name cannot discover an arbitrary
helper's meaning. The library's policy covers its own implementation; application
policies must cover the remaining application interpretation. Reusing an old
digest after changing a projection or comparator does not make old indexes
valid. Use the SDK's separate physical and semantic admission contracts; never
replace them with a root-digest waiver. See
[SDK upgrade admission](../../cdk-rsx-store/docs/upgrades.md).

Preserve engine ownership differences. Native rows move admitted Nyxus owners.
Hylix inputs transfer actual scoped stable owners; decoded snapshots and ordinary
Drop do not create or retire those owners. Minima retains its owning descriptors
and uses a matching physical authority and synchronous workspace. A backend
selector alone does not convert row encodings or adopt another allocator's data.

Adapter authors may opt into `Backend::PREPARE_IN_WRITE` only when opening a
write loan and refusing preparation publishes no change or dirty record; after
callback approval, installation failures must trap. This unsafe promise defaults
to false. Nyxus and Minima opt in; Hylix retains read-only preflight. Scalar
writes with self-FKs also retain separate preflight so parent reads can borrow
the same table safely.
Application update factories and batch iterator producers run without a cached
Minima workspace loan, so they can read another bound database sharing its
resources. The existing database gate still prohibits same-database reentry;
workspace reuse continues inside each row operation.

## Separate rejection from rollback

Ordinary writes preflight expected business rejection before changing rows and
indexes. Once commit starts, a storage or invariant failure traps for IC rollback;
there is no local undo journal. A returned `Err` does not reverse earlier writes
in a Store frame. Several successful operations followed by a later rejection
therefore retain their successful prefix unless the application traps.
`insert_many`, `replace_many` and `upsert_many` explicitly report that prefix and
leave the remaining iterator suffix with the caller. For business work that must
abort on rejection, return the error through `Database::atomic`; it traps the
entire IC execution. This wrapper only turns a returned error into a trap;
writes happen directly, with no overlay, deferred commit or local savepoint.
If the surrounding code already traps on every failure, it needs no additional
atomic wrapper. Expected caller/business refusals belong before the first write.

For single-row `remove` and `remove_with_effects` without incoming relationships,
custom deletion deltas are now prepared before mutation. A preparation refusal
returns its original error without poisoning native state; this intentionally
replaces the earlier trap on that leaf path. Failures after commit begins still
trap and quarantine native state. Graph removals retain their existing behavior
for late custom maintenance failures.

Migration consumes and moves owning state. A failed conversion, including a
target validation or uniqueness refusal after conversion has started, must fail
the upgrade rather than return a recoverable partially converted database.
Native hosts do not receive IC rollback: after a panic or unexpected failure in
mutation/conversion, discard or restore the complete failed Store and its
providers from a known snapshot. Catching a panic or replacing a service object
is not recovery. Ordinary preflight rejection does not require this recovery.

## Complete migration in one synchronous upgrade

The supported policy completes a database migration inside one canister upgrade.
The IC may pause and resume that installation through deterministic time slicing
over multiple scheduling rounds. These slices do not introduce application
awaits, callbacks, committed progress messages or an observable partial target.
The IC's upgrade sequence commits its successor code/application state together
or restores the prior state on failure. See the
[formal canister upgrade contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades).

There is no built-in background or multi-message migration job, dual live schema
or application call-denial protocol for a half-migrated database. Normal IC
scheduling can delay calls during an upgrade; the library does not expose an
application migration-progress mode. Ordinary application drain before an
upgrade remains the owner's responsibility.

Budget the whole upgrade for the selected runtime/subnet: old-code teardown,
installation/startup, catalog admission, row conversion, reindexing, target
validation, owner retirement, provider flush and service rebinding. Reserve
temporary memory and stable-I/O headroom while source and target coexist. Use
the actual total install/upgrade and slice limits, rather than borrowing the
ordinary-update limit or assuming a universal Ashroot constant. Synchronous
bounded loops/chunks may reduce individual copy/scratch costs while remaining
inside that same upgrade. See the IC
[resource limits](https://docs.internetcomputer.org/references/resource-limits/#instruction-limits).

Choose representations and supported schema changes whose required work fits
this boundary. For a very large stable structure, that may mean retaining the
payload representation and moving unchanged owners/descriptors, with narrower
supported alterations. If a required rewrite cannot fit, this implementation
does not make it fit by spreading it over later updates. Qualify the complete
conversion and its failure path with populated source state.

## Verify the contract before comparing cost

First compile the declared schemas and authoring failures, then exercise exact
rows/indexes, rejected operations and owner disposal. Actual matching-artifact
install, KEEP, wrong-contract rejection and trap rollback establish separate
lifecycle facts. Measure complete useful work, memory and prepared Wasm size
only after those checks; a faster partial rebuild or skipped relationship check
is a different operation.

Preserve the source/artifact identities and failed candidates used for each
claim. Current documentation describes supported rules; dated results and
runtime configuration evidence belong in the research records.
