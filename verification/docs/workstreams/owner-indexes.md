# Check retained indexes and relationships

[OwnerIndexes.tla](../../proofs/app-kit/OwnerIndexes.tla) accepts application
projections. Use it with either proof target. Start with a finite function
from primary IDs to the fields your law needs. Each projection returns a set
of keys. An empty set omits a sparse entry. A singleton represents one key,
which can itself be a tuple. For example, an order book could index a
required price, a per-account client ID and the owning account.

```tla
X == INSTANCE OwnerIndexes
Price(id, r) == {r.price}
Client(id, r) == IF r.hasClient THEN {<<r.account, r.client>>} ELSE {}
Owner(id, r) == {r.account}
AskBefore(a, b) == a[1] < b[1] \/ (a[1] = b[1] /\ a[2] < b[2])

Valid(book) ==
    /\ X!Required(book.rows, Price)
    /\ X!Scan(book.rows, Price, book.asks, AskBefore)
    /\ X!Scalar(book.rows, Client) /\ X!Unique(book.rows, Client)
    /\ X!Complete(book.rows, Client, book.clients)
    /\ X!Foreign(book.rows, Owner, DOMAIN book.accounts)
    /\ X!Complete(book.rows, Owner, book.byAccount)
```

Here asks are ordered by price and then primary ID. Supply your own strict
order for a different tie break. `Scan` compares a **full sequence** of
`<<key, id>>` pairs, including multiplicity and order. `Complete` checks
exact set membership in both directions. Use a sequence when a duplicated
pair would otherwise disappear. `Unique` rules out a key shared between
rows. `Scalar` allows zero or one key per row and `Required` requires one.
`Foreign` checks only the keys present. Add `Required` for mandatory links.

## Check a write

1. Derive the permitted IDs from the action and the old image. Compute
   `after == X!Patch(before, replacements, removed)` with a finite replacement
   function. Replacements win on overlap. Check the actual touched values
   against the application rule and use `X!Frame(before, after, touched)`
   to preserve every other row, including its presence or absence.
2. Model the new index with `X!Maintain(oldIndex, after, Price, touched)`.
   It removes old pairs for touched IDs and adds their surviving projections.
   Independently check `Complete` or `Scan` against the observed image.
   For a native comparison, read both the primary rows and the actual index
   through the owner. Rebuilding both sides from rows would hide stale entries.
3. On a refused single write, compare all retained rows and indexes with the
   old image. [Ashroot batch operations](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md)
   can retain a successful prefix. Model that prefix explicitly. An error
   escaping `database.atomic` traps the whole IC execution. Model the rollback
   at that boundary, including earlier writes in the same execution.

## Check a delete

[Directory.tla](../../proofs/owner-indexes/Directory.tla) models a manager
cascade, a team restriction and two nullable references. Use
`X!Edges(rows, Keys, field)` to derive triples `<<target, source, field>>`.
For multiple tables, qualify IDs on **both** ends, for example
`<<"orders", 3>>` and `<<"accounts", 3>>`. A field tag distinguishes
references that target the same row.

`X!DeletePlan(live, roots, restrict, cascade, nullable)` checks that all
roots and edge endpoints exist. It follows cascades through cycles and
shared descendants. A restriction blocks even when its source is also
scheduled for deletion. For surviving rows it collects all nullable fields
that must clear. `X!DeleteRows(rows, plan, Clear)` calls the application's
`Clear(id, row, fields)` once per affected survivor. Check the candidate
against validation, uniqueness and resource limits before committing it.
The allowed frame for a successful deletion is
`plan.deleted \cup plan.nullified`. See [Ashroot deletion rules](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#foreign-keys-and-bounded-deletion)
and the [separate implementation checks](relationship-delete-batch12.md).

## Run the checks

Set `jar` to the pinned TLC 1.7.4 JAR. Use fresh output directories.

```sh
cdk-rsx model export --target portable kit
proof=kit/verification/proofs/owner-indexes
cdk-rsx model check --target portable --model "$proof/Directory.tla" \
  --tlc-jar "$jar" --witness NeverAdded --witness NeverDeleted --out-dir directory
python3 -B "$proof/check.py" --jar "$jar" --output directory-tests
```

The [suite](../../proofs/owner-indexes/check.py) explores 46 states, checks
six reachable outcomes and requires six deliberate faults to violate their
named invariants. They omit an index edit, admit a duplicate, admit an
orphan, modify an unrelated row, write during refusal or clear only one
of two references. These checks cover the finite design. They exclude
storage layout, allocation, deletion budget accounting and arbitrary schemas.

In a provisioned SDK checkout run the same suite with the native comparison.

```sh
source tools/env.sh
python3 -B verification/proofs/owner-indexes/check.py --jar "$jar" \
  --output tmp/directory-native --native
```

[StreetRows.tla](../../proofs/owner-indexes/StreetRows.tla) strengthens the
[nested-owner graph](../../proofs/nested-owner/Nested.tla) with unique road,
shared zone, foreign key and scan laws. The [native fixture](../../proofs/nested-owner/nested.rs)
compares the [real directory](../../../tests/canisters/nested-owner/src/notices/directory/mod.rs)
with the projected model after each action. Its 74 states and 20 actions
cover 220 commits and 1,260 refusals. It checks insertions, refusals and
unrelated preference changes. Edits and cascading deletions in the first
example are model checks only. The comparison establishes agreement on
the selected native observations within the bounds. Installed Wasm,
upgrades and unobserved data require separate evidence. See
[owner laws](owner-laws.md) and [graph comparison](reducer-graph.md)
to extend the projections in an app.
