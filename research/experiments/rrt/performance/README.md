# RRT performance work

Improve the complete receive-to-completion pipeline: authenticated batch receipt,
durable queueing, scheduled message handling, workflows, reducers, block creation,
and outgoing delivery/acknowledgements. Keep the same work, durability and failure
semantics in both languages. Making one endpoint cheaper by moving its work to a
later timer, self-call or callback is not an end-to-end improvement.

Implementation changes may be radical, but the Motoko behavior is the reference.
Keep ordering, admission, deadlines, unresolved-effect handling, retries,
acknowledgements, retained results and recovery guarantees equivalent. Do not
raise budgets, truncate histories, acknowledge unaccepted events or reduce the
workload to obtain a better result. Allocation pools and coarser ownership may
replace per-object machinery only while preserving supported lifetimes, root
composition and upgrade safety. Existing parity defects require explicit fixes
and failure-path tests; they are not optimization opportunities.

The starting checkpoint is `59e3bfa1`. Baselines and exact source/artifact receipts
are in [native results](../rsx-native-comparison-2026-10-18.md). The
[complete-entry profile](../instruction-profile/results-2026-10-18.md) counts
updates, timers, scheduler self-calls and callbacks. Fine internal probes are
separate diagnostic artifacts; their overhead and query exclusion must be checked
before assigning percentages to Store, codecs or workflow logic.

Compare logical deliveries, physical batch calls, wire frames, workflow visits,
workflow completions and Rechain blocks separately. Report full-drain simulated
IC throughput, completion latency, total metered instructions, endpoint means,
batch utilization and backlog. Whole-workload instructions divided by blocks or
visits are amortized pipeline costs, not isolated library measurements. A capped
run with pending work is a failed load point, not completed-work throughput.

The first experiments are isolated in SDK, Takt, Reactor and Rechain worktrees:

- Share compiled ownership facts when native values retain the same references.
- Avoid repeated workflow head writes, map lookups and payload lifts.
- Publish precise scheduler readiness; coalesce capacity/deadline notifications.
- Preserve fair launch boundaries and remove avoidable transport payload copies.
- Reuse resolved chain state and avoid redundant certification scheduling.

Each selected change needs focused correctness tests and matched IC evidence.
Combined changes must also preserve callback cleanup, exact bytes and identities,
root ownership, KEEP upgrades, canonical blocks, certificates and final workload
counts. Known behavior differences remain tracked in the
[code review](../behavior-review/README.md); a successful throughput run does not
qualify unrelated failure paths.

SDK changes additionally face the broad collection API screen and relevant native
retained/application scenarios. Compare complete endpoint instructions, including
first-call costs, using the same population and an untimed no-op before each
sequence. Keep body timings and cycle debits separate. Record regressions as well
as improvements; do not hide expensive cases in a suite average.

Completed benchmark evidence is committed. Temporary builds, PocketIC state and
experiment worktrees remain ignored and are removed only after their owner
confirms they are inactive and useful evidence has been archived.
