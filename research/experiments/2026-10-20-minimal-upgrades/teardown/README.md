# Old-code transient teardown

This is implemented source with native checks, not an actual-IC upgrade result.
Base `9082d60a`; SDK backing release is the separate commit `44afb8c8` (integrated
on main as `d1300a7c`). The direct retained allocator and module/ABI conversion
fixture belong to the other implementation lanes.

The default `cdk_rsx::transient::TransientAllocator` delegates to the platform
RuntimeAllocator on Wasm and counts real successful allocations. Failed realloc
keeps the original block; successful realloc still owns one block. Retained
containers select their own allocator. There is no global allocation mode,
per-row ownership check, reference-count repair or counter reset.

`static_canister!` now requires an explicit `shutdown` function. Its old-code
pre_upgrade runs outside executor context: physical callback/executor gate,
owner business/root check, owner shutdown, SDK timer/executor capacity release,
then final physical/inventory/zero-allocation checks. Only then does it write
`0x324e41454c435453` at bootstrap+80. Success executes no allocating code after
this handoff. Init/post_upgrade clear that marker before normal startup. The
early ABI guard must require the clean marker before reset, including when a
controller attempts to skip pre_upgrade; that guard is a separate integration.

The owner's shutdown calls `run_registered` with one static `TransientRoot`
inventory (`name`, `clear`, `is_clear`) for the runtime lifetime. Clear callbacks
run with the old binary. Every `is_clear` is pure and allocation-free. The
inventory is checked again after SDK destructor execution, so a timer future
that recreates a registered TLS cache cannot silently leave a zero-allocation
retained-Rc alias behind. Reclaimable TLS `take` detaches a value before Drop;
inspection does not initialize a default or allocate backing.

Library hooks break scheduler/driver, workflow-binding and cleanup/command
cycles. Stop controller wakes first, detach controller timers, clear workflow/
event/cleanup bindings, clear shared scheduler registrations, and drop app and
cache TLS roots. Hooks detach Rc-bearing collections under their RefCell borrow
and drop them outside it. Runtime hooks refuse live physical permits/work and
unresolved addressed transport/event bindings; they do not clear durable queues
or manufacture completed work. The owner must first enforce its full drain and
active-borrow checks. Shared scheduler shutdown is the final driver cycle break;
other hooks drop their weak leases without invoking ordinary lease removal.

Zero transient blocks is only a leak sentinel. Registered TLS owns the supported
static boundary. A retained Rc clone allocates no block: native tests verify
that an inventoried clone is actually dropped and its strong count returns to
one, and that a later destructor recreating it is rejected. A deliberate
unregistered clone remains alive after an empty inventory, demonstrating this
limit explicitly. Arbitrary unregistered statics, forgotten clones and strong
retained-data cycles are unsupported; do not infer their safety from the block
counter. The separate actual fixture must use the allocator-parameterized retained
Rc across repeated KEEP, and must invoke old services after rejected upgrade to
prove rollback restores old TLS, allocator and data.

The [native receipt](native-receipt.json), compressed source pins and two logs
record **134 passing checks**: SDK 7 unit +7 docs, runtime crates 107 unit/
integration +13 docs. This includes existing executor cancellation/destructor
and timer behavior, zero-backing idle inspection/restart, physical shutdown
refusal, real scheduler↔driver and Cleanup↔Commands Rc cycles, final inventory
recreation rejection and allocation/reallocation accounting. All 539 captured
source inputs stayed unchanged during the final checks. The pinned compiler,
content fingerprints, locked/offline metadata and exclusive contract-pair target
with 16 jobs were used. Final warm checks took 0.59s and 1.17s; no Wasm or Heavy16
performance claim follows from those native times.

Integration prerequisites: wire `shutdown` and a static inventory into the two
existing bench macro calls (Fourcans and arena-probe), select TransientAllocator
as the new fixture's global allocator, integrate the retained arena/module
contracts, and require bootstrap+80 in the early guard. Those app/fixture paths
are owned by the module lane and were intentionally not edited here. Focused
crate tests compile without the still-unwired bench targets. Evidence also lives
outside sparse worktrees at `rrt/tmp/perf-round12/minimal-teardown/`.
