# Takt retained-region IC access boundary

Source review only; no implementation, build or execution. The fixed-capacity
`879bad5d` tracing prototype and its nine actual-IC checks establish a useful
bounded persistence seam. They do not establish production Takt access, growth,
foreign ownership or pacing. This refines the
[post-Wire Store plan](post-wire-store-plan-2026-10-19.md), rather than predicting
savings from the outer turn counter.

The existing Store `with_retained_root_mut` admits the current resource kind,
schema, owner/liveness and allocation, exclusively lends initialized retained
bytes, refreshes coherent copies and publishes one resource revision. Its
`mutate_retained_block` passes a byte window without explicitly copying that
whole extent. This is a plausible coarse boundary: one engine-owned anchor,
private local links and short typed record loans. A loan must refer to the
compiled initialized representation with its tag/valid-bit and alignment
contract, not an arbitrary domain `Node<D,E>` containing owned Rust values.

The prototype's `ArenaHandle::command` holds `&mut Image` through the whole
callback. Takt cannot simply put `run_one` inside that callback. A user
`Definition::step` can reenter another engine operation; the existing root and
engine APIs permit this. Closing a head subloan while retaining the whole-image
borrow still blocks reentry. Production backing borrows must end before user
definitions, handlers and custom Native lowerers run. Reacquire access and
publish at the existing semantic point. Keep collector safepoints and temporary
birth protection separate from a monolithic exclusive borrow: no collection
may invalidate command-local values between those short loans. A private host
safepoint after the complete engine command is a simpler initial policy than
allowing arbitrary collection from application callbacks.

`Native` has a blanket implementation for every `Retained` type. Generic Data
and Error therefore can contain ordinary Store collection identities, not just
copied byte strings. Internal region links need no RC ledger, but foreign Store
references need an exact bridge. Keeping all bridge references until local sweep
is memory-safe but can delay observable last-alias invalidation after a record
is overwritten or removed. Preserve foreign publication/removal semantics or
explicitly constrain and prove the initial catalog; eventual drained counts
alone are not equivalence. Current `finalize_disposals` retires directly touched
disposal resources at inbound zero; it does not recursively release every
descendant in that same command. Logical execution/node lookup removal must
remain immediate even if local physical collection waits. A generation-checked
allocated local word is not independent lookup or cross-region authority.

For growth, use nonmoving segments/offsets, or close every loan and reacquire it
after relocation. Retained direct access does not imply stable-memory zero-copy
access: current Store direct methods reject stable placement. A future stable
backend needs bounded page reads/writeback and a sparse allocation index, not a
500-GiB byte scan or a whole-image serialization each call. Charge segment
initialization, frontier growth and foreign cleanup as well as pointer visits.
Bounded slices also need progress under repeated mutation of partially scanned
objects; fixed-size heads or bounded cards avoid relying on whole-object replay
for an arbitrarily large mutable array.

The complete catalog's concrete representation, pointer/foreign roles, enum
layout, local-ID format and collector continuation format must reach the saved
root contract before typed access. The prototype does this through
the arena handle's `HANDLE_ABI` and `IMAGE_CONTRACT`; its same-size reordered-trace
rejection is relevant evidence. A compatible binary may rebuild immutable
compiled descriptors after admission, but must never restore Rust pointers,
vtables or function-table identities from saved bytes. Roots, generations,
mark/dirty queues and active/sweep cursors remain persistent. A trap must roll
their publication and payload mutation back together; a normal returned domain
error is not an IC rollback. Changed contracts reject before casting, with no
legacy reader.

On the pinned IC, actual accesses and dirty pages, general-heap allocation and
emitted Wasm operations determine cost. A broad typed borrow itself does not
prove a broad copy or scan, and a narrow source edit does not prove fewer page
faults. The new post-Wire profile identifies workflow step/completion bodies as
the source inventory; it does not price these region mechanisms. Keep existing
instruction budgets, callback placement and full heavy work unchanged when an
actual candidate is measured.

Primary local source anchors: `ver1/crates/cdk-rsx-store/src/storage.rs`
(`with_retained_root_mut`, `mutate_retained_block`, `finalize_disposals`),
`ver1/crates/cdk-rsx-store/src/retained/value.rs` (`Native`),
`ver1/research/experiments/tracing-arena/src/durable.rs` at `879bad5d`
(`ArenaHandle::command`, `HANDLE_ABI`, `IMAGE_CONTRACT`), and
`rrt/crates/cdk-rsx-takt/src/engine.rs` (`execution_entry`, `node_entry`,
`save_node`, `save_execution`, `process`). The prototype's public pointer-bearing
publication is explicitly unsafe trusted infrastructure; a generated safe field
API remains work, not an achieved production claim.
