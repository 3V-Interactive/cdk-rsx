# Takt terminal node ownership: Motoko, phase4 and pooled heads

Read-only source audit on 2026-10-19: Motoko `b7d42910`, accepted Rust phase4
`e44b8efd`, and the proposed pooled-head trim `87e836c4`. No implementation,
build or new execution was performed.

**No supported path was found that completes the root while another local Node
invocation remains live.** Motoko's whole-map clear and Rust's root removal are
equivalent under the existing structured-join invariant. Outstanding physical
handlers are legitimate after completion, expiry or forget, but they do not
require membership in the execution's node map. Keep the qualified trim's
defensive guard; this audit does not nominate an additional runtime change.

## Source behavior and remaining nodes

Motoko `src/Engine.mo:253` sets the terminal status, clears each remaining task's
transient resolution fence and clears `execution.nodes`. Rust phase4
`engine.rs:652` removes the completing child or root. `87e836c4` preserves that
behavior and, at `engine.rs:694`, replaces the node map with a fresh empty one
only when root removal made it empty. This retires the old private pool through
ordinary Store ownership. It still retains a new empty map resource per saved
terminal execution.

The normal-state invariant follows from the interpreter, independently of a
particular successful benchmark:

| Path | Why it cannot leave live local descendants at root completion |
| --- | --- |
| Parallel success or failure | Each child stores one result, decrements its parent's remaining count and removes itself. The parent cannot merge, catch or propagate an error until remaining is zero. Nested parallel nodes obey the same rule. |
| Capacity or payload rejection at a fork | Admission and all branch-input bounds are checked before any child is created. |
| Catch, retry, ordinary task failure or event signal | These advance the same invocation and preserve its parent link. A joining parent cannot be manually resolved as a blocked task; event signals require an entered Await. |
| Task timeout or financial replay expiry | A timed-out native read-only task may finish while its handler remains physical. Uncertain effects retain their original identity and retry/recovery state; replay-horizon expiry blocks rather than completing. A persisted Reactor address pins the visit even on read-only timeout. None cancels sibling nodes. |
| Explicit forget, result TTL or capacity eviction | These remove terminal executions. Forget rejects Running/DefinitionChanged; active blocked work does not receive a result expiry ticket. |
| Typed migration | Active conversion requires one root, preserves parent links, and requires explicit topology/result mapping for joining nodes. It does not turn a live join into an ordinary ready parent. |

See Motoko `Engine.mo:288–305, 490–556`; trim `engine.rs:660–685,
974–1005, 1210–1260, 1422–1460, 1942–1952`; and
`migration.rs:630–632, 766–845`. Phase4 has the same control-flow rules despite
using separate Cells for heads. There is no public workflow cancellation method
or Cancelled engine status in either implementation. Business cancellation is
an ordinary workflow/reducer operation; cancelling a wake, timing out, forgetting
a result and cancelling a transport are different actions.

Completed branch IDs in a parent's child vector, saved branch outcomes, queued
stale Work IDs and Store reclamation backlog are **not live Node entries**.
Their remaining ownership is released through normal transitions and bounded
reclamation. A cross-canister child workflow is a separate engine execution;
completion of this local graph does not cancel that workflow or Reactor's
independently owned request/notification backlog.

The primitive author reports no observed legitimate nonempty-after-root case;
the trim guard was deliberately defensive. A nonempty terminal map would
indicate an inconsistent graph, a future unstructured-cancellation feature or a
producer/migration defect, rather than the currently supported handler lifetime.
This is source reasoning over valid states, not an exhaustive state-space test.

## Physical handlers remain owned independently

Motoko `perform`, `Engine.mo:719–779`, may retain execution/node/task records in
an awaited closure even after the map is cleared. Its `finally` releases
`memory.activeCalls` only when the handler exits. Clearing a map is not immediate
GC of every object or cancellation of the handler. `guide.md:628–644, 907–918`
explicitly preserves physical slots through timeouts and resolution.

Rust's handler future receives owned input/context rather than a Node borrow.
The separate `physical` CallIdentity map and runtime lease survive node removal
and result deletion. `engine.rs:1481–1507` removes the exact physical identity
before releasing its count, so duplicate exit cannot release another handler's
slot. Late replies reject a missing/terminal visit; final exit still releases the
physical lease. Startup/migration reject outstanding physical calls independently
of which results remain retained. See `engine.rs:1550–1640, 2015–2018,
2139–2146` and `driver.rs:46–94, 340–378`.

Existing source tests cover `terminal_expiry_does_not_lose_physical_callback_accounting`,
`early_handler_reply_finishes_logical_work_but_retains_physical_slot_until_exit`,
`readonly_timeout_keeps_exact_durable_address_across_reopen_and_late_evidence`,
`retry_execution_rejects_unresolved_address_and_forget_rejects_active_work`, and
parallel/caught-failure transitions. The repeated-branch test explicitly checks
empty terminal snapshots (`tests/engine.rs:311`). These are existing gates;
this audit did not rerun them or claim new actual-IC coverage.

## One defensive migration difference

**Follow-up:** main `f07b7cf7` closes the difference below with a constant-time
terminal-only emptiness check before destination allocation. The new native
regression rejects both succeeded and failed sources with a still-attached
waiting node, preserving the original graph, wake and allocation statistics.
It fails before the fix and passes afterward. Ordinary transitions are unchanged.

Motoko `Migration.mo:469` explicitly rejects a terminal source execution with
nonempty `saved.nodes`. Rust `migration.rs:581–610` converts terminal status and
leaves its destination node list empty without the corresponding source check.
This difference predates the trim. No normal engine path producing that source
state was found, so it is not evidence that current completion loses live work.
If strengthening failure-state parity, add the rejection during migration
preflight, before destination allocation; do not discard inconsistent nodes or
add scans to ordinary successful transitions. That would be a separate focused
correctness change and negative test, not part of this read-only audit.

## Metadata opportunity and recommendation

Motoko expresses a simple terminal invariant: there are no current graph nodes.
Rust benefits from making that invariant equally explicit, but its explicit
resource graph must also preserve liveness and bounded disposal rather than
copying GC implementation costs. The selected trim is conservative: it removes
empty pool backing and keeps per-execution ownership.

A later measured experiment could represent a terminal execution with **no node
map attachment**, while retaining input, terminal result, history, expiry and
the separate physical ledger. Keeping the existing last-node removal and then
detaching the empty map could avoid allocating a replacement descriptor/index
resource. DefinitionChanged must retain its live map and unresolved addresses,
just as Running does; executable mismatch cannot detach admitted work. An
Option/state representation changes the compiled contract and may
add active-path branching/head size; savings and complete IC costs must be
measured before choosing it. Preserve late replies, two KEEP upgrades, stale
aliases and bounded disposal in that qualification.

Do not infer that terminal means no physical calls, drop unresolved effects, or
introduce a global node map merely to match Motoko's clear. The independent owner
currently gives constant-size execution detachment for forget/expiry plus bounded
Store cleanup, even for a defensive nonempty case. Removing that boundary could
turn cleanup into a scan. No such change is needed to fix the normal completion
comparison, and no further runtime patch is proposed here.
