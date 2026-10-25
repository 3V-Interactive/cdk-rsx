# Current collection profiling runner

This diagnostic reuses the independent NodeStore and Deque host case factories
from `acbb2d7`. The copied `api_cases/deque.rs` and `node_store.rs` are byte-identical
to that commit. Its dispatcher excludes unrelated structures. Production files
are not changed by this experiment.

The measurement owner builds this package in the experiment workspace. It needs
six final wasm64 artifacts under `--artifacts`:

- `node-store-retained-control.wasm`, `node-store-retained-profile.wasm`
- `node-store-stable-control.wasm`, `node-store-stable-profile.wasm`
- `deque-stable-control.wasm`, `deque-stable-profile.wasm`

Run the resulting `cdk-rsx-current-profile-runner` binary with:

```sh
POCKET_IC_MUTE_SERVER=1 path/to/cdk-rsx-current-profile-runner \
  --artifacts path/to/artifacts \
  --out path/to/current-profile.json \
  --server /srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic \
  --trials 3
```

There are three concurrent independent PocketIC application-subnet instances,
one for each collection/placement cohort. `--cohort node-store-retained`,
`--cohort node-store-stable` or `--cohort deque-stable` restricts a run to one worker.
The runner rejects existing output/journal paths and any server version other
than PocketIC 16.0.0. It records the executed runner, server and Wasm hashes.
The measurement owner separately archives the source and build provenance.

| Fixture | Population | Timed ordinary operation |
|---|---:|---|
| NodeStore retained and stable | 10,000 | `insert-single`: insert value 10,000 |
| NodeStore retained and stable | 100,000 | `remove-single`: remove saved ID at ordinal 50,000 |
| Deque stable | 10,000 and 100,000 | `push_back_single`: append value equal to prior length |
| Deque stable | 10,000 and 100,000 | `get_hit_batch32`: 32 distributed indices, including both ends |

Every fixture/size also measures empty immutable and mutable scopes. Ordinary
operations have three modes: `api_measure` on the control artifact, the diagnostic
`profile_measure` endpoint on that same control artifact, and `profile_measure`
on the instrumented artifact. Empty scopes use the two diagnostic modes only.
The complete default run is 144 samples: 42 for each NodeStore placement and 60
for Deque stable. A trial is a deterministic replay from the same saved
population, not an independently cold host-cache sample.

Each artifact/size is freshly installed and populated with the exact ordinary
benchmark sequence `0..size`, in batches of 512. NodeStore IDs returned by
construction are preserved. Every baseline value is checked in untimed queries.
The fully populated snapshot is restored before **each** mode, operation and
trial. Preparation, host snapshot operations and verification are outside the
instruction intervals.

The existing host factories compute expected outputs independently. The runner
also checks exact post-operation length, the factory's postconditions, returned
NodeStore IDs against their values and three unchanged distributed sentinels.
Writes are not accepted solely because their immediate return value matches.
Empty-scope outputs must remain empty and preserve length.

For diagnostic results, overflow, unfinished spans or dropped trace events reject
the run. The sum of exclusive operation phases must equal the inclusive
`Operation` root, and the whole-body exclusive ledger must similarly equal its
`EndpointBody` root. Disabled controls must report no spans or access events but
retain nonzero buffer footprints. The profile endpoint must keep buffer
prewarming and JSON construction outside the measured body, as described by the
experiment instrumentation contract.

The JSON includes full measured outputs, phase ledgers, raw memory events and
committed before/after memory statistics. Events describe observed instrumented
accesses; they do not independently determine the IC's page charging. Instrumented
exclusive costs are gross attribution. Whole-operation control/profile deltas
measure perturbation but cannot be subtracted uniformly from individual spans.
The ordinary control distinguishes diagnostic setup from that perturbation.

An append-only JSONL journal preserves each completed record while workers run.
A completed JSON replaces the temporary report atomically. Failed workers leave
`status: failed` and the journal intact; successful completion removes the
journal. This runner does not publish a production performance report or alter the
canonical benchmark suite.
