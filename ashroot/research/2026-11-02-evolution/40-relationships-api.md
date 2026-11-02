# Relationship actions and composable application operations

This iteration adds SetNull and bounded cyclic cascades. A single closed database
gate covers planning, validation and commit. Strong references remain owner-private.

Deletion first discovers all deleted row identities and nullable-reference edits.
Rows also deleted receive no pointless null edit. Group all null edits of one row
before validation, so business constraints see the complete candidate. Prepare
actual old/new index deltas without changing persisted data. Uniqueness checks
account for all affected/deleted identities; a temporary resource-free key map
rejects collisions between two new candidate values. Foreign checks use the
post-operation existence set. Only then commit the approved deletions and
nullable-field/index changes through the private row adapter. Expected refusal
leaves all table contents untouched; unexpected commit failure traps for IC rollback.

NullableProjection is an explicit unsafe author contract. Its preview lends a
well-formed, ownership-valid nullified candidate without altering the stored row
or acquiring/retiring its owners. Each intermediate preview need not satisfy
business validation; the library validates the complete grouped candidate. Its
clear method changes only resource-free reference fields and must match the
preview. Portable records can clone/copy for the preview; Hylix
owning rows can decode an inert descriptor snapshot and clear actual scalar
fields in-place at commit without copying nested stable payloads. No generic
ptr::read owner duplication, mutable-row escape or Drop repair is introduced.

Existing Restrict remains immediate. Cyclic cascades terminate by row identity
and share the same work limits as acyclic graphs. New schema declarations have
no fixed table/index arity; operation budgets bound actual dynamic work.

Application conveniences are upsert, bounded prefix batches with exact progress,
atomic-or-trap composition at the existing IC execution boundary, multi-root
remove/table-clear, and borrowed lazy primary/index row results. Prefix errors
keep successful earlier operations; atomic-or-trap invokes IC rollback and is
not a local savepoint or native rollback simulation. Iterators have explicit
visit budgets before user filtering, no result-sized eager buffers and no loans
crossing await. Ordinary writes validate outgoing foreign keys directly through
callbacks using the same synchronous Context; no staged foreign-check buffer
is allocated.
