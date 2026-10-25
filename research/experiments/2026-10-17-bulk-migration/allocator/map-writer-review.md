# Independent physical review of the Map sorted writer

Read-only review of the Map peer's current candidate, against ordinary sorted
`Map::put` at baseline `1eadee26811bbee62521ae24abee52154adda695`.
No native build, peer edit or main-tree mutation was performed in this review.
Final source revision: `ad36f0c108c702f7d5b87b6d9dd633ccca4ac300`.

Reviewed writer SHA-256:
`c4835d34e8658adcae7ba2e316d9d1c71c840ad881ac5c76ef283ab69ddc7003`.
Reviewed final test SHA-256:
`f94848dd0573a892ded38524231aa209ccdf40f02a543c1a4272b047ff5c50d1`.

No blocking physical correctness issue was found in this source. Performance
selection remains an independent actual IC gate.

## Allocation and slab lifetime

`push` uses the ordinary entry encoder and payload/reference byte accounting.
It flushes at each actual capacity crossing, then reloads the leaf and slab.
This preserves allocate-before-free growth transitions and avoids retaining
`Payload::Stored` addresses into a slab that `save_with_slab` just replaced.
Compact promotion allocates the promoted node/slab before freeing the compact
node, matching the existing ordinary promotion order.

Before splitting `c+1` entries, the writer materializes the actual preceding
`c`-record leaf. It then allocates the right node/slab from the gathered right
entries while the left slab remains live, and saves the left half with that
full-history slab. This reproduces the source-supported allocation sequence for
heterogeneous value bytes and reference ledgers; it does not estimate history
by doubling a half-leaf payload. Fixed reference-free slot reuse still goes
through ordinary `save_slots` and the compiled slab reserve policy.

The writer keeps owned key/entry/branch buffers, never a borrowed backing slice.
`flush_leaf`, promotion and splitting reload current payload locations after
publication. `finish` consumes the final buffer, so no stale stored location
survives the session. There is no manual slab free in this new writer; the
existing checked `save_with_slab` / `free_node` routines own those transitions.

## Branches, references and bounded publication

Right-spine split propagation allocates each new right branch before rewriting
the old left branch, then carries its separator upward. Unsplitting parents stay
dirty in owned buffers; already allocated right branches carry valid saved
children. `finish` writes the pending leaf and every dirty parent before saving
the target metadata. `RebuildCollection::copy` calls this finish before saving a
durable frame/cursor or returning a completed task. IC message rollback remains
the atomicity mechanism; no journal or destructor-based publication was added.

New references are retained exactly once when an entry is accepted. Leaf
repacking, compact promotion and splitting move ledger bytes without another
retain/release cycle. Nested tasks finish before their containing entry is
inserted. The writer's target handle stays private to the conversion session;
ordinary endpoints cannot observe its unpublished transient prefix.

Strictly increasing keys are established by the frozen source scan and saved
cursor protocol, including separately replayed active entries. `SortedWriter`
is crate-private and has no unchecked public sorted-input constructor. An empty
session neither allocates nor republishes metadata. Ordinary Map methods and
geometry remain unchanged; only conversion sessions select this writer.

## Native evidence reviewed and requested refinement

The peer's six native tests inspect node/slab `BlockId`, capacity, key sequence,
slot offsets and topology against ordinary sorted insertion, plus Store stats.
They cover real reopen after bounded batches, scalar/set, framed 2064-byte and
fixed 2048-byte values, heterogeneous values, odd seven-entry leaves, later
31→32 growth / 32→33 split, removal, clear and refill. The exact footprint
comparison is stronger than checking only total reserved bytes.

One test-strength gap was reported to the peer: child callability after clear
does not establish reference-count correctness, because an unreferenced ordinary
resource can remain callable. The final frozen tests address it: exact child
inbound count equals inserted entries after every bounded publication and real
reopen, then equals zero after clear. The final six-test native receipt passes,
as do all 31 existing conversion/replay tests (10 dynamic, 6 module-reference,
2 new-collection, 13 typed upgrades). No review request remains unresolved.

Receipts in the Map lane's `evidence/` directory:

| Receipt | SHA-256 |
| --- | --- |
| `history-writer-native.log` | `06e6e5485d52800d0643e38e45740de882f4296e47d781c59f17ac81fb5ca7a9` |
| `history-writer-replay.log` | `9b4160d05a5e27d35ec5d916170ae85bec02183d68b1e708ff49b142a64bd7ba` |

These receipts were read directly from the peer worktree after its source pin;
the Map peer owns preserving the matching raw receipts in its evidence commit.

## Existing copied / Set-algebra helper follow-up

Independently reviewed frozen follow-up
`63959132aabb057df02aa9112d40dedf82a73b1b`. This is separate from the initial
conversion candidate and requires its own actual IC performance gate.

`Map::copied` decodes each owned source item before handing it to the writer.
The source remains unchanged and the target has a fresh resource identity, so
the admitted source cursor remains valid across target writes. Empty copies
return a fresh empty handle without allocating a writer leaf. `Set::copied`
inherits this path. The change preserves the existing placement/capability and
handle-alias semantics of these APIs.

Union/intersection/difference retain their two-cursor merge and termination
rules. Each selected key is strictly greater than the preceding output; equality
consumes both input positions and emits the left representative once (or none
for difference). Dropping the decoded right representative is only a transient
Rust value drop, not persistent reference release. The writer retains references
for exactly the selected output keys. No Store/backing borrow survives a cursor
step or writer call, and finish completes before the new handle returns.

Generalizing writer methods to `S: StoreWrite + ?Sized` changes the accepted
capability signature, without changing allocation, repack or split sequencing.
Unordered `from_iter`/`extend`, arbitrary `filter_map` and ordinary Map operations
remain unchanged. No unchecked public sorted-input promise was added.

Final runtime hashes:

| File | SHA-256 |
| --- | --- |
| `map/bulk.rs` | `2fb8c859a045fa53475db4333d1245bc65bb65e06e46a39587a2520a21c275d1` |
| `map/sorted_writer.rs` | `c74c0c04a48c6111c591204bde6e707735599e51d8a8d0becc3e210b2e85c0ff` |

The read receipts pass 9 native controls and 48 existing semantic/replay tests.
They compare copied/merged target addresses, capacities, slot offsets and stats
with ordinary construction from descending-source profiles, preserving source
metadata. Copied child edges are checked at 194→97→0; Set key edges at 388/145→0
with a deliberately ordering-equal, encoding-distinct left representative after
real reopen. This closes the important reference/representative evidence case.
No blocking source-review finding remains.

| Follow-up receipt | SHA-256 |
| --- | --- |
| `ordered-authoring-native.log` | `61ce1ab5d7be5f25837a4cb5edfccb71be6996c89900e6291b8343faf580a3ee` |
| `ordered-authoring-semantics.log` | `6b37cd3729fbec84f9cfde03e389a149999f72cfbccb6d6a0eed8abf6a86eb1c` |
