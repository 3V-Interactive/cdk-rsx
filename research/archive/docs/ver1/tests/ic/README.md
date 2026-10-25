# IC memory integration test

The [actor installation fixture](../../canisters/memory-demo/src/actor_upgrade_probe.rs)
uses the actual root driver inside one post-upgrade hook. Its item converter
burns over 4.1 billion instructions after an internal batch has committed. The
[actor harness](src/actor.rs) observes three scheduler rounds, an update queued
until V2 is ready, and an old-snapshot query during the pause. It also traps after
activation and cleanup and compares retained/stable arenas byte-for-byte with
their pre-upgrade images and checks the old executable. Fresh V2, same-version
upgrade, retry and incompatible predecessor rejection are checked separately.
Generated `#[cdk_rsx::root]` hooks are exercised by the four ordinary app canisters.
This is not a checkpoint-abort/restart test or a full-capacity benchmark.


Run `../../tools/wasm-retain/smoke.sh` from this directory, or
`tools/wasm-retain/smoke.sh` from `ver1`.

This standalone Cargo package keeps the heavyweight PocketIC dependency out of
the memory library. The server and all test state must stay under `ver1/tmp`.
The runner asserts actual update/query/upgrade behavior; it is not a simulator of
the retained-memory protocol. See [the profile documentation](../../../../../../ver1/tools/wasm-retain/README.md)
for layout, safe-upgrade responsibilities, and unqualified cases.

The active fixture is **wasm64**, with a 6 GiB shared address limit. The
runner checks the transformer's memory64 manifest and queries the actual Rust
pointer width and physical memory size. A dedicated `physical-high` installation
uses the raw retained adapter without a Store catalog: it claims a small extent
aligned at absolute 4 GiB, writes and reads markers at physical and relative
offsets above 4 GiB, verifies trap rollback, then dirties/releases/reuses a
separate two-page extent and checks zeroing and rejected reads after release.
The exact run identity is saved in the adapter's root prefix and preserved through
a V1-to-V2 KEEP upgrade; initialized statics, BSS and runtime allocations reset.
This tests sparse page ownership and addressing, not 4 GiB of collection records
or every byte of the 6 GiB ceiling. Ordinary Store lifecycle tests use other
canister instances and never adopt the raw probe's extra extents.

A second isolated canister probes the `StableMemory` adapter above 4 GiB.
It writes markers across the 4-GiB boundary and at a larger offset, checks
sampled zero-filled pages, and traps after both overwriting the markers and
growing stable memory. The runner checks the intentional trap message, restored
markers and restored physical size, then performs a changed-binary keep upgrade
and verifies both high markers and the ordinary kernel prefix. The stable image
is sparse: the runner never fetches the full multi-gigabyte image. This proves
stable64 adapter addressing and IC rollback/persistence, not multi-gigabyte
collection allocation or the platform's maximum stable-memory capacity.

The high-address canister explicitly sets `wasm_memory_limit` to 6 GiB and a
100T reserved-cycles limit, and adds 100T cycles. Canister settings can impose
a lower ceiling than the Wasm profile: the default wasm-memory limit is 3 GiB.
The benchmark canisters retain default settings and small heaps, so the
high-address probe does not change their instruction samples.

The startup and allocator cases remain: new initialized statics and zeroed
BSS, transient allocations alive across messages, allocator reuse, ordinary
write rollback, missing `keep`/persistence section rejection, explicit memory
replacement rejection, and corrupt-anchor rejection. Every fixture uses one
`Store<HybridMemory<RetainedMemory, StableMemory>>`: retained root metadata and
one resource namespace, with persisted placement for each resource. The third
artifact changes the benchmark map's placement to stable memory; it does not
create a separate stable-memory kernel.

The counter and map use structural persistent records without per-type family
or version annotations. Each root memory file declares its revision once with
`#[derive(MemoryContract)]`, inferred from its `v1` module. The counter attaches to
the fixed default root; the scores map uses the explicit `"scores"` attachment,
without application-assigned owner numbers.
Fields and variants also use build-time name-derived IDs, without manual numeric
tags. Rebuilt fixtures use the same fresh representation across their V1/V2
upgrade; compatibility with previous experimental tag layouts is not claimed.
The runner checks that both benchmark placements use the same canister-local
namespace and reject a deliberately corrupted namespace. The 32-byte public
handles are neither cross-canister object addresses nor authorization tokens.

A separate [mixed graph probe](../../canisters/memory-demo/src/hybrid_probe.rs)
attaches a retained root to a stable `ModuleRef`. The child's stable map stores
a retained `Cell` handle. It follows and mutates that handle, checks the actual
stable-memory byte image changed, then completes two separate write scopes before
failing a third. Three cases ignore a retained write error, a stable write error,
and the final scope's returned error. All must trap immediately and restore the
complete retained and stable images, including allocation counters and capacity.
A separate explicit IC trap provides a control case.

The runner replaces this canister with the changed V2 binary using `keep`,
verifies every graph handle and stable byte, then applies a root schema upgrade
which preserves the exact stable child identity. Finally, one global reclaim
queue retires resources in both arenas; stale handles and restored allocated
block/byte counters verify cleanup. This test owns no async executor.

An additional canister qualifies the higher-level upgrade helper. It
creates seven records in a nested root/child/map contract, starts a source-pinned
`upgrade_plan!`, and copies two records. The runner then installs the actual V2
binary with `keep`, verifies that the saved cursor and progress are unchanged,
and resumes bounded driver turns through activation and cleanup. It checks
every converted value, preserves all sixteen adopted Cell/Blob identities and
their contents, rejects the old root schema, and verifies that obsolete map and
upgrade resources are reclaimed. Normal allocator reclamation drains the final
retired job object in bounded turns after the upgrade driver completes.

The same canister tests `plan.apply(...)`: insufficient work budget and a mapper
error both roll back partially copied targets, leave no job, and keep the source
writable. A successful atomic conversion publishes the new root immediately,
then finishes cleanup over subsequent messages. These fixtures are initialized
explicitly after benchmark samples; they do not add roots to benchmark canisters
or replace IC async machinery. The frozen converter and inline source/target
contracts live in [upgrade_probe.rs](../../canisters/memory-demo/src/upgrade_probe.rs).

The same binary replacement also preserves a V1 root whose V2 has exactly the
same structural schema and a different semantic meaning. A separate
[revision probe](../../canisters/memory-demo/src/revision_probe.rs) checks that
`v1`/`v2` infer revisions 1/2, opening the wrong revision fails despite equal
schema fingerprints, and an atomic conversion changes the amount's unit.
It rejects the old revision after publication and reclaims the old root and job.
Root revisions are persisted checks; filenames alone do not protect stored data.

The [dynamic upgrade probe](../../canisters/memory-demo/src/dynamic_upgrade_probe.rs)
qualifies a parent map containing 32 separately placed child modules plus a
second alias to the first child. Each child converts a Cell's representation,
rebuilds a nested map, constructs a new Cell and Map, and omits an obsolete Blob.
The parent converter uses `rebuild_map_with` and delegates to each child's
converter. A real changed-binary upgrade occurs during copying. The runner
checks that progress and source data survive, then verifies every converted
value, allocation placement, preserved shared alias, and retirement of every
old module/Cell/Map/Blob handle. Aggregate live-resource counts also account for
the newly added resources and completed cleanup. This is a correctness and
restart fixture, not a throughput measurement.

The [scale probe](../../canisters/memory-demo/src/scale_probe.rs) constructs
1,024 child modules, each containing an eight-entry map and a Cell in the
opposite storage tier. Setup uses bounded messages. It samples a complete read
entrypoint body before construction, at 128 and 1,024 children, and with 1,024
and 8,192 pending retirements. Each timed interval includes kernel reopening,
module reopening, the parent-map lookup, child decoding, child-map lookup and
cross-store Cell read. The same last-child path is sampled three times per
state; these are hot-path samples, not randomized latency measurements. The
runner rejects a retirement backlog adding more than 5,000 instructions over
the same lookup after reclamation, when the persistent directory has identical
high-water geometry. It separately records growth-related lookup cost and splits
each sample into kernel opening, module opening and nested lookup. Store
opening may vary by at most 500 instructions across all sampled states. The
runner repeats the sample after a changed-binary keep upgrade, drains reclamation
in bounded turns and reads the graph again.
Stats collection, setup, reclamation, reply encoding and reply accounting are
outside these read intervals. Reclamation has its own write-scope counter.

The runner also writes [measurements.json](measurements.json), a raw matched
retained/stable64 instruction sample with build/server/layout provenance. This
file is generated by actual executions and may change when the implementation
changes. The counter excludes the final reply and post-return accounting; see
its embedded metric/workload descriptions before comparing the numbers.

Both map placements run the same module API workload: one `Module::update` per put,
including bounded root validation/encoding, and one `Module::read` around each
1,000-lookup loop. The [previous wasm64 measurements](../../../../benchmarks/native-results/ic-wasm64-before-locality-2026-10-15.json)
are archived. That version used direct owner transactions and a different
handle/map format, so comparing revisions does not isolate placement or map
layout improvements.

The runner executes 64 idle PocketIC rounds before each upgrade attempt so
install-code scheduling debt does not mask the intended negative-test errors.
IC rate limits remain enabled. These rounds occur after the benchmark samples;
they are test scheduling, not part of the memory upgrade implementation.

The synchronous canister exports intentional corruption and trap endpoints for
negative tests. It is a qualification fixture, not a deployable production app.

The build captures matching `target/ic/source-before-build.sha256` and
`source-after-build.sha256` manifests and refuses source changes during the
three-artifact build. The runner rehashes every listed source and artifact before
execution and again before publishing its report; a stale build or a concurrent
source change fails qualification. The report embeds the verified source and
artifact manifests, the compiled test-harness digest and toolchain identity.
Set `ICRUSTMEM_IC_REPORT` to a path relative to
`ver1` to keep an exploratory report separate from the published measurements;
paths outside `ver1` are rejected.


The focused [`runtime_heap` runner](src/bin/runtime_heap.rs) exercises the shared
page provider with actual 100→120 MiB initialized buffers, ownership across an
await, interleaved rooted Store growth, query/trap rollback, full-run return and
reuse, and zeroed reuse after changed-binary KEEP. A 1536 MiB sparse allocation
initializes and reads only its first/last byte; it is not a dense-memory test.
A 256 KiB upgrade argument is decoded before Store reopening and stays live during
that reopening. The companion application runner's `--codec-only` path preserves
the 65 transition byte oracle and adds 24 Layout/page-boundary cases.

Invoke `runtime_heap SOURCE_ROOT ARTIFACT_DIR PREVIOUS_FORMAT_WASM OUTPUT_JSON`;
the artifact directory holds
the two fresh async-probe and two memory-demo revisions, profile manifests and matching source
before/after-build manifests. The runner verifies those sources against the
specified repository and hashes the installed Wasms and server. Current tests
use Wire. The immutable format2 input is pinned to the earlier public-Wire
qualification hash. Its KEEP attempt must trap in the fixed bootstrap guard,
preserving the old executable, capacity, root, retained payloads and live decoded
heap pin; subsequent root writes and decoded allocations must still work. This
reads a historical test artifact without retaining a compatibility implementation.
Historical fixed-heap and old-image rejection evidence remains in the
[1GiB qualification archive](../../../../../experiments/2026-10-18-runtime-heap-1g/qualification.md);
that archive does not qualify this new page-provider implementation.
