# Current collection profiling runner: second round

This isolated diagnostic uses the independent NodeStore, Deque and RTree host
case factories from `d8635bf`. Those three factory files are byte-identical to the
commit; the dispatcher excludes unrelated structures. Production files remain
unchanged. The measurement owner builds and runs the experiment.

Provide ten final wasm64 artifacts under `--artifacts`, one `control`/`profile`
pair for each cohort:

- `rtree-retained-{control,profile}.wasm`
- `rtree-stable-{control,profile}.wasm`
- `node-store-retained-{control,profile}.wasm`
- `node-store-stable-{control,profile}.wasm`
- `deque-stable-{control,profile}.wasm`

```sh
POCKET_IC_MUTE_SERVER=1 path/to/cdk-rsx-current-profile-runner \
  --artifacts path/to/artifacts \
  --out path/to/round2-profile.json \
  --server /srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic \
  --trials 3
```

The runner starts five concurrent independent PocketIC application-subnet
instances. `--cohort` can select one of the five names above, without its artifact
suffix. It refuses existing evidence paths and requires PocketIC 16.0.0. Its JSON
records runner, server and executed Wasm hashes. Source/build provenance is
archived by the measurement owner.

All fixtures contain **100,000 entries**.

| Fixture | Operation | Backend access trace |
|---|---|---|
| RTree retained and stable | `search-point-hit`: center point, limit64/budget65536 | Enabled |
| RTree retained and stable | `search-pages-result-256`: complete scan, result limit256/node budget128 per page | Disabled |
| RTree retained and stable | `search-page-node-budget`: single page, result limit32/node budget1 | Enabled |
| NodeStore retained and stable | `insert-single`: append value100000 | Enabled |
| NodeStore retained and stable | `remove-batch`: remove32 distributed saved identities | Disabled |
| NodeStore retained and stable | `remove-single`: remove saved identity at ordinal50000 | Enabled |
| Deque stable | `get_hit_batch32`:32 distributed indices including both ends | Enabled |

Each operation has three modes and three deterministic repetitions, producing
**117 samples**:27 for each RTree/NodeStore cohort and9 for Deque. No empty-scope
workloads are included. The full RTree scan traverses all cursor pages inside one
measured update; it is not a series of separately committed canister calls.
The budget1 full scan is intentionally outside this focused diagnostic.

`ordinary` calls `api_measure` on the control artifact. `control` calls the
prepared diagnostic endpoint on that artifact. `profile` calls that endpoint on
the instrumented artifact. The endpoint signature is
`profile_measure(Request, read: bool, trace: bool) -> (Measurement, String)`;
the SDK emits two Candid return arguments, decoded with `decode_args`.

The phase collector runs for every profiled operation. Backend tracing is disabled
for full scans and32-entry removal to keep trace volume bounded; an independent
single removal records the current freeing path. Fixed profile and trace buffers
are still prepared identically before every diagnostic body timer, regardless of
trace enablement. Every control/profile pair therefore has the same collector
footprint. JSON rendering occurs after the counters and collectors stop. There
are no diagnostic empty-operation branches in the application operation path.

Each artifact is freshly installed and populated in512-entry update batches.
NodeStore and Deque use `0..100000`; RTree uses the exact ordinary benchmark order
`shuffled(size).map(ordinal)`. NodeStore construction IDs are preserved. Untimed
queries independently check **every** baseline value before taking the snapshot.
The populated snapshot is restored before every case, mode and trial. Trials
are replays from one snapshot, not independently cold host-cache samples.

Host factories check returned results and checksums, exact post-operation length
and operation-specific postconditions. Returned NodeStore identities are queried
to verify their values. Three distributed baseline sentinels are also checked;
identities removed by the current batch are excluded. Sentinels use the ordinary
read endpoint, which is supported by all three fixtures. The RTree full-scan
oracle checks count, completion and an independent order-insensitive checksum;
the single-page oracle checks its visited-node budget and pending cursor marker.

Attribution rejects overflow, unfinished spans, dropped memory events, duplicate
phase names and exclusive costs greater than inclusive costs. Exclusive operation
and body ledgers must reconcile exactly to their root spans, whose intervals must
fit their respective measured intervals. Real operations with tracing enabled
must emit memory events; disabled traces and controls must emit none. Controls
retain nonzero fixed buffer footprints while emitting no phase spans.

The report contains full measurements, phase ledgers, trace events and committed
before/after memory metrics. Instrumented costs are gross attribution: inserted
counters and trace branches perturb inlining, layout and first-access charging.
The ordinary/prepared-control/profile comparisons quantify whole-operation
perturbation, not a per-span correction. Events describe observed accesses and
cannot independently establish the IC's charged pages. Net committed memory
changes are not allocation traffic or intra-call peaks.

An append-only JSONL journal preserves completed records while workers run.
Successful completion atomically publishes the JSON and removes the journal;
worker failures publish a failed status and preserve the journal. This diagnostic
does not alter the canonical benchmark suite or claim production performance.
