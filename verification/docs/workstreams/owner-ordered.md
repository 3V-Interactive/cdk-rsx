# Check ordered Map and Set pages

Use [OwnerOrdered](../../proofs/app-kit/OwnerOrdered.tla) from either
[model target](app-kit.md#choose-a-proof-target) to check which keys an
application selects, the values returned and where the next scan starts.
The application supplies the key type, strict order and eligibility rules.
A finite TLA+ function represents a map. Its domain or any finite set can
serve as the keys. A Rust implementation can keep its own tree, index or
packed key format.

## Model a query

An order desk ranks bids by decreasing price and increasing arrival ID.
Both fields participate in the cursor. Resuming by price alone can miss
other orders at that price.

```tla
O == INSTANCE OwnerOrdered
Before(x,y) == x[1] > y[1] \/ (x[1] = y[1] /\ x[2] < y[2])
Eligible(m, floor) == {k \in DOMAIN m : k[1] >= floor /\ m[k] > 0}
Page(m, floor, cursor, count) ==
    O!Page(Eligible(m, floor), Before, cursor, count)
Check(m, floor, cursor, count, actualKeys, actualRows) ==
    /\ O!PageOK(Eligible(m, floor), Before, cursor, count, actualKeys)
    /\ O!Rows(m, actualKeys) = actualRows
```

Check `O!StrictOrder(universe, Before)` on a small finite universe including
absent keys, range bounds and deleted cursors. It tests strict ordering on
every triple. Use an invariant to check the application's observations
against `Check`. Passing a faulty read as a guard on an action could hide
the failing execution. For an independent check, derive the expected
eligibility and order from business rules, then read the actual keys and
values from the application.

| Operation | Meaning |
| --- | --- |
| `O!Empty`, `O!Put(m,k,v)`, `O!Remove(m,k)` | Empty, insert or replace, and remove if present |
| `O!Edit(m,k,v)` | Replace only an existing value |
| `O!Read(m,k)` | `<<>>` for absence, `<<v>>` when present, including a stored zero |
| `O!First(keys,Before)` | `<<>>` or `<<k>>` for the first eligible key |
| `O!Range(keys,Before,low,high)` | Key set between `O!Included(k)`, `O!Excluded(k)` or `O!Unbounded` bounds in scan order |
| `O!Page(keys,Before,cursor,n)` | Up to n keys in order, starting at `<<>>` or strictly after `<<k>>` |
| `O!Rows(m,ks)` | Sequence of `<<key,value>>` pairs in the supplied key order |

Use `O!BoundsOK(Before,low,high)` before invoking a Rust-style range on
client inputs. It rejects reversed bounds and equal double exclusions.
`PageOK` checks the size, order, membership, uniqueness and that every
unreturned eligible key comes later. It does this without calling `Page`.
A page with limit zero is empty. A deleted cursor key still defines a cut.
Several pages can only be concatenated into a complete result for a fixed
snapshot. For live updates, model the intervening writes or check a version
on every request. Keep only the cursor or version across an await.

## Exercise both backends

Export the kit and run the [editable example](../../proofs/owner-ordered/BookPages.tla)
with the [pinned jar](async-delivery.md#run-the-checks). Use fresh paths.

```sh
cdk-rsx model export --target portable kit
cdk-rsx model check --target portable --tlc-jar "$jar" \
  --model kit/verification/proofs/owner-ordered/BookPages.tla \
  --witness NeverFull --witness NeverStoredZero \
  --witness NeverClaimed --witness NeverRefused --out-dir result
```

The example visits 81 maps with four possible keys and three values per
slot including absence. It checks bounds, cursor cuts, writes and the
owner's decision to claim a whole funded bid or refuse. Four negative
controls in the checkout runner must detect a late tie, repeated cursor,
short page and hidden zero.

From a provisioned SDK checkout run the [comparison](../../proofs/owner-ordered/check.py)
with the pinned compiler and a fresh output directory.

```sh
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
python3 -B verification/proofs/owner-ordered/check.py --native \
  --jar "$jar" --output tmp/ordered-check
```

The [native fixture](../../proofs/owner-ordered/native.rs) scans real Nyxus and
Hylix maps and sets with encoded unsigned keys. It reads an empty book,
40 bids, a book after cursor deletion and a book after replacement and
insertion. [NativePages](../../proofs/owner-ordered/NativePages.tla) checks
100 query pairs per engine, including full scans, against logical
price and arrival pairs. Each engine also supplies a real inclusive
cursor read. Separate controls substitute only the map page, only the set
page or a single wrong value. Each must violate `Agreement`.

The model and native checks cover these finite inputs. The host,
compiler, observation adapter and successful allocation are trusted.
The native check covers page reads after the named writes. It leaves
an application's matching algorithm, physical B-tree correctness,
arbitrary histories, upgrades and installed Wasm open. See also the
[SMT range and ledger laws](owner-collections.md) and
[installed graph comparisons](reducer-graph.md#compare-an-installed-path).
