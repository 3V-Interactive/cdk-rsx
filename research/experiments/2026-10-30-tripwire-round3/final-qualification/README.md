# Final combined actual IC qualification

The frozen source is factory `4851c0849387d9cd8a1d151bc5707a93398c2498`, SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. All 1,882 materialized tracked
factory files, 429 SDK files, four generated host-runtime files and 17 fixture/
runner files remain unchanged. The content guard is
`54e2c03b3bac646b1dbc1608fc33831163269cc5435323abe6ec561baa8b141f`; both Git
roots remain clean. No source or fixture edits were made during qualification.

The [qualification receipt](qualification.json) binds commands, exits, result
hashes, scopes and cleanup. [Before inputs](inputs-before.json),
[after callback build](inputs-after-callback-build.json) and [final inputs](inputs-after.json)
preserve runner/fixture and generated-runtime hashes against the
[complete source guard](../combined/source-before.json).

## Fourcans lifecycle: five checks pass

This run installs the actual Heavy16 application artifact
`12f01f912ba783fd001a8644b2d5a657cdf496f911b3d869cd8f24f5cf842e7a` from
`/dev/shm/tripwire-r3-20261030/combined-artifacts`. The unchanged
`rrt/tools/fourcans-lifecycle.mjs` passes:

- Heavy graphs and typed permanent block bytes.
- Drained composed-root KEEP preserving history, replay, counters, peers and metrics.
- Fresh heavy work after KEEP.
- Pending-work KEEP rejection without deadline refresh or state loss.
- Original scheduled wait continuation followed by successful drained KEEP.

[The result](fourcans-lifecycle/result.json), [log](fourcans-lifecycle.log) and
[exact command/timing/exit receipt](fourcans-lifecycle-command.json) preserve the
actual run. The first attempt failed before server creation because ignored
`rrt/tmp` did not exist. Only that output parent was created; the unchanged
runner then passed. The [setup failure record](fourcans-lifecycle-setup-failure.json)
and [original log](fourcans-lifecycle-setup-failure.log) retain that distinction.

## Callback fixture: fifteen checks and four intentional traps pass

The callback probe is a different image:
`b24be8a02990604e8ef2c5daf51a166232d79290e0626588747ed549724c982e`,
1,637,214 bytes, built canonically with `--app callback-probe --features tripwire`
into `/dev/shm/tripwire-r3-20261030/final-callback-artifacts`. The
[build receipt](callback-build-receipt.json), [full build log](callback-build.log)
and [published manifest](callback-build/manifest.json) bind its source and artifact.
All 21 published outputs verified; the target lease was released after this build.

The unchanged `callback-safety-logs.mjs` runner passes all 15 actual callback
checks: real reply/reject classification, malformed and oversized ACK handling,
exact retry bytes, cycle preflight, response limits, physical/logical lifetime,
trap rollback and cleanup, reconciliation, upgrade barriers, and fresh work after
drained KEEP. Read-only canister logs prove intentional trap counts 1/1/2 for
Reactor finalization, native mapping and the two handler callback paths.

[Actual IC results](callback-safety/actual-ic.json),
[trap logs](callback-safety/callback-trap-logs.json), [stdout](callback-safety.log)
and [exact command/timing/exit receipt](callback-safety-command.json) preserve the
run. Its scope excludes SYS_UNKNOWN timing, call_perform failure, cancellation
before first poll, delivery-tail bounds and application financial accounting.
These fixture results are not Heavy16 instruction or latency measurements.

## Isolation and cleanup

Both runs used verified PocketIC binary
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`, with
`RRT_PIC_SERVER_URL` unset and separate fresh private state roots. Fixture session
shutdown removed their owned server processes and temporary state trees. After
export, no server referenced either root; the empty `/dev/shm/r3life` and
`/dev/shm/r3cb` parents were removed. No other server, viewer or state was touched.

The root's independent full Heavy16 run and raw cost audit qualify combined
performance separately. Individual component savings and callback fixture
measurements are not combined into a benchmark claim.
