# Diagnostic page profile v1

The artifact-only transform requires an explicit SDK-owned, 64 KiB aligned
reservation. Its original program addresses and memory size/growth are unchanged.
The added helpers and their private writes are not instrumented. Reserving and
accessing the scratch memory still perturbs real IC memory charges and execution.

`canister_query __cdk_rsx_page_profile` accepts empty arguments and replies with
raw little-endian u64 words. This query is not a public Candid endpoint. It does
not reset or record counters. Metadata and entry/scope names are in the transform
receipt. Header words are:

| Word | Meaning |
| --- | --- |
| 0 | magic `0x3150465058535243` |
| 1 | version, 1 |
| 2 | sticky invalidity flags; zero is valid |
| 3 | completed replicated executions |
| 4 | physical entry category count |
| 5 | scope label count, 64 |
| 6 | metric count, 14 |
| 7 | cumulative row kinds, 3 |
| 8 | shadow table capacity |
| 9 | scratch base |
| 10 | scratch length |
| 11 | words per metric row, 14 |

Each entry's record is 1,835 words: completed count, fourteen maxima, fourteen last
execution values, fourteen cumulative global values, 64 exclusive label rows and
64 ancestor rows. Metric order in each row is:

1. heap logical 4 KiB read, accessed, dirty;
2. heap logical 64 KiB read, accessed, dirty;
3. stable logical 4 KiB read, accessed, dirty;
4. stable logical 64 KiB read, accessed, dirty;
5. modeled stable 64 KiB accessed, dirty (the pinned helper-aware policy).

Read and write sets are distinct. Accessed is their union; dirty is write.
Write-first adds accessed and dirty; a later first read adds read only.
Each event is globally de-duplicated within one physical execution. Its exclusive
owner is the innermost active scope, or label 0 outside scopes. Ancestor rows
attribute that same global first event to distinct active ancestor labels.
They are **not independent per-scope page unions** and must not be summed.
Ancestor row 0 stays empty because no source scope is active outside scopes.
Scope IDs 1–30 belong to SDK instrumentation, 31 is reserved and 32–63 are
application labels. Repeated nested labels receive one ancestor event.

Snapshots cover successful committed replicated updates, timers, reply/reject
callbacks and cleanup callbacks. They exclude initialization/startup, queries,
inspection and trapped/aborted executions. Only fresh installations are supported;
a successful post-upgrade sets invalidity flag 128 because old private scratch
and newly reset globals are not a qualified epoch pair. IC rollback also rolls back counters;
this is not failed-attempt accounting. DTS resume does not reset the epoch.

Sticky flags: 1 shadow capacity/probe exhaustion, 2 counter overflow, 4 scope
stack overflow/mismatch/undeclared label, 8 original program access overlapped
reserved scratch, 16 epoch exhaustion, 32 nested/imbalanced physical entry.
Flag 64 means `debug_print` was invoked while profiling; its actual reads depend
on replica log truncation/configuration and are not guessed. Any nonzero flag
makes exact attribution invalid. Flag 128 means unsupported upgrade/reopen. Helpers stop recording rather
than trapping the application or silently presenting truncated coverage.

The heap shadow uses direct per-region 8-byte epoch/read-mask/write-mask entries,
so adjacent application regions have adjacent shadow storage. Stable logical
and modeled fault state use separate sparse entries. Capacity is fixed at build
time from the reservation remainder; exhaustion is never reported as complete.

The pinned/current IC model charges 80,000 instructions on first access and
another 80,000 on first dirty of a tracked 64 KiB region. The heap estimate is
`80000 * (heap64.accessed + heap64.dirty)`, not `5000 * logical4K`.
Stable logical columns remain separate from the modeled stable tracker state.
Before a stable read, the model tests whether **all requested logical 4 KiB
accessed bits** are still clear. If so, IC's first-read helper bypasses stable
mapping charges. Otherwise the entire read range touches modeled 64 KiB stable
regions. Stable writes touch modeled access and dirty states. The bytemap itself
is not part of IC's tracked memory. The modeled in-execution stable surcharge is
`80000 * (modeled_stable64.accessed + modeled_stable64.dirty)`.

These are estimates of the in-execution tracking component, not billed fee
telemetry or total memory costs. In particular, calibrated native `memory.copy`
with identical source/destination can avoid a real write while retaining logical
write semantics; the heap model can overestimate that case. Dirty means
write-touched, including unchanged stores; it is not a final persisted page delta.
IC's separate large-dirty-page copy/scheduler costs, fixed cycle fees, profiler
scratch tracking, and instruction-to-cycle conversion are not included. Query
mutations are discarded; trapped attempts cannot be recovered from these counters.
