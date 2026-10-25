# Takt turn attribution after scoped borrow batching

Diagnostic source `e28bf4f0`, Wasm
`0bb2bd5193d2fa853169b55fe8e57378c89625159052deea31b895f62516132e`,
uses only the existing `instruction-profile` feature. Its canonical build guards
all 650 inputs. The unchanged benchmark runs the matched 16-canister heavy mix:
30 arrival rounds, 1000 ingress/s, 600ms rounds, 500M turn budget, concurrency4096,
batch1024, 1.9MB, callbacks40, pinned PocketIC1fc9e6f5 at42653, own instance50.
It passes 18,000 roots +1,200 children, 594,000 completed visits, 202,800 task
attempts, 180,000 router deliveries and 27,600 blocks in51 rounds with zero traps.

This is attribution with probe overhead, not ordinary performance qualification.
The complete diagnostic trace is149.055B instructions, including89.025B page
tracking. Phase/body counters overlap and include any page charges incurred
inside them; do not sum them or treat them as pure compute. `summary.json` records
all counters and raw paths. `raw-snapshots.json.gz` preserves exact before/after
profile snapshots and per-canister deltas without copying the full trace archive.

| Scope | Calls | Diagnostic instructions |
| --- | ---: | ---: |
| WorkflowCommand phase | 792,000 | 25.862B |
| PrefixStorage phase | 360,000 | 21.525B |
| AcknowledgementRemoval phase | 2,328 | 10.678B |
| Router phase | 180,000 | 2.494B |
| WireEncode phase | 2,328 | 1.689B |
| SchedulerReconcile phase | 48,133 | 0.718B |
| WorkflowReadiness body | 243,678 | 0.543B |

WorkflowStep body is27.384B and includes WorkflowCommand. WorkflowCompletion
body is11.973B over178,800 addressed results. ControllerTurn is65.684B over493
turns and encloses multiple scheduler bodies. Receive body is24.337B, Process
15.588B, Finish12.488B, Prepare2.952B. These are overlapping views.

`WorkflowCommand` means scheduled `run_one`, not a graph visit. Calls include
ready/received/join work, deadlines and queued-call starts. Admission `send`
also runs `process` inline through the scheduler outside that phase. Completion
means addressed result mapping/mailbox consumption and due-priority checks,
not an IC physical callback. PrefixStorage360k matches178,800 requests plus
178,800 results plus1,200 child notifications plus1,200 events. AckRemoval frees
stored acknowledged frame prefixes; no replacement operation is introduced.

The native trace assigns the timer_executor helper856 entries/69.430B total,
including16.678B page tracking (52.751B residual). Reactor receive is29.464B with
23.512B included pages; physical response callbacks are27.587B with26.615B pages.
The helper includes controller/scheduler/interpreter work, not just the timer
library. Motoko also uses asynchronous timer self-calls; eliminating these helpers
would change SDK trap/cancellation guarantees and is not justified by this result.

The measurements support three substantive next experiments. The payload lane's
single-allocation saved-frame representation targets large PrefixStorage and
acknowledged-frame destruction; its ordinary result must select it. The NodeTable
lane targets per-execution B-tree leaf reserve11x432B for often one live node,
while preserving sparse monotonic IDs, traversal order and loans. The ownership
review examines repeated detached Node432B/Execution184B clone+map-replace work;
mutation must release guards and preserve stored selector visibility before
application/reentrant callbacks. No per-record Store ownership is needed.

Readiness is now a small measured body. Another tiny borrow tweak or extra
profiling build is not justified while those selected representation experiments
are available. No new production changes or async machinery accompany this note.
