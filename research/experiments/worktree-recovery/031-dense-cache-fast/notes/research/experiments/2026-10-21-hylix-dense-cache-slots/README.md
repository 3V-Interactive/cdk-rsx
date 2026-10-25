# Dense fixed cache controls

Isolated source experiment on MAIN `3e3215ded04e7cbec57bfdfd2d3ca3baac404f0b`.
Runtime scope is `engine-hylix/src/working_set.rs`; the public API, persisted arena
format, geometry limits and allocation/generation/range checks remain intact.
This tree replaces the old Rc<Segment> machinery. Payload pooling still uses Rc
ownership, with no pool ownership change on a cache hit. No compatibility path or
platform, collection, scheduler, application or benchmark change is included.

One lazily allocated fixed Box contains all controls, outside RefCell<State>.
The offset table, FIFO and dirty list store u16 slot IDs. Config still limits
slots to 16,384, with a compile-time ID-domain assertion and checked index
conversion. A scoped pin is one pointer and checks its count before increment;
Drop releases it on normal return, error or unwind. A contained write/copy uses
the loaded slot directly, avoiding the previous temporary Rc pin and second
offset lookup. An all-pinned miss uses initialized callback-local scratch without
adding a cache slot or allocating a Segment Rc. Pool payload geometry and FIFO
rotation, dirty-span merging/flush ordering and clean cross-frame reuse persist.

Measured pinned-native geometry is 64 bytes/control, 8 bytes/Pin and Option<Pin>,
24 bytes/Buffer and 2 bytes/slot ID. Default controls occupy 16 KiB for 256 slots;
the legal maximum needs 1 MiB. Controls initialize on first fill, even if only
one slot is used. This can cost more for sparse caches. FIFO/dirty element width
falls from eight to two bytes; HashMap buckets can retain padding, so a smaller
value type does not establish smaller buckets. The backing allocation's actual
IC region placement and touched pages are unmeasured.

Unsafe assumptions are local and explicit. The fixed Box is never replaced while
a control/payload loan lives. Control references remain shared; each payload
owner is separately behind UnsafeCell, and independent pin/dirty metadata uses
Cells. State's mutation borrow or exclusive WorkingSet access plus zero pins
must protect every refill/mutable byte reference. No mutable reference spans
neighboring controls or the whole payload pool. Slot IDs do not escape the
working set or persist. On failed fill, no lookup/FIFO/dirty identity is published;
one vacant ID is consumed before allocating another, and the initialized payload
lease is released. Query/discard/teardown check all views/pins before changing
state and release the control Box, table/list allocations and pooled buffers.
Native rollback still needs whole-image restoration after a provider trap.

Native SDK passes **176 unit/integration + 30 doctests**; RRts passes **134 + 5**:
345 total, none failed/ignored/filtered. Ten engine unit tests cover fixed
control/payload stability through map/FIFO/pool growth under an outer pin,
all-pinned fallback, both callback error/unwind paths, discard rejection before
state changes, checked pin overflow, zero allocation/unchanged pool ownership on
1,024 hits, initialized neighbor spans, eviction reuse and failed refill cleanup.
Existing full-suite ownership, dirty-list, readonly, stale-generation, memmove,
reopen and recovery tests pass unchanged. Source snapshots verify 606 package
inputs unchanged through tests. Full SDK/RRts locked offline metadata and both
canonical builder CLI entry points pass. Commands, logs and hashes are outside
the sparse tree at `rrt/tmp/hylix-round3-20261021/dense-cache-slots/`.

This is a structural hypothesis for reducing scattered control writes. Zero
allocation and one-word guards do not prove fewer metered instructions or lower
heap fees. The earlier slab-Rc screen regressed despite removing Global control
allocation; see the [research ledger](../../next-hylix-optimization.md). No Wasm
build, linked opcode check, actual IC lifecycle gate, populated-map or Heavy16
run has been performed here. Read-only source safety review passes for the local
alias/drop assumptions. Compare exact whole-call instructions, latency, memory
and work against frozen MAIN, independently of other candidates. Stop if the
added control/index machinery outweighs its benefit.
