# Heap Fourcans

The seven source JSON graphs, business effects, public application Candid APIs,
settings, budgets and completion checks match the RRT workload. Internal Reactor
traffic, coordination, memo identities and canonical action blocks use Wire.
Heap state is lost on replacement; upgrades are unsupported and reinstall starts
fresh. The qualified configuration is heavy Fourcans8 with `codec-locality`.

From the repository root, after leasing an exclusive external Cargo target and
building the shared native `rrt-fourcans-wire-verify` executable:

```sh
source ver1/tools/env.sh
python3 hrrt/tools/build.py --app fourcans --features codec-locality \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/hrrt/LEASED-TARGET \
  --output /srv/shared/code/icrustmem/rrt/tmp/hrrt/ARTIFACT \
  --pocket-ic /absolute/path/to/pinned/pocket-ic \
  --block-verifier /absolute/path/to/rrt-fourcans-wire-verify

python3 hrrt/bench/fourcans/run.py \
  --artifact /srv/shared/code/icrustmem/rrt/tmp/hrrt/ARTIFACT \
  --results /srv/shared/code/icrustmem/rrt/tmp/hrrt/RESULTS \
  --workload heavy --canisters 8 --rates 1000 --arrival-rounds 30 \
  --round-ms 600 --budget 500000000 --concurrency 4096 --batches 1024 \
  --batch-bytes 1900000 --callbacks 40 --max-rounds 1000
```

Keep the pinned server at `ver1/tmp/pocketic16/pocket-ic` for the run: the harness
uses that standard binary unless an explicit profiling binary is selected.
The builder requires an empty output directory, removes inherited Rust flags,
uses plain Wasm start/data, emits fresh native-derived public Candid and appends
only its custom section. Shared validation checks Candid/raw endpoint metadata
and IC entrypoint signatures. The typed native block verifier is copied and
hash-pinned in `manifest.blockVerifier` and the outputs. It runs after measured
load; hashes and certificates remain independently checked by the JS client.
No persistent artifact transformer is invoked. Build inputs/outputs are hashed;
source changes during compilation reject publication.

`run.py` selects the artifact for the shared
`rrt/bench/fourcans-rsx/bench/benchmark.mjs` harness; it does not reimplement the
load. That harness checks exact effects, 512 sampled canonical blocks, authentic
published certificate prefixes, unchanged time during inspection and zero tails.
The matched instruction run uses a separate artifact from the existing reviewed
complete-entry observer and `bench/diagnostic.mjs`, with the identical flags.
Its observer manifest must retain the pinned `blockVerifier` record verbatim.
Native tests and ordinary latency/cycle measurements are separate from those
Counter0 measurements. The frozen artifact, tool and raw hashes are recorded in
[the Wire result notes](../../notes-icwire.md).

The deep worktree launch recorded in that evidence stalled before IC instance
creation. The identical source/harness ran from the shallower HRRT checkout; no
application work was omitted. Keep PocketIC temporary paths short enough for
its sandbox transport.
