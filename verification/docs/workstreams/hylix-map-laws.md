# Hylix map lookup and point edits

A reducer that edits a balance needs to preserve every unrelated key. The
[owner collection laws](owner-collections.md) express this as a mathematical
`OCEdit`. These [Kani checks](../../tools/hylix_map_laws.py) exercise the
Rust implementation on bounded inputs. They require no scans or additional
checks in the SDK.

## Checked operations

The [runner](../../tools/hylix_map_laws.py) selects complete
[Map methods](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs),
including the search, traversal, comparison, offsets, child decoding,
`get`, `get_mut` and carrier codec. It includes the
[edit guard and its destructor](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/mod.rs),
the [Block codec](../../../cdk-rsx/crates/cdk-rsx-engine-hylix/src/arena.rs)
and [scalar codec and encoding workspace](../../../cdk-rsx/crates/cdk-rsx-engine-hylix/src/codec.rs).
The scalar macro is instantiated for `u64`. The stage supplies the module
namespace, minimal trait surfaces and inert compile-time policy bytes.
The [manifest](../../tools/hylix_map_laws.toml) pins the full SDK inputs,
including portions omitted from the stage.

| Harness | Scope and checked result |
| --- | --- |
| [all_ranks](../../proofs/hylix-map-laws/harnesses.rs) | Node counts 0 through 31 and an arbitrary unsigned query. Odd keys represent every hit and gap rank, giving 1,024 ordered comparison classes. Search stays within the live prefix, finds the exact row or insertion rank and takes at most five comparisons. These are representative ordered keys. |
| [value_plane](../../proofs/hylix-map-laws/harnesses.rs) | Every valid count and row of a nonempty node with arbitrary old and replacement values. The actual edit drops normally and issues one eight-byte write at the selected value, disjoint from the header, keys, children and every other live value. |
| [point_edit](../../proofs/hylix-map-laws/harnesses.rs) | One supplied shape after a split, with 16 rows on the left, the promoted key 33 and 15 on the right. Every unsigned query and replacement gets the correct old slot, exact write count, block identity, offset and payload within two node reads. An independent arbitrary key checks disjointness. The root descriptor and count survive encoding and fresh decoding. |
| [leaf_update](../../proofs/hylix-map-laws/leaf.rs) | Any strictly ordered pair of unsigned keys and arbitrary balances, query, replacement and observer. After normal drop and fresh descriptor decoding, `get` at the observer returns the new value only for a hit on that key. Misses write nothing. Updating an existing value to zero retains the key. |
| [partial_transfer](../../proofs/hylix-map-laws/leaf.rs) | A verification caller reads two existing, distinct, funded rows in either order. It accepts exactly positive amounts that leave the sender funded and fit at the receiver. Two sequential edits persist the exact debit and credit in the supplied bytes. A refusal writes nothing. The decoded descriptor retains both rows, with the expected lookup at an arbitrary key. |

The [split fixture](../../proofs/hylix-map-laws/harnesses.rs) observes
the exact storage operation. It rejects a subsequent provider read.
The [leaf fixture](../../proofs/hylix-map-laws/leaf.rs) instead applies
the write to actual bytes and reads them again. Both check requests for
the compiled 1,016-byte node and expose only initialized prefixes to the
visitor. An out-of-prefix access fails. Padding, uninitialized capacity
and full provider behavior remain outside these checks.

## Reproduce

Run in a committed, clean checkout with the provisioned [Kani installation](kani-provenance.md)
and its isolated toolchain.

```sh
python3 -B verification/tools/hylix_map_laws.py audit
python3 -B tests/verification/run.py test_hylix_map_laws
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/hylix_map_laws.py all
```

The audit checks sources and the obligation inventory. Only the last
command runs the solver. Each mutation reuses an invariant that must
pass on the original code. Swapping child selection must lose the last
key. Shifting the edit offset must fail the promoted value address check.
An extra write to the neighboring row must fail the one-write check even
when the last write still targets the correct row. Redirecting the second
slot's writes to the first must violate transfer readback even though
admission and the write count still agree. A timeout, uncovered
witness or failure at another location rejects the run.

## Boundaries

The [provider and scope](../../proofs/hylix-map-laws/storage.rs) supply
valid live blocks and successful context loans in one synchronous native
frame. The checks use a single-threaded TLS model. They exclude stale
generations, failed writes, forgotten guards, provider reentrancy, real
Arena publication, reopening after deployment, and IC rollback. No
arbitrary tree, insertion, deletion, balancing, owned payload, custom
comparator, Wasm or downstream implementation guarantee follows. Use
[packed node movement](packed-nodes-batch11.md) and the separate native
collection checks for complementary evidence. Reusing these results in
an application still requires connecting its state and operations to the
selected representation, bounds and premises.
