# Current Store and collection profiling — 17 October 2026

The accepted compact profile reproduces the current `acbb2d7` implementation with
fresh, isolated source copies and six freshly built wasm64 artifacts. It identifies
three separate costs: physical metadata writes during allocation/free, stable-read
access history during distributed lookups, and SDK work before entering the Store.
There is also measurable node decode/save work during Map rebalancing.

Canonical evidence is [the corrected v2 run](../../archive/artifacts/2026-10-17-current-profile-v2/results.json).
The complete production benchmark remains [234007](../../archive/benchmarks/reports/bench-2026-10-16-234007.md);
this diagnostic is for attribution, not a replacement performance suite.

## Ordinary operations and observer cost

These are instruction intervals inside the bound application operation, excluding
scope entry/exit. “Ordinary” calls the unchanged benchmark endpoint in the copied
control artifact. “Prepared control” uses the diagnostic endpoint with collectors
disabled; “profile + trace” enables both observers. Population, snapshot restoration,
Candid transport, verification and diagnostic serialization are outside these counters.

| Collection / placement | Entries | Operation | Ordinary | Prepared control | Profile + trace | Observer increase over prepared control |
|---|---:|---|---:|---:|---:|---:|
| deque / stable | 10,000 | `get_hit_batch32` | 261,341 | 261,220 | 708,475 | 171.2% |
| deque / stable | 10,000 | `push_back_single` | 423,483 | 423,366 | 494,726 | 16.9% |
| deque / stable | 100,000 | `get_hit_batch32` | 829,561 | 829,440 | 1,354,455 | 63.3% |
| deque / stable | 100,000 | `push_back_single` | 414,560 | 414,443 | 441,000 | 6.4% |
| node-store / retained | 10,000 | `insert-single` | 897,805 | 897,688 | 1,167,429 | 30.0% |
| node-store / retained | 100,000 | `remove-single` | 2,054,438 | 2,054,321 | 2,401,763 | 16.9% |
| node-store / stable | 10,000 | `insert-single` | 1,070,527 | 1,070,410 | 1,341,292 | 25.3% |
| node-store / stable | 100,000 | `remove-single` | 2,178,207 | 2,178,090 | 2,526,652 | 16.0% |

The copied ordinary endpoints differ from corresponding production benchmark rows
by only 2–62 inner instructions in these eight cases. They are still distinct
artifacts: the diagnostic exports and fixed buffers change the binary. In particular,
the observer increases the 10k distributed-read interval by 171%; optimizing based
on its gross Store/Sequence percentages would be misleading.

## NodeStore insertion at 10k

This specific insertion is a split case. The trace records one new Map node, two
allocation-group allocations, and three node-save passes. At a population of 10k,
empty-root construction and compact-root promotion are excluded; the node allocation
therefore identifies the split path by source interpretation. Dedicated split-span
counters were not added in this compact run.

The split allocates a new leaf and its value storage and updates the parent. There
are 60 backend writes in the measured operation. NodeStore also obtains a durable
ID by incrementing the Store token counter; its first write to the retained header
costs 81,085 gross instructions in both placements. The stable case includes buddy
and allocation-list writes of approximately 81k or 161k instructions.

This is not a representative no-split insertion. Improve the shared allocation and
metadata path, then compare split and non-split workloads separately. The namespace
anchor admission and fresh token are actual NodeStore work, not a full graph scan.

## NodeStore removal at 100k

The selected middle removal enters two rebalances, decodes eleven nodes, executes
five node-save passes, and frees three backing allocations. “Node-save pass” is the
precise interpretation of the historical `MapRepack` phase label: its function also
serializes branches and can enter the slot-update path. It does not mean five full
value-payload repacks.

The stable gross operation ledger assigns 572,340 exclusive instructions to Map
work, of which 331,467 are node decode and 152,872 node save/serialization. The
backend category contributes 1,610,076 gross instructions. These add with the
other exclusive categories to the instrumented interval, not to the ordinary
2,178,207-instruction result.

Several tiny physical writes under `StoreFree` are expensive:

| Event | Stable offset | Bytes | Gross event instructions |
|---:|---:|---:|---:|
| 57 | 2,957 | 1 | 80,999 |
| 71 | 1,101,876 | 1 | 160,999 |
| 75 | 10,228,768 | 8 | 161,006 |
| 107 | 10,350,112 | 8 | 161,006 |
| 130 | 5,317,152 | 8 | 161,006 |

These are not proportional to the number of copied bytes. They support examining
allocator metadata locality and whether shared slot/slab allocation can avoid
individual backing-list updates. A leaf-only pool changes only the covered leaf
allocation; it cannot be credited with eliminating every free above. Packed branch
repair is a separate collection-algorithm opportunity.

## Stable sequence reads and append

At 100k entries, 32 distributed Deque reads issue nine backend reads costing about
81k instructions apiece, mostly 8-byte private reads. At 10k entries, there are only
two such expensive reads. The ordinary inner intervals are 829,561 and 261,341,
respectively. The sequence header is read 32 times, and radix lookups repeatedly
visit parent ranges.

The IC stable-read path depends on prior access to each requested 4 KiB source
page. A first wholly unaccessed range can use a buffered copy; a request containing
an already accessed page can use native copying and acquire a larger mapping charge.
Observed backend order helps test that model, but it does not capture every SDK,
stack, heap or scratch access. Unique traced regions are not automatically billable
first touches. See the [IC region probe](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md).

A promising shared-access direction is reuse within a valid immutable scope and
batching of repeated header/radix reads. That should preserve revision and ownership
rules; broad permanent caching without invalidation would not be justified by this
profile. Speculative prewarming would merely move work unless whole-body cost falls.

The 100k append uses an existing chunk and issues only three writes:

| Write | Bytes | Gross event instructions |
|---|---:|---:|
| Stable value slot | 8 | 161,006 |
| Stable sequence header | 8 | 81,006 |
| Retained resource descriptor | 48 | 81,125 |

Its gross backend exclusive total is 403,903 of the 440,426-instruction `Operation`
span. There is little element-copy work to optimize in this case. Metadata/publication
placement and dirty-region count matter more. The 10k append crosses a chunk boundary
and allocates one private chunk slot; the two sizes are structurally different append cases.

A collection-layer follow-up is to examine whether the persisted tail slot is
redundant: for a nonempty sequence, its position follows from the first slot and
live length. Deriving it instead of publishing an extra header word could avoid
the separate stable-header write on an ordinary append. This is a proposal, not
an implemented or measured gain; empty sequences, front operations, pruning,
Ring and Log semantics need explicit validation. Retained header and descriptor
writes can share a physical region, so equivalent savings there must not be assumed.

## Root scope overhead

Prepared empty scopes cost about 92k instructions for read access and 95k for write
access, with only 249–265 instructions inside the empty application interval. They
are diagnostic controls, not application endpoints.

In the instrumented profiles, about 81.6k instructions remain exclusive to the
endpoint wrapper, while no individual empty-scope backend event exceeds 50k. A
plausible source is the SDK’s raw retained-anchor access during `RetainedMemory::reopen`,
which precedes the trait-level backend hooks and can warm the region later read by
`Store::open`. This is a source-supported inference, not a separately timed anchor
span. The profile does not establish that Store format-validation CPU alone accounts
for the 80k-scale cost.

A cached runtime Store/arena candidate should therefore be assessed using the full
body counter. Removing an early read can move a necessary first-touch charge into
the collection interval even when total work decreases.

## Qualification and the rejected checkpoint

The accepted run contains 144 samples, 48 groups and three exactly reproducing
trials. All outputs, IDs, lengths, changed values/absence and unaffected sentinels
are checked against independent host models; full populations are verified before
snapshots. Paired modes have identical before/after Store counters and memory capacities.

Both exclusive ledgers reconcile exactly. All six installed Wasms match their
recorded hashes. The 205 frozen and archived source files match; all 98 actual
compiled source inputs are covered. The corrected collector and its allocator,
trace and global-state borrow paths passed independent review.

The [first checkpoint](../../archive/artifacts/2026-10-17-current-profile/STATUS.md) is rejected.
Its post-timing result construction held a mutable global-state reference while
allocating vectors, which could reenter the instrumented allocator and borrow the
same state. The corrected collector copies fixed arrays and scalars into local
values before allocating. The six artifacts were rebuilt and all 144 samples rerun.
Every measured body/inner counter, phase ledger and ordered event reproduced exactly;
only the broader profiling start/end interval changed. The rejected bytes and source
archive remain preserved rather than silently replaced.

Machine-readable accepted evidence: [summary](../../archive/artifacts/2026-10-17-current-profile-v2/analysis/summary.csv),
[phases](../../archive/artifacts/2026-10-17-current-profile-v2/analysis/phases.csv),
[ordered backend events](../../archive/artifacts/2026-10-17-current-profile-v2/analysis/ordered-events.csv),
[observed footprints](../../archive/artifacts/2026-10-17-current-profile-v2/analysis/footprints.csv),
[execution and cleanup](../../archive/artifacts/2026-10-17-current-profile-v2/execution.json),
[analysis checks](../../archive/artifacts/2026-10-17-current-profile-v2/analysis/validation.json),
[independent review](../../archive/artifacts/2026-10-17-current-profile-v2/REVIEW.md).

Reproduction and limits are documented in the [experiment](../2026-10-17-profile/README.md)
and [runner guide](../2026-10-17-profile/runner/README.md). No production code
was changed by this diagnostic.
