# Graph diagnostics and orchestration page-profile ownership

Implemented directly in `/dev/shm/newstack-takt-ux-20261027/integration` and its `cdk-rsx/` SDK checkout. No Cargo, compiler, test suite, build cache, worktree or commit operations were performed by this lane.

## Graph API extraction

Moved the SDK's count/checksum/work diagnostics from `cdk-rsx-graph-nyxus/src/algorithms.rs` into the benchmark owner at `bench/nyxus-graph/src/diagnostics.rs`:

- `Reduction`, `TraversalScratch` (including `new` and `capacity_bytes`) and the private `edge_checksum` helper.
- `intersection`, `candidates`, `reduce_neighbors` and `impact`, exposed to the fixture through its crate-private `GraphDiagnostics` extension trait.
- The two independent diagnostic oracle tests, now in `bench/nyxus-graph/src/diagnostics/tests.rs`: `useful_work_reductions_and_bounded_impact_match_an_independent_oracle` and `bounded_impact_reuses_scratch_without_retaining_previous_search_membership`.

The benchmark imports the extension and retains its existing operation calls, input generation, work limits, checksums and scratch accounting. The method bodies are byte-for-byte identical after changing the inherent impl to the extension impl and removing the impl methods' `pub` qualifiers. No graph storage/private API extension was needed. The unused `algorithms::key` convenience constructor was removed with the module; current consumers construct the unchanged public `EdgeKey` record directly.

The SDK has no forwarding facade. Its physical admission, mutation/oracle, exact reverse projection, pagination, duplicate transition and degree-adaptive correctness tests remain with the SDK. Only the diagnostic oracle tests moved. SDK graph README, graph guide and status now describe the storage/adjacency API; diagnostic contracts and scratch explanations moved to the benchmark README.

Removing the diagnostic source from the package naturally changes `GRAPH_POLICY`, which hashes the complete package source. This lane did not modify the policy mechanism, stored graph representation, graph algorithms in adjacency/storage, memory definitions, or any Collections policy root. Existing artifact/lifecycle qualifications are not reasserted for this edited source.

## Profiling label ownership

Removed Reactor/Takt declarations from SDK `cdk-rsx-page-profile/src/lib.rs` and declared them in each existing shared orchestration profiling owner:

- `rrt/crates/cdk-rsx-reactor/src/profile.rs`
- `rrts/crates/cdk-rsx-rrts-reactor/src/profile.rs`
- `hrrt/crates/hrrt-reactor/src/profile.rs`

The owning `profile::labels` modules preserve these exact IDs and artifact names:

| ID | Constant | Artifact name |
| --- | --- | --- |
| 7 | RECEIVE | reactor.receive |
| 8 | PROCESS | reactor.process |
| 9 | FANOUT | reactor.fanout |
| 10 | PREPARE | reactor.prepare |
| 11 | FINISH | reactor.finish |
| 12 | WORKFLOW_STEP | takt.step |
| 13 | WORKFLOW_COMPLETION | takt.completion |
| 14 | WORKFLOW_NATIVE_REPLY | takt.native_reply |
| 15 | WORKFLOW_READINESS | takt.readiness |
| 16 | ROUTER | reactor.router |
| 17 | PREFIX_STORAGE | reactor.prefix_storage |
| 18 | FRAME_READ | reactor.frame_read |
| 19 | ACK_REMOVAL | reactor.ack_removal |
| 20 | WORKFLOW_COMMAND | takt.command |
| 21 | SCHEDULER_RECONCILE | reactor.reconcile |
| 22 | CONTROLLER_TURN | reactor.turn |
| 23 | PEER_ENCODE | reactor.peer_encode |
| 24 | PEER_DECODE | reactor.peer_decode |

SDK labels 1–6 and 25–30 remain unchanged. The SDK scope-preservation test uses generic STORE_READ instead of RECEIVE. Existing `declare_scope!` and `scope_block!` macros still control metadata/marker emission and disabled-expression elision; no second feature gate, replacement label allocator, transport boundary or counter logic was introduced. Declarations remain present in the orchestration profile owners even if a different dependency enables the shared SDK marker feature, avoiding a mismatched local feature gate.

## Source verification and remaining gate

- Compared extracted diagnostic method bodies against SDK HEAD source: identical after the impl/visibility changes.
- Compared label declaration maps against SDK HEAD: all 18 moved labels match in each of the three consumers; all 12 retained SDK labels match.
- `git diff --check` passed for all lane-owned SDK and harness changes.
- Current executable source searches found no stale graph `algorithms` imports, removed SDK label references or deleted source paths. The graph policy audit enumerates package sources recursively and requires no file-list adjustment.
- Read-only ForumX/showtime application searches found no active diagnostic-helper calls. Those repositories were not edited.

Compilation, enabled/disabled marker coverage, native graph/diagnostic tests and documentation checks belong to the root integration gate. No behavior or performance result is claimed from these source checks. No API friction remains beyond importing the benchmark-owned extension in its fixture; the SDK's public graph storage/adjacency API needed no widening.
