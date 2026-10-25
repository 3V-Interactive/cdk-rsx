# Local PocketIC memory-access tracing

Initial source review: 2026-10-19 20:12 UTC. Subsequent experiments calibrated the
actual custom binary and compared unchanged RRT, HRRT and SDK artifacts with
tracing off/on. This guide includes that later evidence. The custom server is
explicitly selected for those experiments; the official benchmark pin is separate.

## Identity and provenance

| Item | Observed identity |
| --- | --- |
| Binary | `/home/devbox/.local/bin/pocket-ic`; `pocket-ic-server 16.1.0` |
| Binary SHA-256 | `ee3ef3cd56bf6d08f13242f239b0f489cdeb1c75fcdd942eba7c5dc1d5a7f1f2` |
| Source checkout | `/srv/shared/ic`, branch `pocketic-memory-access-tracing` |
| Base HEAD | `ee8086a9773725fd1058832a9400297cf0990112` |
| Tracked working-tree diff SHA-256 | `1e596748c9a428487a32ba4566190e7fa0b78b5dfbd9708000e257b551835f0a` |
| Recorder source SHA-256 | `38e5a320093e9001b2ce259de8feb1a4113aea25ec6c9696527571beeb67e335` |
| Viewer source SHA-256 | `47d33cf1e30d7ae4445adb5c8c17ab4d2f6fcc5ed9aff1863a95f0f7f2d92b1e` |
| Embedder source SHA-256 | `ca72ef901554e51ee8b3ae3f1139b8ef452fd20128836ea669bbb98ac51eaa77` |

The checkout has 31 modified tracked files plus untracked tracing/viewer/test
files. The tracked diff hash excludes those untracked files; the hashes above
identify key additions, not a complete build manifest. The user's statement
that this binary was built from this tree is not independently established by
a build receipt. Its version string is shared with official 16.1.0, whose
release source is `e9e42a6d…`; this base is newer master. Complete source-to-binary
build correspondence remains unreproduced. Functional calibration and matched
experiments below identify the actual binary by its hash, retaining this limit.

Earlier matched Heavy16 controls used official 16.0, source `fc21803c…`, binary
`69e324bd…3792`. The page-locality experiment reruns controls and candidates on
the same custom `ee3ef3cd…` server. The official pin remains unchanged.

## Verified source behavior

- Local client `/srv/shared/ic/packages/pocket-ic` has synchronous/asynchronous
  `start_memory_access_tracing`, `stop_memory_access_tracing`,
  `get_memory_access_trace`, `clear_memory_access_trace`, and
  `start_memory_access_viewer(Some(8090))`. Its version check accepts
  `>=16.0.0,<17`; the new methods are not thereby present in registry clients.
- Per-canister tracing is selected host-side. The embedder copies the existing
  heap tracker's accessed/dirty OS-page lists into sorted, merged 64 KiB Wasm
  ranges `[start,end)`. It captures dirty attempts before final dirty-page
  validation. Actual optimized self-copy behavior is therefore observed rather
  than predicted from logical write ranges. Stable ranges are not exported.
- `page_access_instructions` is `(accessed_OS_pages + dirty_OS_pages) *
  configured_page_overhead`: 80,000 × `(A64+D64)` on our checked Linux/default
  geometry. This is heap tracking's component, excluding stable tracking,
  ordinary Wasm/API work and scheduler-only dirty-copy accounting. Limit/error
  cases can clamp reported total instructions; do not require an unqualified
  page-share ratio to stay below one.
- Each finished execution records sequence, API type, function, call-context ID,
  start IC time, limit-minus-remaining instructions, outcome/error, final heap
  size and `dirty_pages_tracked`. There is no separate read set: accessed minus
  dirty means *not observed written*, not all pages that were read.
- Update, timer, heartbeat and response/cleanup callbacks are distinct entries.
  Callback names use table indices, without closure environments; they do not
  identify an internal Rust function or allocation site automatically.
- Ordinary query/inspect modes ignore dirty tracking; composite/stateful query
  modes track dirty pages. Filter by actual API type and the flag, not the
  viewer guide's overbroad suggestion that all discarded queries are dirty-free.
- DTS carries one trace context and tracker across pauses and emits it only on
  `Finished`. Explicit abort drops that context without a row. Traps reaching
  finish are recorded even though application writes roll back. Missing-code/
  instantiation failures can lack a trace. This is not all abandoned-work cost.
- Installation/upgrade hooks can be recorded if tracing starts before them.
  Separate hook rows are not one install transaction, and compilation or other
  work without executed Wasm is not covered by a heap execution row.

Source anchors: `rs/embedders/src/wasmtime_embedder.rs:1013,1069,1253`,
`rs/embedders/src/wasm_executor.rs:516`,
`rs/canister_sandbox/src/replica_controller/sandboxed_execution_controller.rs:742,1662`,
`packages/pocket-ic/src/common/rest.rs:214`, and
`rs/pocket_ic_server/src/memory_access_tracing.rs:136` in the reviewed checkout.
Source tests exercise basic reads/writes, ordinary queries, self-call/callback,
timer, trap and retention. They were inspected, not executed in this review.

## Viewer, retention and observer effect

The viewer was absent during the initial source review and subsequently started
at `http://127.0.0.1:8090/` for the experiments. Its live traces are session state;
use the committed exports for durable evidence. The local agent guide and router
confirm `/api/traces`, per-canister `/summary?top=20`,
`/executions?after=seq&limit=n&function=text`, `/pages/<page>`, and `/mcp`.
Sequences order finished executions across an instance; they are not wall-clock
instruction interleavings. Pagination is exclusive-after and exposes clear gaps.

Stop preserves RAM records. Deleting an instance keeps an `Arc` to its recorder
for viewer readout; viewer stop/clear can operate on that retained recorder.
Nothing makes traces durable across server exit. Export before teardown and
never clear another experiment's records. Retrieval clones recorded vectors;
RAM use, locks, range conversion, IPC and JSON work scale with trace size.

The source adds no canister Wasm probes, scratch pages or instruction debits for
recording. That avoids our Wasm profiler's layout/bookkeeping costs, but does not
prove zero host overhead, unchanged scheduling or unchanged measurements.
The [later IC audit](../2026-10-19-page-locality/ic-review.md) records
58 actual-binary calibration assertions and matched RRT/HRRT trace-on/off
progress, cycles, latency and memory. Three populated SDK calls also reproduce
their historical instructions, cycles and state with tracing off/on. Full
matched Heavy16 traces separately validate page ranges and instruction totals.
These checks establish the measured cases, not zero host overhead in all loads.

## Recommended actual Rust integration

The experimental runner pins the custom binary by hash and uses host-only trace
adapters with the existing clients. Keep control/candidate runs on that same
server; do not compare a custom-master candidate directly with an old-release
control. Recalibrate a changed binary. The local 16-major Rust client also
exposes these extensions directly.

For Heavy16, the default detailed capture selects three busy rounds across all
sixteen canisters, then exports the selected execution-start cohort after normal
completion so paused DTS entries can finish. Preserve boundary work counters;
equal rounds can contain different work. Opt-in complete capture starts before
the load and includes the ordinary publication/maintenance tail, exporting one
final raw phase before administrative status calls. Save hashes and full-work,
deadline and tail checks. Separate query rows and traps; native page fees are
already included in native instruction totals. Aborted DTS attempts emit no row;
the scheduler does not charge canisters for aborted DTS work, but its effect on
replica work and latency is outside this finished-entry sum.

Heavy16 is primarily workflow machinery with minimal/scalar reducers: use these
addresses to investigate execution heads, scheduler/queues, transport batches,
callbacks and allocation/reclamation. Page histories need symbol/layout evidence
to identify objects; first touch is not automatically avoidable cost. Populated
ledger/B+tree policies require their separate workload. Simulation wins there do
not establish a heavy16 improvement or justify an allocator change by themselves.
