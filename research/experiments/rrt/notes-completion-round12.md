# Round 12: one addressed completion update

Base: `05e7991e`, the Engine-owned derived scheduler indexes plus fired-Wait
recovery correction. Worktree: `perf-round12-completion`. Neighboring sources
are read only. No full-workload performance claim is made for this candidate.

The prior addressed completion path locates the execution/node three times:
`receive_address`, `apply_reply`, then `clear_address`. Successful evidence
stores the node once with the reply and again without its external address.
It also calls `Reactor.result` and later `take_result`, materializing the same
owned response twice. The coarse selected-control profile attributes 53.534B
inclusive body instructions to 178,800 WorkflowCompletion commands. Those
spans include metered memory charges and nested operations; they are not CPU
attribution and are not added to other overlapping spans.

The candidate validates namespace, definition version/signature, visit, operation
key, attempt, original external address and saved request before reading the
mailbox. `take_result_with` materializes one outcome, invokes its mapper with no
Store borrow, then removes that completed mailbox/watcher. The original result
remains visible during mapping; an error does not retire it. Ordinary
`take_result` delegates to this primitive with identity mapping. Physical map
removal still performs its necessary ownership work; this does not claim one
raw Store read for the entire mailbox operation.

`capture_reply` shares the existing acceptance/certainty rules on the located
snapshot. `receive_address` then clears only the validated external address and
replaces the node once. Ignored late ordinary negatives preserve the saved
timeout/block/uncertainty but still retire their completed mailbox/address.
Accepted known/resolved/unknown/oversized replies preserve logical accounting,
wake cancellation, saved payload limits, tracing, ready queueing and scheduler
notification behavior. The driver retains deadline-before-completion ordering.
No request bytes, transport envelope, public actor API, schema, admission bound,
replay identity/window, retry budget or physical permit policy changes.

Reply mapping retains the interpreter's snapshot invariant: it may use injected
services but cannot reenter/mutate the same workflow execution. This is now
explicit on `Definition::reply`, alongside the existing synchronous graph
callback model. There is no new runtime reentry checker or handle registry.

IC source review found no blocker in the single-node update, mailbox mapping
order, exact authentication, ignored negative retirement, resolved-through
fencing, oversized uncertainty or scheduling behavior. New native cases cover
normal known/resolved/unknown outcomes for all safety modes, invalid targets,
already captured success, oversized errors and mapper visibility/error/panic.
All 75 Takt and 43 Reactor native tests pass, together with two Reactor compile
failure doc tests. This includes mapper visibility, a returned mapping error,
and a caught mapper panic before mailbox retirement; the subsequent exact
request completes normally. The pinned compiler used content fingerprints and
the exclusively leased `rrt/tmp/perf-round2/targets/contract-pair`, 16 jobs.
The complete native build/test command took 43.43 seconds. Full Heavy16
qualification remains pending. Existing exact retry,
migration, late outcome and physical lifetime tests pass in the native gate.

The focused actual wasm64 completion gate now passes on PocketIC
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`,
API `http://127.0.0.1:42653`, using a private one-subnet instance. Frozen
fixture source `bde237be64090bc4e8eab8f60d74111d1da25690`, based on this
candidate, builds canonical Wasm
`af7c6e6554e332d037dc7d6ae3b5ee0c289b1ffe31d5244cee875d2180b29e9c`.
The fresh native Wire interface, prepare/inspect/check-wire and artifact
checksums pass. Build time is 94.371s; all 898 captured tracked source inputs
remain unchanged through that build with content fingerprints and 16 jobs.

The [recorded assertions and snapshots](qualification/completion-rollback-ic-2026-10-20.json)
establish stale-target nonconsumption, original mailbox visibility during the
mapper, whole-message rollback after its deliberate trap, exact successful
replay and once-only drain. An independently installed request times out into
uncertainty, retains its complete prepared request, operation key, attempt and
external address, rejects retry, survives same-artifact KEEP, and settles from
that original address's late positive reply with no replacement admission.
The synchronous probe gates and endpoints exist only with `completion-rollback`
and are absent from Fourcans. The gate controls workflow stepping while Reactor
uses its ordinary shared scheduler and delivery path; it does not establish
native-handler physical lifetime, changed-layout upgrades or Heavy16 performance.

Two runner-only assumptions were corrected without changing or rebuilding the
canister: an addressed timeout directly blocks in its due-wake step, and the
delayed Reactor inbox retry requires advancing simulated time past its saved
backoff. Both incomplete attempts remain in the external evidence directory.
The final report pins the corrected runner's hash. Build source/archive/receipt,
native check log and all run attempts are preserved outside the worktree at
`rrt/tmp/perf-round12/completion-rollback/`.

Experiment output belongs outside the worktree in
`rrt/tmp/perf-round12/completion/`. Both Cargo workspaces' complete member trees
and configuration are materialized; both complete locked/offline metadata
checks pass, without `--no-deps`. Their JSON and the native log are retained in
that output directory. Build targets are leased by the parent.
