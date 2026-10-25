# Expanded allocation gates for sequence affinity

This isolated experiment reuses the exact original rooted mutation-gate canister
and protocol sources. The original baseline and current-final artifacts/results
are unchanged. Only the native runner's discovery horizon expands: minimum 512
ascending insert/push operations, sent as four existing 128-operation probe calls.
The endpoint already caps individual calls at 128; no endpoint change is needed.
Pop discovery remains bounded to 128 operations from the 256-item sequence.
If 512 pushes do not discover positive committed block-byte growth, the runner
continues in 128-operation batches to a strict 2048 limit and requires growth.

The union of all observed gate offsets across baseline/current-final/affinity and
both placements is replayed against every binary, with three snapshot-restored
trials. The fixture retains its 100k Map and 256-item sequence baseline, explicit
extra prefixes, full baseline verification and per-operation verification.
Fixed gates cover drained reuse and a 32-item FIFO rotation. Queue aliases Deque.

Both discovery and actual measured samples must include a positive allocated-byte
sequence-push gate for every variant. This qualifies observed new backing storage,
not merely a push inside already reserved pool capacity. The precise slab/index
cause still requires the implementation trace; this public-counter test does not
infer private node layout. Live block-byte deltas are not allocation-call counts.
Committed Wasm/stable capacities are recorded separately: new pooled backing can
fit in already reserved arena/IC memory, so a positive block-byte delta does not
claim a Wasm `memory.grow` or IC stable-memory growth event.

Build only the affinity fixture with `build.sh affinity ABS_EXPERIMENT_SOURCE`,
then `run.sh ABS_POCKET_IC_SERVER`. The latter checks all archived source/Wasm
hashes, requires byte-identical application/protocol input hashes across all six
Wasms, and writes a new result file. The original 96-sample report is immutable.
