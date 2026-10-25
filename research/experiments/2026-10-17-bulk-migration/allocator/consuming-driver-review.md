# Independent consuming-driver physical-ownership review

Read-only review of the driver peer worktree. No peer/main source edits or native
builds were performed. Final source revision:
`6c8f9990839637badef9fdd8a98ada9b6f39571e`.

Reviewed source SHA-256:

| File | SHA-256 |
| --- | --- |
| Store `module/consuming.rs` | `bbdd19aa72ba92425f9b4ff746f794ffe3280fabab1f30a1c3705cebbe99998e` |
| Collections `map/consuming.rs` | `9e30bb41f5fa93dda78a61373cd50c0ba031589606ac32cd7f427e1a4afbd0d0` |
| Collections `map/consuming_tests.rs` | `9ef37fcc8d6c0f7b1a667f120348dc5fbba13092b32538114760d10fffe8b265` |

No blocking physical-ownership issue was found. The scope is an installation-only
flat reference-free Map probe, not staged consumption or nested graph conversion.
The actual IC cost/rollback/peak gate remains independent.

## Authority and source detachment

Declaration checks that the selected source appears once directly in the old
root and has one persistent inbound occurrence. The target cannot retain that
source, and must attach the replacement once directly. Existing adopted
attachments can survive by identity. The context only exposes a read capability;
mapper/observer state must be owned and `'static`, and receives no Store
capability. Consumption starts after declaration and its reader borrow end.

`Exclusive` has private fields and no Clone/Copy implementation. Only this
installation driver constructs it, and the collection consumes it into its owned
continuation. Trusted `ConsumingCollection` implementations remain responsible
for their declared create/step/finish obligations, as with other raw Store
collection infrastructure.

The Map constructor evaluates codec contracts and requires key, old value and
new value reference depths to be `Some(0)` at compile time. Therefore freeing
source leaves needs no per-entry edge release or nested adoption machinery.
The final negative probes generate code with `cargo build --offline --locked
--target host`, rather than relying on `cargo check`, so their generic inline
const assertions actually execute during monomorphization. The positive owned
snapshot builds; reference-bearing key/old-value/new-value, forged authority,
captured source reader and declaration writer probes all reject for the intended
compiler diagnostic. All seven contract probes pass.

`begin` validates source metadata/layout, captures the first leaf, and publishes
`root = None, len = 0` before destruction. The saved groups/layout and next-leaf
frontier live in owned State. No ordinary source search follows a dangling branch
pointer. Compact roots and empty Maps use the same protocol without requiring
allocation groups.

## Whole-leaf release and allocator accounting

Each step loads owned entries and saves the next `NodeId` and slab identity.
It charges and fully decodes each old value, calls the mapper, then writes the
ordinary target entry before releasing any source allocation. After the input
leaf's owned iteration ends, it updates the next frontier, frees the old payload
and index, then trims only that source's regular groups with a fragment budget.
There is no borrowed backing slice or old payload location used after free.

The ordinary `free` path unlinks source allocation-list membership, revokes its
live-start/incarnation authority and checked cache entry, publishes its source
revision and updates live/allocated counters. Group release/trim transfer only
free extents to shared buddy space. Target allocations mint fresh identities;
disjoint live source/target blocks cannot be coalesced or revoked by that
transfer. The target uses the same saved placement as the source.

Source branches intentionally remain allocated but detached. Their embedded
child links can point at released/reused addresses; no code traverses those
branches again. Post-cutover generic disposal walks the resource allocation list
and group controls, not collection child payloads. Since each leaf free already
unlinked its source membership, cleanup cannot double-free the target allocations
which later reuse those addresses. Private pool slots are never treated as these
regular Map groups.

The existing `free` + `trim_group` API is sufficient; the driver introduced no
allocator fields, batch-free API, ownership-transfer shortcut or ordinary-path
check. Trim's bounded fragment count does not promise every arbitrary target
size fits; compatible shared extents become reusable as demonstrated by tests.

## Publication and rollback

The one task runs within `Migration::apply_atomic`; it creates no per-entry
resources, so the existing birth ledger stays constant-size for this probe.
The complete target is validated before the new root is constructed/published.
The old root is then disposed through the existing cleanup protocol; adopted
attachments remain protected by target edges. No partial source state or cursor
is committed between calls, no declaration is replayed after destructive progress,
and no journal or local rollback was added.

Any mapper, observer, budget or persistence failure traps the installation and
relies on the IC's whole-execution rollback. Native tests provide a snapshot host.
The full source and old callable root must be restored after failure, rather than
leaving a resumable partially consumed source. Internal bounded leaf steps do not
reset the installation's total instruction or memory-access budget.

## Evidence read and qualification limits

The peer's final six native tests pass. They cover both placements; empty,
compact/promotion and multi-leaf sources; unchanged adopted identity/data; actual
reopens and repeated installation; later target writes; one declaration/one mapper
call per item; surviving/hidden aliases and unattached replacement rejection;
early/middle/final release traps restoring both full memory images and stats; and
actual final target allocation offsets matching former live source offsets with
different incarnations.

This native driver fixture is scalar (`u64` → `u128`). It does not by itself
qualify variable/heterogeneous or large payload consumption, nor complete
conversion peak memory or actual IC rollback. Those claims require the separate
matched IC fixture and any additional source-specific probes. The allocator
lane's own lower-level handoff tests independently cover 4,032/32,704-byte chunks,
live sentinels, warmed stale admissions and unchanged physical/accounting totals.

Final receipts in the driver lane:

| Receipt | SHA-256 |
| --- | --- |
| `evidence/native-flat-final.txt` | `fa2efbb7d7f81bb95229d1db9e02410a095ac7858d50375e05592a1f8081eb67` |
| `evidence/contracts-flat-final.txt` | `ac86bb5626327eb0a14191f1ea69d8ae44507f0caa9c00e7d555734dc3489cb8` |
| `evidence/source-flat-final.sha256` | `1a5bcbac0016e7e64b83063dcc0d90e383d23c45157ed2de82f47edd86918340` |
| `evidence/source-flat-final-after.sha256` | `1a5bcbac0016e7e64b83063dcc0d90e383d23c45157ed2de82f47edd86918340` |

Before/after inventories are byte-identical. These files and the compiler-probe
sources/stdout/stderr are owned and preserved by the driver peer. No source change
was requested by this review; the final frozen source has no unresolved physical
ownership, cache or accounting finding.

## Research-only one-child design sanity check

Read the separate `exclusive-child-design.md` proposal at driver research commit
`1b18f15`. It is not implemented or qualified by the flat source review above.
The proposed order is sound for its explicitly bounded one-level scope: prove
the old module's direct occurrence and sole inbound edge, then separately prove
the Map inside its private record. Both child and outer target frames must omit
both old identities before the first destructive step. Attaching the new Map
once in the new child and attaching that child once in the new root are distinct
required checks; the wrapper task must preserve both proofs.

Creating the fresh `ModuleRef<T>` during declaration retains its still-empty new
Map before population, which is safe within the same atomic installation.
Unchanged adopted children temporarily acquire a second inbound occurrence;
post-cutover old-module disposal removes only the old occurrence. The old module
and source Map must remain alive until cutover. Generic cleanup then releases
the detached source through the existing allocation-list protocol. No early
module retirement, per-entry module-record reread or new graph scan is needed.

Keep all declarations/reader borrows finished before running the Map task, carry
both forbidden old IDs in the bounded module wrapper, and reject deeper nesting
explicitly. Opaque-child alias, placement, ownership, rollback and actual IC
performance/peak gates are still required before selecting such an extension.
