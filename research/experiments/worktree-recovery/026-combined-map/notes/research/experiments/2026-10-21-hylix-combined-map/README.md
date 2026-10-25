# Combined encoded Map insertion and removal

This isolated candidate combines the runtime and tests from encoded removal
`6f459a30` and single-search insertion `a0b219ec`, both based on
`b5b4cf05429f1b37ae68bd365d70934df2b8582a`. The branch is
`experiment/hylix-combined-map-20261021`. No component kernel/package
documentation or standalone benchmark result is imported as combined evidence.

Insertion searches each node once and retains an encoded leaf plus only the
ancestor suffix that must absorb splits. Replacement has one caller-owned
displaced-value slot, no node workspace allocation, and one value-span write.
Splits propagate upward by moving initialized encodings. Removal and rebalancing
also move encoded planes, decoding only a returned key/value. Retirement and
consuming conversion still decode the owners they consume. Both superseded
insertion and removal implementations are absent; there is no fallback path.

The shared `open_entry` helper permits one extra entry only in insertion's
transient overflow workspace, which splits before publication. Removal calls
it only when strengthening a minimum-sized child. Persisted node capacity,
layout, codecs and carrier remain unchanged. Single-search insertion can change
valid occupancy. Its read-only recursion keeps ancestor provider views alive
until absence is known; that can increase transient pin/buffer residency even
though only the necessary split suffix is copied. Complete-workload screening
must measure this tradeoff.

Both components' tests are retained together. The combined mixed models cover
insertion/replacement/removal/reopen/drain at capacities 31, 27, 7 and 3, plus
uneven 19/37, 53/9 and 17/1537-byte codecs. Adversarial cases cover both rotations
and merge directions, internal replacement and root collapse. Owning non-Copy
String keys, unique/shared Blob values, exact allocation identities, query
snapshots, zero-sized Set values, padding, stale generations and complete owner
reclamation are included. Single-search, replacement-allocation and provider-pin
assertions execute against the combined implementation.

The first combined SDK run exposed an occupancy-dependent fault-injection
fixture: deleting the first of 96 sorted rows now needs one write, so its second
injection was never reached. The final fixture removes/retires row 0 before
the snapshot, making the target leaf minimum-sized, then faults deletion of
row 1. All three original post-write failure points and complete image/carrier/
allocation-ledger restoration assertions remain. The original failure and its
matching source guard are preserved; no runtime fix or assertion relaxation
was needed.

Native evidence, exact commands, full locked offline SDK/RRts metadata and
before/after source hashes live outside the checkout at
`/srv/shared/code/icrustmem/rrt/tmp/hylix-round2-20261021/combined-map/`.
The final SDK Hylix/Collections/Store suite with `working-set-profile` passes
206 tests, including 30 doctests, with none failed, ignored or filtered.
The RRts Common/Reactor/Rechain/Takt suite passes another 139 tests, including
five doctests, with none failed, ignored or filtered. All 605 guarded source
inputs match before and after the final qualification.
This candidate has no canonical Wasm, lifecycle or Heavy16 result. The
standalone components' measured benefits are not additive evidence; root/core
must screen and qualify this exact combined source before selection.
