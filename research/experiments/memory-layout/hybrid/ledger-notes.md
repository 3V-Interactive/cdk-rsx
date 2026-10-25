# Populated ledger workload

[`sim/ledger.py`](../sim/ledger.py) models three independently named B+trees:
balances, allowances and reservations. Their default nominal occupied-slot shares
are 60%, 25% and 15%. This is a synthetic ledger memory algorithm, not a port of
the RRT financial API or its retry/recovery protocol. The generator never reads
the placement policy or future addresses.

## Population and scale

`target_bytes` is the **per-canister sum of occupied native slot capacities**:
each node/value payload plus the model's 16-byte object header, rounded to its
power-of-two size class. It is neither logical value bytes nor a large empty
reservation. Counts maximize each map's stated share without exceeding that
nominal goal. Actual backing reservation, allocator metadata, arena padding and
split/runtime peaks are policy results and must be reported separately.

Default value extents are 128/192/64 bytes. Node payloads are 4,032 bytes, fitting
a 4,096-byte nominal slot; a 64-byte node header leaves 248 key/link entries.
Bulk-loaded leaves and internal nodes initially use up to 186 entries (75%).
Top and final partial nodes keep their actual smaller counts. All extents hold
resident records; only accessed/mutated host objects are materialized.

| Nominal goal | Balances / allowances / reservations records | Heights | Occupied slots | Value payload | Node extents |
| --- | --- | --- | ---: | ---: | ---: |
| 2 GiB | 4,632,508 / 1,930,191 / 2,145,413 | 3 / 3 / 3 | 2,147,483,392 B | 1,100,864,128 B | 189,806,400 B |
| 4 GiB | 9,265,001 / 3,860,415 / 4,290,891 | 4 / 3 / 3 | 4,294,967,040 B | 2,201,736,832 B | 379,600,704 B |

`describe(config)` also reports each level's count, populated key/link bytes,
unused node-entry capacity, object count and exact geometry. `record_counts`
overrides the target for small oracles; `value_sizes`, `map_weights`, `node_bytes`,
`leaf_fill` and `branch_fill` expose representation assumptions.

Setup emits `populate` runs for each map's node levels and values. The agreed
contract is `id_prefix` ending in `:`, canonical decimal ordinals, `count`, `size`,
`owner`, `collection`, `role`, `lifetime`, `arena` and `pool`. Runs occur only in
unmeasured setup. Nodes use the declared long-lived `tree` pool; controls and
values use `shared`, all in `retained`. An ID lookup reveals its existing occupied
slot, with no new allocation, initialization or placement decision. The allocator
still owns and charges its actual descriptor/free-list/table algorithms.

Population order is explicit: map control, root-to-leaf level pools, then values,
in map order. Initial keys are sorted multiples of four. Free gaps in the **key
space** permit genuine new keys; they do not represent unoccupied value slots.
New values and split nodes use ordinary allocations with fresh stable IDs.

## Accesses and state

Keys are fixed eight-byte Nat64 account/record IDs, and links are eight bytes.
Initial, inserted and updated amounts are bounded to Nat64 for their eight-byte writes.
A lookup reads the map control, node count/tag header, each eight-byte key actually
compared by binary search, and the selected eight-byte child/value link. It then
reads up to 32 bytes of the chosen value. This narrow-access algorithm is a
declared layout hypothesis; it does not claim that the current Rust getter
copies these ranges rather than a complete native slot. Other key widths need
their own trace algorithm.

Transactions cycle through a two-account transfer, an allowance transfer, a
reservation and its release. Transfers write both balances; allowance transfers
also decrement a separately routed allowance. Reservation/release moves one unit
between a balance and a reservation. Initial balances/allowances are one million
units and reservations zero. Every commit checks that balances plus reservations
still equal initial supply. An unfinished reservation stays live. The allowance
key is a synthetic source-account projection, not a complete account-pair schema.

`insert_every` applies to reservation cycles. Inserts allocate a value and shift
the leaf suffix with an explicit overlapping copy. Full leaves split; old entry
runs copy to the new sibling **before** any left-side shift overwrites their
source. Both sibling links, parent separators and an eventual new root are
explicit writes. Full internal nodes split recursively. Deletes shift remaining
leaf entries, retire the value and update count/control fields. They do not merge
or retire underfull nodes; that retention is part of this workload's geometry.
No hypothetical Store ownership or authority fee is invented.

`leaf_fill=branch_fill=1`, `insert_every=1` and `insert_pattern="hot-leaf"`
guarantee leaf and internal splits at the large target. Enabling
`delete_reservations` supplies insert/split/delete churn. Values are freed only
after their reservation is released. Ordinary uniform/hot cases default to
narrow updates with no insertion. Uniform keys span the whole local map;
hot traffic sends 90% of selections into the hottest 0.1%, independently of
canister assignment. Defaults are configurable and deterministic by seed.

## Execution and runtime overlay

`commits` is per canister. `batch_size=1` versus `32` preserves transactions and
business state while changing physical entries. All root/index/control reads
share one entry's A64/D64 union; each new entry starts fresh sets.

The optional `runtime_overlay` adds one **synthetic self-call-driven batch
workflow**, not an exact RRT reconstruction. A fresh ingress saves a 128-byte
head, 192-byte progress, 40-byte ready record and 256-byte request, and uses a
512-byte transient encode buffer. A fresh self-call receiver consumes ready
work, uses transient decoding scratch, processes the business batch while
updating progress and saves a 96-byte result. A fresh reply callback reads that
result and retires the saved request/workflow. Retained and transient lifetimes
remain in hard-disjoint arenas but use the same global heap tracking coordinates.
Pure-ledger controls default to no overlay. This does not simulate Reactor peer
delivery, unknown outcomes, financial replay windows, root upgrades or timeouts.

## API and validation

The runner uses `scenarios()`, `events(config, seed)`, `expected_work(config)` and
`describe(config)`. Scenarios include a 16 MiB smoke, 2/4 GiB uniform/hot at batch
1/32, growth/churn and selected mixed cases. Logical range traces do not carry
concrete encoded ledger bytes. Independent state/content tests establish the
business and structural semantics; replay digests establish policy equivalence.

```sh
python3 -m unittest discover -s research/memory-layout/sim -p test_ledger.py -v
```

The twelve focused tests pass. A separate bottom-up materialized tree verifies
the implicit base, root-to-leaf paths and sibling order. An independent dictionary
checks inserts/deletes and values; sparse/materialized snapshots and supply agree.
A byte-array oracle checks splits at position zero, before/after the midpoint and
the end, including copy-before-overwrite ordering. The allocator integration test
compares every map/level's first/middle/last addresses and complete measured
footprints, work, final-state/placement digests and physical memory fields for
all three policies. Only host materialization diagnostics may differ.

An independent review also exercised 880 mixed mutations, checks every reachable
encoded node and rejects an injected old split-order bug; see
[`ledger-byte-results.json`](ledger-byte-results.json). Target endpoint smokes
with eight commits represented 8.76M/17.51M initial objects while materializing
49/51 objects on the host. These are model assurance and tractability checks,
not IC performance measurements or a qualification of the omitted guarantees.
