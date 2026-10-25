# Ranked destruction: the boundary for removing outgoing ledgers

Compiled `Retained` visitors plus a saved cursor are **insufficient** to replace
Store's outgoing ledger under the current author API and upgrade contract. A
shared kernel path is plausible for a restricted representation: keep eager exact
inbound counts, prove typed old/new publication, and preserve an immutable bounded
destruction layout until every active and retired resource using it is gone.
That needs representation metadata beyond today's traits. It is not implemented
or selected. This updates the earlier [payload-tracing assessment](native-payload-tracing-2026-10-18.md),
without proposing a general tracing collector.

The [fresh selected profile](selected-coarse-profile-2026-10-19.md) places release
and retain at 7.67% and 5.76% of the diagnostic total, with allocation 5.68% and
reclaim 3.62%. It includes 14.88% instrumentation overhead and changed placement.
Those categories include necessary target updates and real payload work; none
is a predicted saving from deleting edges. The [source receipt](qualification/ranked-destruction-boundary-2026-10-19/receipt.json)
pins selected `8b239b71` and the read-only Motoko checkout reviewed here.

## What the replacement must still prove

| Current property | Consequence for a payload-derived path |
| --- | --- |
| The counted source→target trie proves the source owns the released count. | Safe raw `release(from, to)` cannot simply subtract inbound counts. A trusted collection-author publication operation must derive old/new occurrences from admitted current storage. Ordinary application code cannot forge that authority. |
| `ReferenceChanges` publishes additions before removals, with alias multiplicity. | Preserve immediate exact counts, checked overflow, rank/domain/serial/owner admission, target and source revisions, and cache/view coherence. Moving a slot produces no delta. Last-detach/reattach remains valid within its existing boundary. |
| Current reclaim removes one counted edge, then allocations, then the descriptor. | Seal retired payloads; persist a bounded cursor with each atomic count change. Do not recursively drain descendants, free later cursor input, or replay a consumed reference after KEEP. IC traps must roll back cursor and counts together. |
| Replacement/removal releases old references before their bytes disappear. | A retirement-only scanner cannot recover overwritten values. Ordinary publication must still release removed occurrences at the existing point, and destruction visits only the remaining logical live values. |

The shared-layer interface belongs in Store as a checked/trusted author protocol;
Store must not depend on Collections or an application registry. Derived app types
can emit static descriptions automatically. Raw arbitrary-edge resources and
unsupported custom collections retain explicit edge evidence as current resource
capabilities. Ranked acyclicity follows the existing strictly decreasing depth;
unranked cycles still require their current cycle/reverse-index proof. A typed
scanner does not justify dropping that machinery for them.

## Where a simple visitor stops working

`Retained::visit_references` accepts a whole value and an arbitrary Rust callback.
It has no resumable cursor or frozen physical traversal description. `GRAPH` and
`REFERENCE_GRAPH` describe contracts/reference depth, rather than an executable
old-layout visitor. A kind or truncated schema key is not a sufficient exact
layout dispatcher.

Small fixed Cells and immutable Slices offer the cleanest initial boundary:
checked field offsets, active union tags and bounded length/stride segments.
Reference-free bytes already have no outgoing edges. Maps and pools require more:
only their **logical live entries** count. `Map::clear` visits current entries
before resetting root/used/free metadata; split copies and free slots retain stale
bytes. IndirectMap values are live through the current key index→private arena-slot
binding. Scanning allocations or every initialized private slot would double-release
old copies. A collection must supply frozen bounded liveness geometry, not just a
field visitor.

Multiplicity can make scanning worse: one source with N aliases to one child has
one counted edge today, released in one reclaim unit. A payload scan may need N
visits and cold-page accesses. Bounded chunk aggregation cannot assume an unbounded
temporary map. Cleanup progress under churn, install instruction bounds and the
meaning of the existing budget must be proved explicitly; relabelling visits as
units would not preserve them.

## Upgrade closure is the decisive constraint

Current Store reclaims without knowing the Rust payload type. A temporary type
may have retired resources even when absent from the active root graph. The new
binary performs actor `drain_root` before/after conversion, so old compiled visitor
functions cannot be assumed present. Requiring all historical Rust types forever,
or a new mandatory complete drain in the old binary, would worsen the existing
upgrade contract and developer experience.

A persisted immutable bounded layout/cursor can avoid that closure problem. It
must cover exact slot/tag/reference ABI and collection geometry, reject unsupported
Store/plan versions before interpreting bytes, and remain until all active/retired
users finish. It is Store metadata, not an independent application live root.
Migration attaches converted target references before detaching the source; retired
old bytes keep their old description. This is additional shared runtime complexity,
not something the current visitor trait already provides. A simpler compact
counted-index allocation remains a separate option in the [allocation review](graph-allocation-2026-10-18.md).

Motoko's enhanced visitor walks a uniform tagged `Value` representation and slices
array suffixes. That demonstrates bounded traversal with a common object layout;
it does not supply a visitor for arbitrary Rust retained slots. Its persistence
`TypeDescriptor` stores Candid type blobs plus relative offsets for compatibility,
not the GC pointer program. These are source facts from local compiler `b93f048c`,
not a claim that it is the measured Motoko compiler artifact. The useful analogue
is preserving an interpretable representation across reclamation and upgrade,
without preserving obsolete application callbacks.

No implementation or additional build is justified by the profile alone. A future
bounded Cell/Slice experiment would first need to separate pair-index work from
mandatory target updates and expose the high-multiplicity/cold-payload case. The
same full work, limits, rollback, aliases and upgrade semantics remain acceptance
conditions.
