# Ordered Map/Set: bounded surplus borrowing

Candidate against `a86104512464a5c1f25e7bf1491f4347144469ce`, ordinary benchmark
`041451`. This is an isolated, unmeasured candidate; the manifest freezes its
source and tests. Measurement owns native builds and PocketIC execution.

Independent source/test review passed for patch
`73be14dff9afe461062b7cab41445882fbe60cafd226afe7b293f89d82f67924`.
The reviewer reconstructed all three output files from the immutable baseline
and checked occupancy, overflow bounds, payload ordering and reference handling.
Native and IC qualification remain pending.

## Source finding

`clear(limit)` already removes a leaf prefix in one deletion. For a nonroot
leaf it stops at one entry below the occupancy minimum, then invokes ordinary
rebalancing. That repair transfers only one entry from a right sibling whenever
the sibling has surplus. Consequently a left leaf at its minimum can repeatedly
lose one entry, borrow one, and descend again while its sibling remains above
minimum. Each pass decodes and publishes nodes, rewrites leaf/slab content as
needed, and publishes the resource metadata.

The baseline 100,000-entry full clear costs about 5.551 billion retained and
6.133 billion stable body instructions across 98 bounded calls. These are the
whole workload measurements, not an attribution of every instruction to repair.

## Change

The existing statically dispatched deletion selector gains one internal
right-leaf transfer operation. Ordinary deletion keeps its existing
`push(remove(0))` operation. `FirstBatch` instead transfers
`min(donor_surplus, remaining_budget + 1)` entries together. The extra one repairs
the current one-entry deficit; the rest supplies the next prefix deletion.
An exhausted budget still transfers exactly one entry. No application option,
new persistent field, layout version or Store-specific path is added.

For minimum `m` and donor size `m+s`, transferring `t <= s` gives recipient
`m-1+t` and donor `m+s-t`: both satisfy occupancy and capacity. `FirstBatch`
always descends child zero, so its specialization applies only to a right leaf;
left borrowing and all branch repairs retain their ordinary behavior. The
parent separator becomes the donor's first remaining key. Leaf links do not
change.

Payload movement retains the existing destination-before-source save order.
References are neither retained nor released when moving entries. Actual prefix
deletion releases the saved ledgers once, without decoding values. The existing
Store revision publication invalidates prior cursors. The deletion budget is
still the number of removed entries, not an instruction cap; a repair moves at
most one leaf's surplus.

With an eight-entry donor surplus and a sufficient budget, this segment needs
two descent/repair iterations instead of nine. This is source-level operation
count reasoning, not a measured instruction prediction. On the IC, repeated
accesses are often already warm or dirty; skipping a write does not imply saving
another mapping charge. The IC advisor reviewed this interpretation and called
for small-budget controls as well as full clear, both memory placements.

## Qualification and acceptance

New tests cover a minimum left/full right leaf across budgets 0/1/2/8/16/17/31/
32/48/unbounded, stale cursors, reopen and subsequent ordinary mutations. A
seven-entry leaf/branch profile exercises odd capacities, deep topology,
separator order and forward leaf links. Variable-size values with repeated
references exercise cross-slab movement and exact ledger multiplicity; their
decoder deliberately fails if clear attempts to decode values. A separate
variable-text survivor test checks every retained payload byte after repair. Both placements
are covered. Existing shuffled 6,001-entry topology checks and collection tests
remain applicable.

Requested native checks: Collections lib tests, `map_bulk`, `map_slots`,
`map_navigation`, and scoped Map/Set tests if available under their current
target names. The measurement owner selects the exact commands from the
workspace. The unchanged ordinary Map+Set catalogs at 100 and 100,000 entries,
both placements, screen all point/read/mutation/scan/clear controls. No speedup
is claimed before those results. If ordinary point controls regress materially,
the generic dispatch/code-generation change needs examination even though their
source transfer operation is unchanged.

The earlier fixed-key leaf binary-search idea remains unimplemented. Prior
pooled Map leaves and adaptive Hash node layouts remain rejected; this candidate
does not change allocation geometry.
