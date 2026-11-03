# Single-row removal without a relationship plan

3 November 2026. Read-only design review at Newstack
`4d056649b3abf5cdfc680a2884fe85e73fad453d`, SDK
`51f050bae1ea43114c95bd21010355bf67163220`. No product changes were made for
this review. Implementation is conditional on the matched IC baseline showing a
useful gap; native comparison counts alone are not an IC instruction result.

The native diagnostic reports 33 primary-ID comparisons for the existing
zero-index Ashroot removal versus 11 for a direct occupied-entry removal. The
source explains the three walks: planner presence, old-row lookup, and primary
removal. A table with no possible incoming relationship does not need graph
work to establish that exactly its requested row will be removed.

## Static admission

Add a private `const schema::has_incoming(tables, position)` beside
`has_set_null`. Walk the compiled table/index metadata and return true if any
`IndexMeta.target.position` equals the supplied position, regardless of delete
rule. This is a compile-time query over source metadata, with no persistent
registry or live-row scan. Existing schema validation proves target positions
and target types agree.

Use it in a private `Database::remove_one<S>` shared by `remove` and
`remove_with_effects`. If the predicate is true, call the existing graph path
before acquiring a new gate: `delete` already owns its gate. Leave `remove_many`
and `clear_table` unchanged.

All self-relationships select the graph path, including an optional self-FK
whose current value happens to be absent. Incoming Cascade, Restrict and
SetNull each require the graph path. Outgoing FKs alone do not: deleting a
child removes its own reverse entries and does not delete its parent.

A custom definition's TARGET must describe its complete strong relationship,
which is already an unsafe authoring obligation. A definition with a hidden
incoming dependency cannot be made safe by this optimization or the existing
planner.

## Preserve the actual refusal order

The current implementation acquires the root write gate and checks native
health before planning. Retain those steps before testing work limits. The
planner then has this order for one root:

| Condition, after access/health checks | Existing result | Required leaf result |
| --- | --- | --- |
| rows=0, edges=0, or bytes=0 | Limit before any primary lookup | Same |
| Positive limits, missing primary | MissingRow | Same |
| Existing primary, positive bytes below the one-row charge | Limit | Same |
| Existing primary, sufficient limits | Prepare old index deltas and delete | Same |

The one-row byte charge is `2 * size_of::<RowId<Key>>()`, using checked
arithmetic, not a universal 32-byte literal. Preserve the public logical charge
even though no planner Vec or BTreeSet is allocated.

In particular, **missing key plus bytes=1 returns MissingRow**. Checking the
complete byte charge before deciding existence changes the public result.
Minima presence must still validate the slot identity/generation; directory
membership alone is insufficient.

A simple shared ordering avoids a second success-path search:

1. Reject zero budgets.
2. If the complete logical-byte charge cannot fit, perform key-only presence.
   Propagate a presence/backend error, return MissingRow for absence, otherwise
   return Limit. Do not decode the payload or prepare any index.
3. With sufficient bytes, take the ordinary existing-row path and report
   MissingRow if absent. The complete budget is already known to fit.

This rare short-budget branch matters on Minima: a generic `get` decodes the
payload before its callback. Charging inside that callback performs unnecessary
payload work on refusal and can change the precedence between a short budget
and a corrupt payload. A key-only presence check retains the existing behavior.
Checked multiplication overflow belongs to this same post-presence Limit path.

## One private row-storage hook

Add a default `RowStorage::remove_with`:

```rust,ignore
fn remove_with<I: PrimaryKey, T>(
    rows: &mut Self::Rows<I>,
    id: I,
    context: &mut Context<'_>,
    before_remove: impl FnOnce(&Self, &mut Context<'_>) -> Result<T>,
) -> Result<T> {
    let result = Self::get(rows, id, context, |row, context| {
        before_remove(row.ok_or(Error::MissingRow)?, context)
    })?;
    Self::remove(rows, id, context);
    Ok(result)
}
```

The callback is invoked once for an existing immutable row and never for an
absent row. A returned callback error leaves the primary unchanged. Once the
callback succeeds, removal/storage failures must trap; implementations must not
return an ordinary error after a callback may have published sibling indexes.
The callback cannot return a loan into the borrowed row. There is no row token,
undo log or operation that can cross await.

Override only the native implementation initially:

```rust,ignore
let Entry::Occupied(entry) = rows.entry(id) else {
    return Err(Error::MissingRow);
};
let result = before_remove(entry.get(), context)?;
drop(entry.remove()); // Moves and retires the actual row, including its owners.
Ok(result)
```

An occupied Entry keeps the original search; no unsafe node token is needed.
The owning map remains borrowed while the old-row callback runs. The caller
borrows `state.rows` and `state.indexes` as disjoint fields and must not reenter
primary access through the same database. Deletion deltas require no new-parent
lookup; retain the existing deletion check closure that returns true.

Minima can use the default safely for the first change. It still has repeated
directory/payload work in its existing `get` and `remove`; do not claim a
single-search Minima result. A later occupied-directory-entry override is a
separate, measurable improvement and must retain slot generation checks. The
SDK SlotArena remove currently returns a decoded value, so a second payload
decode can remain even with one directory search.

## Publication and quarantine

A backend capability belongs on unsafe `Backend`, with a conservative default
false. The relevant fact is whether opening its writable module guard can
publish on a callback refusal, rather than which ordered-container family it
uses. Nyxus and Minima admit the in-place callback path. Hylix does not.

For an admitted backend, the successful callback performs:

1. `Indexes::prepare(indexes, id, Some(old), None, check)` with immutable state.
2. `gate.begin()` immediately before the first persistent change.
3. `Indexes::commit(indexes, id, delta)`.
4. Return success, then the row-storage hook removes/retires the primary.
5. Finish the backend write, then call `gate.finish()`.

No fallible expression may return an ordinary error after step 2. Unexpected
index commit, row removal, owner Drop/retirement or backend publication failures
trap while the native database remains poisoned. IC execution supplies rollback;
native callers discard/restore the complete failed Store/provider image. Scope
or provider failure at outer frame completion still follows the SDK's existing
whole-image failure policy; this helper does not create a new savepoint.

Preflight errors before step 2 leave all rows/indexes unchanged and the native
database healthy. There is no need for a new guard, transaction object, enum of
mutation modes, mutable-row escape or extra trait bound on application tables.

Hylix should still skip the planner for an admitted leaf, using its current
read-preflight followed by write-publication pattern. The SDK's
`hylix::write` marks the decoded module record dirty as soon as the write guard
opens; it is published at frame end. Running fallible preflight inside that
write guard causes a publication even when no logical edit is accepted.
Keeping Hylix preflight read-only avoids that physical regression and removes
one primary-presence walk and all graph scratch without inventing a stable
prepared-entry API.

## Custom preparation is a deliberate behavior decision

The current graph path calls `gate.begin()` before `Head::erase`, and
`Head::erase` prepares its old index delta. Consequently, a custom definition
that returns an error for deletion currently causes a trap and native
quarantine, rather than returning that error normally.

Moving leaf preparation before `gate.begin()` returns its original error with
no mutation. That agrees with the documented preflight contract, but is a
behavior correction as well as an optimization. Do not describe it as exact
preservation of the old custom-error behavior. Record and test the decision
explicitly. Under the proposed narrow scope, graph-based removal aliases retain
their current behavior; a general audit of custom deletion constraints is a
separate issue and must not be disguised as part of the timing improvement.

Ordinary ordered/unique/foreign deletion projections of valid unchanged rows
have already been admitted. Custom definitions remain responsible for pure,
complete preparation and exact commit/retirement. The optimization must call
their actual prepare/commit methods; clearing a table or removing only primary
storage would skip their contract.

## Qualification before promotion

Keep the unoptimized IC baseline and its source/artifact receipts. Then compare
both remove aliases with identical populations, keys, row/index observations,
returned deletion counts, whole-frame instructions, API instructions, latency,
provider traffic, allocations and prepared Wasm size. Use native comparison
counts to explain a measured gap, not as an instruction percentage.

The focused correctness cases are:

- Missing/present primary with each zero budget, positive short bytes, exact
  one-row bytes, and larger limits; short-byte refusal decodes no Minima row.
- Zero, one and four indexes, sparse absent/present keys, outgoing foreign keys
  and an owning row; every displaced owner retires exactly once.
- Custom prepare refusal before mutation and custom commit/owner-retirement
  panic after `begin`; the latter quarantines native state and rolls back the
  actual IC execution.
- Incoming Cascade/Restrict/SetNull and self-FKs continue through the original
  planner; cyclic and shared-descendant outcomes are unchanged.
- Hylix expected refusal produces no dirty-module publication; Minima stale
  slot identities remain corruption, never an accepted directory-only hit.
- `remove_many` root ordering/deduplication, its examined-root budgets and
  `clear_table` behavior remain unchanged.

This change can remain local to Ashroot. The native Entry is already supplied
by the SDK collection facade; no SDK runtime change, new stored field layout,
additional journal or new application API is required. Source-policy digests
still change when the covered implementation files change. Qualify lifecycle
behavior with the actual candidate images; unchanged field layout alone does
not establish that an older artifact is admitted by KEEP or conversion.

Source review: [deletion and root gate](../../../ashroot/src/database.rs),
[planner admission order](../../../ashroot/src/planner.rs),
[row-storage/backend contracts](../../../ashroot/src/backend/mod.rs),
[native entry access](../../../ashroot/src/backend/native.rs),
[Minima directory and slots](../../../ashroot/src/backend/minima.rs), and
[Hylix record dirty marking](../../../cdk-rsx/ver1/crates/cdk-rsx-store/src/hylix.rs).
