# Bounded clear: where the remaining work is

Baseline: `a861045`, full three-trial suite `2026-10-17-041451`. These are sums of
98 ordinary updates, each removing at most 1024 entries. They are not one message
or an upgrade paused by deterministic time slicing.

| Collection, 100000 entries | Retained body instructions | Stable body instructions |
| --- | ---: | ---: |
| RadixMap | 15807063438 | 17721469340 |
| HashMap | 10907924178 | 11599232340 |
| HashSet | 10874818078 | 11566127318 |
| Map | 5551155149 | 6132845335 |
| Set | 4661982337 | 5278742508 |

These identify costs inside each fixture, not matched cross-algorithm ratios:
Hash/Radix and the older BTree Map use different key traces. Message overhead is
small beside these totals. The source establishes repeated work; it does not yet
assign a precise instruction percentage to traversal versus allocator operations.

## Current mechanics

`RadixMap::clear` creates a cursor and finds its first key for every entry, then
calls `remove`, which admits metadata again, descends from the root again, loads
owned prefix/child vectors, removes the terminal and repairs/compresses its path.
It publishes metadata per entry. Fixed scalar values are now inline, so the large
scalar clear cost remains even after their separate payload allocations disappeared.
A later structural erase traversal can retain a path within one bounded call,
remove terminals directly and compress/write each affected node once. This round
does not implement that additional candidate.

`HashMap::clear_step` likewise creates a fresh cursor per entry. The cursor reads
an entry header and decodes its key; `remove_inner` admits metadata, hashes that
key, repeats the root-to-leaf search and header/key decoding, rewrites its leaf,
possibly searches from the root again to prune, releases the entry and publishes
metadata. `HashSet` delegates to that implementation. This is the selected narrow
structural batching target: none of that key decoding, hashing or repeated search
is needed to erase an already located entry.

`Map::clear` already uses `FirstBatch`, deleting a leaf prefix per descent.
However, its common rebalancer borrows just one item from a sibling with surplus.
That is sufficient after single-item deletion but can leave a bulk-drained leaf
underfull, repeatedly refilling it with one item only to clear it on the next
iteration. The separate Map owner is examining surplus transfer; duplicating that
work here would not help. The allocator owner independently targets grouped
release; Hash and Radix use private slots and are outside that grouped-free change.

## Hash structural candidate

The isolated [Hash clear candidate](hash-clear) admits the map once, walks child
indices ascending, drains leaf groups from the end, and follows each collision
chain head first. This is exactly the existing cursor/removal order. A partial
leaf is written once; an exhausted leaf is freed; only changed surviving ancestor
arrays are rewritten. Root and length are published at the end of the call.
Normal keyed removal, collection format, resource identity and the Store API stay
unchanged. The recursion is bounded by the existing sixteen-nibble directory
limit; it holds bounded node data and stops loading new children at budget exhaustion.

Every removed entry still uses the existing header and `release_entry` path. That
path visits every saved key/value reference occurrence before freeing its private
or ordinary payload. The candidate does not decode K/V or call custom hashes.
No application callback runs between freeing a child and publishing its repaired
parent link. The outer mutation boundary traps failures so the IC rolls back the
whole message. Zero budget remains an immediate no-op without admission; positive
budgets retain normal type/liveness checks. Surviving handles remain attached to
the same resource, and normal mutations continue to invalidate old cursors.

“One root/length publication” does not mean one revision write overall. Existing
per-entry free, node-write and reference-release APIs still update metadata and
revision. They remain deliberately unchanged to isolate the collection algorithm.
The IC advisor also cautions that repeated writes within a batch often target
already-dirty regions; eliminating one write does not imply saving a fresh 80k
charge each time.

The baseline-compatible native diagnostic records delegated-u64 hash/decode/
equality counts and successful backing reads/writes for fresh 4096-entry maps and
budgets 1/32/1024 in both placements. Those are logical access requests, not IC
instructions or physical page counts. Measurement owns its execution and the
unchanged full HashMap/HashSet API screen. Qualification must cover exact surviving
order, partial collision chains, deep branches, mixed payload allocations,
duplicate key/value references, no-op/stale cursors, reopen/refill and rollback.

The baseline diagnostic passed. For budgets 1, 32 and 1024 it recorded exactly
1/32/1024 hashes, 2/64/2048 key decodes and 1/32/1024 equality checks on either
placement. At budget 1024, retained storage made 17554 backing reads and 8705
writes. Stable placement made 16111 stable plus 1442 retained reads, and 3457
stable plus 5248 retained writes. Neither backing grew. The
[execution log](../../archive/artifacts/2026-10-17-round5/hash-clear-diagnostic/baseline.log)
records requested byte counts as well. Candidate counters and IC measurements
remain pending; these baseline counts do not yet quantify instruction savings.

The prior Radix auxiliary32 stable residual is a separate placement-sensitive
issue, not evidence that clear scans unrelated memory. Its fixed corpus and exact
results were audited in the [Round 4 note](../2026-10-17-round4/radix-inline/residual-review.md).
No new locality variant is part of this clear candidate.
