# Current Motoko Heavy16 build and run

The fresh canonical build reproduces the current uninstrumented Motoko actor exactly: `4b1614647edd49be644ec1d927a6f618d62feb0aa1a6a2bf806cb45cdb98c197`, 4,303,239 bytes. Build time, including canonical workflow generation/typechecking, was 111.77 seconds. All 943 copied source, generator, dependency, compiler and plugin inputs stayed unchanged; generation changed no captured files.

The snapshot includes Takt `602609ca` **and its current dirty/untracked bounded ICWire adapters**, Reactor `5532e0cc`, and Rechain `2f523027`. Neighbor repositories were read only. The installed Motoko compiler is `2.0.0-16-g9f6ebeedc-dirty`, pinned with its RTS and the `icwire`, `sha256`, `mutable-map`, `queue`, and `history-ring` plugins. The artifact is Wasm64 with enhanced orthogonal persistence. Public endpoints and the Reactor batch envelope remain Candid; internal payloads use ICWire.

The current canonical builder ran only in the immutable copy at `rrt/tmp/perf-round11/motoko-current/source/takt`. Compiler outputs are under `artifacts/`, with exact source/tool records in `source-before.json`, `source-after.json`, `build.json`, `compiler-command.json`, and the compact source archive. The already-present neighbor actor was compared by hash only after the fresh build passed.

The run uses the copied **ordinary current** Fourcans harness, not the InstructionProfile diagnostic actor or its different 50,000-root Heavy Chatty workload. Host-only adaptations select the pinned shared server, preserve single-submission ticks, capture native memory-access traces, and measure a separate normal publication tail. No guest probes, forced flush, collector call, or replica instruction override is used.

Configuration: 16 same-subnet canisters; 30 arrival rounds at 1,000 roots/s and 600 ms/round; 500M Reactor cutoff; batches of 1,024 items / 1,900,000 bytes; concurrency 4,096; 40 callback units; ordinary DTS limits. Expected work is 18,000 roots, 1,200 children, 19,200 successful executions, 594,000 visits, 180,000 router deliveries, 360,000 accepted frames and 27,600 blocks. Primary trace capture begins after setup and ends at normal business drain. Complete capture continues through ordinary scheduled publication to final tip 1,724 on every canister and zero transport/runnable/permit/callback state. Motoko does not expose a separate GC-debt predicate.

The server is immutable PocketIC `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`, using the existing server at port 42653 and viewer 8090. This lane owns only its instance, not the shared server. The run guard pins 2,904 inputs including the actual artifact, harness and JS dependencies. Commands and raw results are in `rrt/tmp/perf-round11/motoko-current/{run-start.json,run.log,run/}`.

Admission-to-completion latency is the common execution cohort. Motoko submission-to-completion includes IC ingress scheduling; RSX receipt-to-completion starts later and must remain separately labeled. The selected RSX correction aligns timestamp capture at admission. Prepared coordinated scheduling still differs; matching successful counts does not erase that source difference.

The full run **passed** in 74.66 wall seconds: 47 primary rounds (28.2 simulated seconds), zero extra publication rounds, all expected work, all sixteen final tips at 1,724, and zero replicated trace errors. All 2,904 frozen run inputs matched after execution. The lane deleted only its instance19 and did not stop the shared server.

| Complete metered execution | Instructions |
| --- | ---: |
| Native replicated entries | 144,741,895,464 |
| Included memory-page component | 73,756,800,000 |
| Remaining execution charges | 70,985,095,464 |

The remainder is not pure CPU time. The native trace includes completed replicated Wasm entries, including runtime/GC, timers and callbacks, and excludes scheduler-only round accounting. Raw query/inspection rows remain archived separately from replicated totals. The 30,387 replicated entries have zero recorded errors.

All 19,200 executions contribute to admission-to-completion latency: p50 4.8s, p95 10.8s, maximum 19.8s. All 18,000 roots contribute to Motoko submission-to-completion: p50 6.0s, p95 12.6s, maximum 20.4s. These are different cohorts and boundaries. After-trace management inspection reports 192MiB of logical main-memory capacity per canister; this is not live heap or physical residency.

[The compact run summary](motoko/summary.json), [exact result](motoko/result.json), [native traces](motoko/trace-complete/index.json), [run command](motoko/run-start.json) and [after-run guard](motoko/run-receipt.json) preserve the evidence. The first attempt stopped at round10 on a host-only optional scheduler-profile reporting error; it is [preserved separately](motoko/failed-scheduler-profile/README.md). The retry omits that unsupported optional scheduler endpoint and uses the same actor, settings and native trace API. No guest rebuild or performance change was made for the retry.

The [independent Motoko audit](measurement-parity.md) passed. The headline RSX comparison uses a separate build and full run of the admission-timestamp correction.
