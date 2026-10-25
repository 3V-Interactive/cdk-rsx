# Read-only status-owned node-map review

Reviewed experimental `13a5bb78` against selected `87e836c4`. No normal-state
source blocker was found. This is a separate, unselected representation;
the selected NativeMap integration must not import it through a broad tree copy.
No build, runtime edit or new test was performed by this reviewer.

Both Running and DefinitionChanged own the live map. Recovery captures that
original handle before changing status, so an executable mismatch retains
admitted work and unresolved addresses. Terminal node lookup returns Missing and
terminal node enumeration returns empty, matching the former empty-map behavior.
The physical CallIdentity ledger and driver finalization are unchanged; handler
exit remains independent of terminal status and result retention.

Completion captures the map, removes the root and checks emptiness before storing
the terminal status. Saved node locations retain the original map identity;
terminal progress is always republished. The change removes the replacement-map
allocation, not input/result/history/expiry ownership. Source migration preflights
live nodes and materializes a map only for live statuses. Parent links, joining
results and topology conversion retain the same path.

One failure-state policy becomes explicit: nonempty-after-root now returns
Corrupt and must abort/roll back the whole execution, whereas `87e836c4` retained
the unexpected nodes defensively. The [earlier audit](takt-terminal-node-ownership-2026-10-19.md)
found no supported producer of that state. Do not treat this as cancellation of
live descendants or release of physical permits. It is an invariant boundary,
and should remain documented when qualifying the experiment.

The native contract changes intentionally; an old `87e836c4` image is not an
unchecked KEEP target for this layout. If selected, qualify a changed-binary
pair for the new layout, including DefinitionChanged recovery, addressed waits,
early handler reply/late exit, TTL/forget, aliases and bounded cleanup. The
author's 52 focused native checks and resource-count regression are separate
evidence; they are not rerun or expanded by this source review.
