# Independent singleton leaf replacement review

Read-only review of `d9edb282698affc2a06168a12be9d7c9fcc6b98a` against
`8efd07be36f47c0da408f5ffa4b368ff047da92f`, on 2026-10-19. No source blocker
found. This review ran no build or tests and changed no candidate files. The five
production files and new integration test matched both the frozen Git blobs and
the [author's recorded source hashes](../../rrt/research/qualification/singleton-leaf-reuse-2026-10-19/receipt.json).

`ReferenceChanges::apply` attempts the optimization only for two coalesced,
oppositely signed nonzero deltas. Store requires a single outgoing leaf whose
complete old ResourceId and full count match the negative delta. A partial old
alias therefore declines; a new target cannot already occur elsewhere in that
one-leaf source. Other parents' old/new aliases remain in the targets' exact
inbound totals. Canceled third identities conservatively keep the ordinary path.

Both targets must have immutable saved ranks. Their leaves have no incoming
reverse-list consumers, so rewriting this private leaf requires no neighbor
repair. A ranked source still strictly descends to the new target; a ranked
target cannot return to an unrestricted source. Self edges remain rejected.
The singleton tree has no branch ordering to repair when its target serial
changes; later ordinary insertion/removal traverses the rewritten leaf normally.
Unrestricted targets, multiple leaves, mismatched counts and no-op/zero-count
forms decline without persisted mutation.

All three complete identities, owner/liveness/backing support, leaf ownership
and allocation incarnation are admitted before the first write. Incoming-count
and descriptor revision arithmetic are checked first. New inbound custody is
saved before old custody is released. No application callback or await observes
the intermediate graph. Public independent retain/release operations keep their
existing behavior. The ordinary migration wrapper forwards; BirthWrite declines
and therefore keeps its per-attachment constructor capture and authority checks.

The existing descriptor-save path invalidates object reads, patches cached
control bytes and updates the current Write's descriptor cache. The leaf's
extent/incarnation do not change, so its block-admission cache remains valid.
No typed payload schema, rank, root, persisted layout or resource capability is
invented. Source revisions still increase conservatively; they are not an exact
allocation-operation counter.

Zero inbound disposal still enters the existing deferred set. An old target can
be reattached before finalization; outgoing descendants remain counted until
ordinary bounded reclaim releases them. Reusing the leaf removes allocation
churn without adding deferred cleanup or a second reclamation mechanism.
Mutation failures still abort the complete IC execution. The native fault
fixture simulates that rollback; the implementation adds no journal and cannot
continue after a backing-write failure.

The new tests cover multiplicity/identity order, cross-arena placement, fallback,
shared custody, same-scope reattachment, bounded cleanup across reopen, stale
resources/leaves, overflow and backing-write failures. Their source and receipts
were inspected, not rerun. The reported 132 focused native passes and 11-pair
mechanism screen do not establish IC or application performance. Full SDK,
matched-workload and actual IC rollback/KEEP qualification remain selection gates.
