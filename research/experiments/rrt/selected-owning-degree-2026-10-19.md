# Selected ownership degree and ranked private graph slots

The existing native event probe was refreshed on selected `8b239b71`, including
NativeMap execution/Node heads and pooled parallel results. All eight unchanged
workflow cases pass; the analyzer reproduces exact descriptor degrees, active and
retired counters, and `2n−1` live graph nodes at every checkpoint. The [receipt and
replay audit](qualification/selected-owning-degree-2026-10-19/receipt.json) preserve
542 unchanged inputs, patch, commands, raw events and summaries. Build took 48.05 s;
three copied binaries ran concurrently in under one second. Instrumented elapsed
fields are not performance results. The target was released after compilation.

## First-inline storage is now a small population

| Native workload | Graph extent allocation B | Always-single-ranked extent B | Share | Ranked sources peaking at ≥9: graph allocation B |
| --- | ---: | ---: | ---: | ---: |
| Tiny sequential, either mode | 29,952 | 512 | 1.71% | 16,128 |
| External 304 B sequential, either mode | 115,968 | 512 | 0.44% | 32,512 |
| Fallback 1 KiB sequential, either mode | 115,968 | 512 | 0.44% | 32,512 |
| Four-way parallel | 93,440 | 512 | 0.55% | 7,936 |
| Eight two-peer Reactor roundtrips | 58,624 | 3,072 | 5.24% | 16,128 |

These are cumulative allocator extents including setup, not live backing,
instruction costs or a promotion simulation. Every single-actor case's eligible
512 B belongs to setup; work-created sources have no lifetime-single candidates.
Reactor has 2,048 eligible work bytes. The [historical trace](graph-degree-2026-10-19.md)
contained singleton Node and StoredOutcome Cells that selected pooling removed.
Its earlier 21.3% parallel bound must not be carried forward. A first-edge
implementation is not recommended from these refreshed cases.

The current ranked execution-map source peaks at 17 distinct targets for tiny
sequential work, 49 for owning sequential work, 25 for roundtrips and 13 for the
parallel case. Owning sequential Node-map sources peak at two, including temporary
old+new ownership during positive-before-negative replacement. Parallel Node maps
peak at seven and each accounts for 12,544 cumulative graph bytes over the three
rounds. Thus a source can have high allocation churn without high live degree.
The high-degree column classifies whole source histories; it does not say when a
threshold would fire or how much traffic a candidate saves. None of these fixtures
is the full Fourcans or Chat graph, timeout/error path or IC scheduler.

## Source-private graph slots are a plausible narrower kernel change

For a **ranked source**, existing admission enforces strictly lower ranked targets.
Consequently none of its outgoing leaves appears in an unrestricted target's
incoming reverse list. Current graph roots, parent/child links and traversal paths
are kernel-private: `ResourceMeta` exposes the payload root, not the ownership
root; there is no public graph-allocation enumeration. The existing graph's use
of BlockId does not itself make these node identities an application contract.

Address-only slots can therefore follow the existing IndirectMap authority proof,
without inventing per-slot generations: admit the current source's full store,
serial, owner, state and rank; derive addresses only through its current structure;
update/unlink every surviving root/parent link before freeing a node; and do not
reuse an old traversal path after structural mutation. No callback or await may
intervene. Slab/control BlockIds retain their current incarnation/owner checks.
A copied source identity still fails after descriptor reuse. Unranked sources
remain on the existing full reverse-index representation. Do not generalize from
an unranked source that merely happens to have ranked children today.

A private 64-byte slot can hold an explicit leaf/branch tag plus full local target
slot/serial/count or bit/left/right links. Source admission supplies the StoreId;
this is already how current leaf bytes reconstruct target identity. Use a named
outgoing mode and a fresh Store format, preserving exact distinct edge counts,
alias multiplicity, inbound arithmetic, rank checks and revision/cache coherence.
No abandoned-format reader or application payload migration is needed.

The current 64-byte class costs a 256-byte control plus a 4,096-byte first slab,
with 62 slots. At nine distinct targets the ordinary 17 graph nodes already occupy
4,352 bytes. A bounded one-way promotion at nine has a geometry-based starting
point; unconditional pooling penalizes small owners. Copy the at-most-15 old nodes
when adding the ninth target without changing target counts, publish the new root
and mode before freeing old nodes, discard old paths, and reload descriptors after
allocation/free because heads, revisions and pool controls can change. No demotion
or threshold sweep is needed for a first native prototype. High churn may still
help below that live-byte crossover, but requires measured time and reserve data.

Existing public pool helpers admit ACTIVE resources. Reclamation also needs a
narrow internal release for an already-admitted RETIRED ranked source, rather than
weakening public admission. Drain graph nodes before freeing their controls/slabs;
otherwise a saved edge could lead into reclaimed storage. Empty-slab release may
free backing immediately, so paths must never follow it afterward. Keep existing
exact target counts and deferred child disposal. Cleanup work units are internal:
a changed definition is acceptable only with bounded operations, reliable progress
and unchanged public lifetime/rollback behavior.

Account graph metadata honestly in `private_slots`, `private_slot_bytes`, reserved
slabs, backing blocks and controls. Do not hide it as payload savings. Preserve
stable/retained cross-backing targets and shared aliases. A native prototype still
needs exact graph models for promotion, mixed ranked/unranked sources, old-address
reuse, failure/overflow, last detach/reattach and budget-one retirement; actual IC
rollback/KEEP and unchanged SDK/RRT costs remain later gates.

This supports one isolated shared Store prototype, not production adoption. It
retains generic layout-independent destruction and avoids the retired-type closure
problem in the [payload-derived destruction assessment](ranked-destruction-boundary-2026-10-19.md).
It is independent of e210, writer changes, compact ValueSlot and held wire changes.
