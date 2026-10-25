# Archived Motoko control smoke on PocketIC 16

These runs establish installation and small-workload compatibility using archived
Wasm artifacts and the source benchmark feeders/assertions. They do not compare
Rust performance. `provenance.json` pins server, client, artifact, source manifest,
adapted harness and report identities. The compressed JSON files are the exact
reports; temporary Wasm, dependencies and server state stay in `rrt/tmp/`.

| Control | Checks passed | Work |
|---|---|---|
| fkinchat, two subnets × two cells | Complete drain; all retained messages checked in 22 history windows; no errors/traps | 256 users, 16 channels, 757 memberships; 66 admissions/commits/completed workflows, including 4 DMs and 4 additional sender copies |
| Four-cell heavy | Complete drain; all 92 block hashes and certificates checked | 60 roots + 4 children; 1,980 steps; 600 logical endpoint deliveries; 84 physical batch calls |
| Eight-cell mixed | Complete drain; all 96 block hashes and certificates checked | 40 roots + 8 children; 240 steps; 40 logical endpoint deliveries; 72 physical batch calls |

Elapsed simulated time was respectively 1,998 ms, 8,400 ms and 4,200 ms. The
reported Motoko runtime lifetime instruction counters were 399,695,297,
1,973,989,301 and 1,238,101,383. They are the source's counters, not independently
metered complete Rust endpoint wrappers or scheduler-inclusive replica totals.

The original fkinchat build manifest's outputs match, but 27 current compiler or
plugin inputs differ from that old manifest. All 209 source files captured for
the historical fourcans artifact still match its frozen source manifest. Its
endpoint telemetry was unconditional; current source defaults telemetry off.
Fresh-current source builds are required for the final matched comparison.

The source harness was staged in `rrt/tmp/control-smoke`. `harness-adaptations.patch`
records the small changes: use installed PicJS rather than Ash's dependency
path, use the existing fkinchat strict-tick session against stock PocketIC 16,
leave unavailable custom replica profiling null, and label artifact provenance.
Clock readings are rounded to integer milliseconds only after asserting the
correction is <0.001 ms. Requested advances are integral milliseconds, and the
original exact elapsed-time assertion remains. The failed raw-clock preflight
is retained as evidence of the client precision issue.

`run-chat.mjs` is the small configuration/verification driver used in that staged
directory. The fourcans runs use the copied original `benchmark.mjs` with
`--canisters=4 --workload=heavy --loads=1 --arrival-rounds=1` or
`--canisters=8 --workload=mixed --loads=1 --arrival-rounds=1`, together with
`--round-ms=600 --batches=1024 --budget=500000000 --concurrency=4096 --callbacks=40`.
`TAKT_BUILD_DIR` points to the copied artifacts; `--pocket-ic` selects the pinned
RSX PocketIC 16 binary. `TMPDIR` points inside the repo. All owned servers were
shut down after each successful run.

The source `node --test bench/harness.test.mjs bench/workload.test.mjs` suite
passed all 15 tests. Those tests do not replace the separate actor correctness
suite or future Rust recovery tests.
