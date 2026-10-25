# Grouped prefix initialization

Isolated candidate against `c2ae4fa`, with the unchanged `032600` full benchmark
as control. Source and tests are separate frozen patches. No production edits or
builds were made by this lane.

## Actual gap and change

The shared `initialize_payload` routine already writes a supplied prefix once
and zeroes only the remaining accessible tail. Ordinary and private allocation
use that path. Grouped allocation exposed only an empty-prefix operation, so
Map/NodeStore fresh value slabs were completely zeroed and then their payload
was written separately.

`StoreWrite::alloc_in_initialized(resource, group, len, prefix)` supplies the
missing common collection-author operation. Existing `alloc_in` is the zeroed
convenience call with an empty prefix. Its implementation is replaced by the
single initialized allocator path; there is no alternate legacy implementation.
Migration, birth-restricted construction and the native locality observer forward
the new operation. Birth checks and group/placement/ownership validation remain.

Map's fresh value slabs use this operation (or ordinary `alloc_initialized` for
ungrouped layouts). They skip only the later redundant payload write. Reused
slabs still publish their updated payload with the index, and every path publishes
the index/revision. Node index allocation itself remains unchanged. Values and
reference ledgers are gathered before a fresh slab is allocated; old slabs remain
live until their replacement is published. Reference accounting is unchanged.

## Initialization and cost boundaries

Prefix bounds are checked before allocation mutation. The existing allocation
initializer writes the complete accessible prefix and zero tail before returning
any handle, including reused or coalesced space. No claim about fresh-memory
provenance is needed, and no uninitialized capacity is exposed. Bytes beyond the
public allocation length remain inaccessible under the existing rules.

For a newly allocated Map payload slab, the candidate removes zero writes over
exactly the initialized prefix and its later duplicate payload publication call.
Spare capacity is still cleared. Stable-memory dirty-region savings are not
claimed: both old writes may already touch the same region. Native backing-call
counts and real IC instructions are separate evidence. Scalar inserts which do
not allocate a new slab may see no benefit; reuse, variable-size growth, leaf
splits and population must all be measured.

## Verification requested

Apply `source.patch` and `tests.patch` only in the measurement owner's source
window. Pinned `rustfmt` and `git apply --check` passed; no native or IC result is
claimed before the runner executes them.

New Store tests cover full/partial/empty prefixes, zero tails after reuse, both
placements, reopen, large group refills, stale identities, retirement, invalid
prefix and wrong-resource rollback. A diagnostic test compares native backing
calls with allocation followed by separate publication; its printed costs are
not IC instruction measurements.

Run Store unit tests plus `group_allocation`, `placement`, `storage_invariants`,
`storage_access`, `private_pool` and `storage_limits`. Run collection tests
`map`, `map_mutation`, `map_slots`, `map_bulk`, `map_packed_branches`, `nodes`,
`nodes_cursor`, and the normal upgrade tests. Existing reference-bearing Map
mutation/bulk tests are especially relevant: old/new value references and exact
multiplicity must survive repacking. Check the native locality binary compiles,
and run normal build-time API/architecture checks for all StoreWrite adapters.

The ordinary IC screen should include Map/NodeStore population, fresh insert,
variable-value mutation and clear, with unrelated families as controls. Compare
both measured instruction intervals and all committed memory metrics. Final
acceptance requires the full combined matrix and actual lifecycle/rollback gates.
