# Fresh current-source Motoko controls

Both controls were rebuilt from copied current source, not reused historical
Wasms. All generation, compiler output and PocketIC state were under
`rrt/tmp/current-motoko`. The copied compiler reports
`Motoko compiler (source 2.0.0-16-g9f6ebeedc)`; the compiler, RTS, plugin and source
hashes are recorded in `source-inputs.json.gz`. All 415 captured originals and
copies still matched afterwards, including regenerated workflow code.

| Control | Work completed and verified | Simulated rounds | Batch calls | Source RTS instructions |
|---|---|---:|---:|---:|
| Four-cell heavy | 60 roots + 4 children, 1,980 visits, 600 deliveries, 92 canonical certified blocks | 13 × 600 ms | 72 | 1,597,161,073 |
| Eight-cell mixed | 40 roots + 8 children, 240 visits, 40 deliveries, 96 canonical certified blocks | 6 × 600 ms | 64 | 1,096,709,899 |
| Four-cell chat over two subnets | 256 users, 16 channels, 757 memberships; 66 admissions/commits/completions, 62 channel + 4 DM, plus 4 sender copies | 6 × 333 ms | 20 | 393,767,888 |

Each fully drained without failed admissions/workflows or traps. Chat verified
all 66 retained messages in 22 history windows. Heavy and mixed verified all
block hashes and certificates. These small runs do not exercise saturation,
chat history eviction, population capacity or the full historical load, and do
not establish Rust speedups. The RTS counters are the source metric, excluding
native scheduler overhead; they are not interchangeable with complete generated
Rust wrapper or replica-round totals.

Fourcans Wasm: 4,205,827 bytes,
`0d0c398b486645575f8488725fe9db16cf1cf1943bdb66f49a4827e4e6a6a8de`.
Chat Wasm: 3,214,752 bytes,
`1429db2bd5e7fa26edc838c6471c1ac1d722bbec034b314241ba39873b85ab24`.
The compressed JSON reports are exact harness outputs. `provenance.json` pins
PocketIC 16 and report hashes. `chat-build-manifest.json.gz` records fresh
compiler/package/plugin/output provenance; its PocketIC entry is null because
the initial build command used the wrong server environment variable name. The
actual run independently pins and hashes the server. The reusable recipe fixes
that environment variable.

The source build commands were the existing
`node examples/reactor/fourcans/test/build.mjs` inside copied Takt, and
`node build.mjs` inside copied fkinchat. The environment selected the copied
toolchain, copied dependency package arguments, fkinchat's native loader helper
and repository-local temporary directory. A local `mops sources` wrapper emitted
the captured dependency paths instead of resolving/installing into the original
projects. [build-current.py](../../bench/motoko-controls/build-current.py) records
the equivalent reproducible recipe; it refuses an existing output directory.
The recipe was syntax checked; the actual source commands above were executed.

The runs reuse the archived-control harness adaptations documented in
[the previous compatibility gate](../control-smoke-2026-10-18/README.md), with
only artifact paths and provenance changed to fresh-current. No feeder,
population, expected count, drain or certificate assertion changed. The current
fourcans endpoint telemetry defaults off. The runner's build manifest marks
`archivedArtifactReplay: false` and `freshCurrentSource: true`.

To repeat against the existing captured artifacts, run from
`rrt/tmp/current-motoko` with `TMPDIR=$PWD/state`,
`TAKT_BUILD_DIR=$PWD/takt/checks/build`, and the existing copied
`harness-fourcans/examples/reactor/fourcans/test/benchmark.mjs`:

```sh
bun harness-fourcans/examples/reactor/fourcans/test/benchmark.mjs \
  --canisters=4 --workload=heavy --loads=1 --arrival-rounds=1 \
  --round-ms=600 --batches=1024 --budget=500000000 --concurrency=4096 \
  --callbacks=40 --max-rounds=100 --build-manifest=fourcans-build.json \
  --pocket-ic=../../../ver1/tmp/pocketic16/pocket-ic --results-dir=results/four-heavy
```

Use `--canisters=8 --workload=mixed` for the second control. `node run-chat.mjs`
runs the recorded small chat workload. Both use PicJS 0.16.1 and preserve the
strict single-tick submission and bounded clock precision adaptation. All owned
PocketIC servers were shut down after these runs.

The original **15-check actor correctness suite also passed**, unchanged, against
the fresh chat artifact. Its own build verifier checked 275 input/output hashes.
The exact report is `chat-correctness.json.gz`. It tests authorization and forged
senders, local and cross-subnet channel/DM delivery, exact duplicate results,
conflicting nonce rejection, missing recipient behavior, private queries,
3,001-message channel eviction, bounded nonce expiry, 301-message DM retention
and absence of chat blocks/archives. Expected negative cases produced one
rejected admission and four failed workflows; these are successful test outcomes,
not ignored failures. Final totals were 3,314 admissions, 3,310 completed
workflows, 3,308 unique destination commits, 304 DM sender copies, six evictions,
3,606 retained messages and zero pending work, transport failures or trap logs.

It ran from the same staging directory with:

```sh
TMPDIR="$PWD/state" node fkinchat/bench/correctness.mjs \
  --pocket-ic=../../../ver1/tmp/pocketic16/pocket-ic \
  --build-dir=fkinchat/build --results-dir=results/chat-correctness
```

The common Rust/control harness in `rrt/bench/chat-rsx` also passed a fresh-control
smoke: four canisters over two subnets, 256 users, 16 channels, 757 memberships,
66 admissions/commits/completions, 20 physical batches and six total rounds.
`chat-common-harness.json.gz` records exact artifacts, the server hash, all
business/content checks and management memory snapshots after population and
drain. Those management calls are outside the measured feeder. The same counts
and round shape held in a run without those snapshots. This is a correctness
gate, not a sustained-throughput result. Seventeen common harness unit tests pass.
