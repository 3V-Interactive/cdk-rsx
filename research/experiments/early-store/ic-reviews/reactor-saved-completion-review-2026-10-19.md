# Reactor saved-completion sharing: independent IC review

Read-only review of frozen `1ee070bf` on `dacd875f` finds no source blocker for
the isolated prototype. The [receipt](reactor-saved-completion-review-2026-10-19.json)
pins five exact source files. This review ran no builds or tests, and makes no
performance or actual IC lifecycle claim. The candidate has no descriptor cache
or counted-publication changes.

Response/Event processing keeps the already-saved immutable ByteSlot rather than
materializing body bytes into a Vec and allocating a replacement resource. The
private ProcessFrame carries a copied typed slot, with no borrowed arena pointer.
Completion publication retains that same resource while the inbox still owns it;
only then does the wake run and the outer operation remove the inbox entry.
There is no gap in persistent custody. If a wake consumes or fences the completion,
the inbox remains an owner until outer removal. No Store loan or Runtime index
borrow spans the wake. Public result/take methods still return owned Vec bytes
before releasing their saved edge; callers cannot mutate the shared resource.

Producer, kind, expected route, fence and duplicate checks keep their previous
order and decisions. Response routes still validate UTF8. Unused completion origin
operation bytes are no longer materialized, but remain owned and later released
through SavedFrame. Routed Request/Notify and public frame inspection preserve
their original decoding. No interface, saved ABI, format or reader-version rule
changes. Ordinary saved-contract admission still precedes typed interpretation;
the existing complete graph visitor carries aliases through native reopen and
KEEP. IC rollback owns atomic restoration of completion, inbox and heap indexes.

The author's 34 native tests include Response/Event sizes 0 through 1,800,001,
inline/external identity equality, reopen, last detach and bounded cleanup;
wrong-producer/kind/route/duplicate/fence preservation; and a late host-snapshot
abort before retry. The wake test reenters Runtime readiness and scheduler permit
accounting. These are useful source/native boundaries, not an actual IC rollback
or changed-binary KEEP gate. No extra tests were executed by this review.

The concrete cost opportunity is avoiding body materialization, new payload
allocation/ownership and later old-source retirement during completion deposit.
The completion edge and eventual consumer materialization remain. Small inline
bodies may benefit less. The actual whole-entry result depends on body sizes and
scheduler composition; saved bytes or native host time do not establish IC
instruction savings. A matched native receive/process/consume/reclaim probe should
precede any selected complete-pipeline IC gate. Unchanged controls can be reused.
