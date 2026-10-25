# Native Takt head storage screen

This reuses the exact-output, immutable-input and expiry/reclamation fixtures
from `e44b8efd:rrt/research/experiments/owning-degree-probe`. Diagnostic graph
hooks are removed; no instrumentation patch or cfg is applied. Both binaries use
the same manifest, lock, host target, 16 jobs, content-mode environment and
checkout-exclusive target. Baseline has the result-retention parity fix and the
reviewed primitive/adapter, but keeps private per-head Cells. Candidate applies
only the Takt private-head storage adaptation and mechanical scoped API cleanup.

`workflows 1|16|128 8 1` exercises six cases: control and local transitions on
u64, a 304-byte Native slot (including a 96-byte external body), and a 1024-byte
fixed Native slot using ValueSlot's ordinary Cell fallback. Each execution starts
and finishes through real Engine commands before the next is admitted. Results
remain populated until expiry. `parallel` runs four executions, each with three
four-branch rounds and the same 304-byte data, checking ordered joins. These are
real engines on native persistent Store; neither is the heavy batched IC app.

Commands include admission, every separate interpreter turn and final idle
check. Timed work begins after empty actor setup. Exact input/output and zero
pending/logical/physical counts are asserted before timed expiry and bounded
reclaim. Cleanup must return to the initial live resource count. The reported
work+cleanup total excludes empty setup, verification queries and process
startup, and is a screening metric. Store allocated bytes are retained-state
statistics, not peak native heap or actual IC instructions.

Archive each frozen binary under `takt-{cell,indirect}-{workflows,parallel}.bin`,
then run seven alternating pairs in fresh processes:

```sh
python3 rrt/research/experiments/native-head-engine/run.py \
  --artifacts rrt/tmp/takt-head-slots/artifacts \
  --output rrt/tmp/takt-head-slots/engine-pairs --pairs 7
```

Every case is retained. The script checks identical command counts, expiry work,
slot widths and initial resource counts, and records complete stdout/stderr,
exit status, immutable binary hashes, raw rows and paired median ratios. Workload
weights are a native screen, not a claim about actual IC message totals. A short
IC mechanism/lifecycle screen and the heavy matched app still decide promotion.

The [terminal experiment](terminal.md) uses three rotating model orders with
immutable Cell, untrimmed NativeMap and terminal-trim binaries. Select them with
`--models cell,indirect,terminal --control indirect --candidate terminal`; all
model names and binary hashes remain explicit in each raw process record.
