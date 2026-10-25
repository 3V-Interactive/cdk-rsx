# Takt and Store instruction attribution

This experiment profiles the native retained Fourcans workload in one isolated
artifact, including its ordinary timer-driven asynchronous execution. Its source
is copied to `rrt/tmp/instruction-profile/source`; the production source and
previous benchmark artifacts remain unchanged. The IC profiling lane owns the
complete update/timer/callback boundaries and the combined artifact receipt.

The detail probes are synchronous Counter0 intervals. A fixed-size thread-local
stack records each interval and its completed child intervals. Each row reports
count, inclusive instructions, exclusive instructions, maximum inclusive
instructions, and optional workload units. Exclusive cost is the interval minus
its immediate children; inclusive rows must not be added together. A repeated
phase nested inside itself counts both invocations but does not double-count
exclusive instructions. There is no observer allocation or string formatting in
a probe. Snapshot serialization allocates only when the client reads results.

The first pass distinguishes:

- Workflow admission, runnable-item selection, local interpreter work, prepared
  effect launch, reply processing, result consumption, deadlines, and retention.
- Execution and node reads/saves, plus optional trace emission and payload-bound
  calculation. The last category includes the canonical encoding fallback when
  a workflow has no custom size estimator and its declared maximum exceeds the
  admission budget.
- Module-envelope reads and field projections; native Cell get/new/set and
  separate value lowering/lifting; native dynamic-field creation/readback.
- Owning-reference collection/coalescing and retained-edge changes, native
  Map/Deque/Vec reader/writer sessions, resource creation, metadata access,
  allocation, reclamation, and final disposal publication.

Cell units count physical slot bytes, not the total transitive payload size.
Dynamic creation units count actual native slice bytes. A collection session
includes its callback; nested Store work is attributed to its more specific
exclusive categories. The workflow selection row contains scheduling logic
outside the selected local/launch branch. Reply rows can nest when an incoming
address resolves through the ordinary reply implementation. Counts are span
invocations, not public calls or successful effects; launch candidates can be
stale or blocked. Business counters remain the authority for completed work.

The profiler does not hold a timer across `await`. A timer/callback's complete
instruction count comes from the independent outer Wasm observer, not the sum of
these spans. A trap rolls back the affected message's telemetry with its state;
the report must not invent samples for failed execution. Snapshots used for
attribution must have stack depth zero and zero overflow count.

Probe entry/exit bookkeeping and Counter0 calls change execution cost. Child
bookkeeping can appear in its enclosing row's exclusive time. These are function-
body spans: destruction of an owned argument after its local guard drops can
appear in the caller's category instead. The complete-message observer still
includes that work. Empty-span
calibration is diagnostic, not a fixed subtraction from real costs. Report
percentages against the **instrumented** complete instruction total and keep the
unattributed remainder visible. Compare with the outer-only observer on matching
business work, and use a coarse category mask if fine probes materially alter
budget yields. Masked probes still have a small disabled-path cost.

The initial detail implementation passes four standalone tests covering nested
exclusive sums, recursive same-category spans, explicit stack overflow, and
rejection of a counter reset across messages. These tests qualify accounting
logic, not actual IC overhead or the bottleneck. Actual instruction results and
the final source/artifact receipt belong to the combined profiling report.
