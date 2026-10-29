# B Tripwire callback qualification

The actual IC callback gate passed all 15 checks on 2026-10-29 using unchanged
frozen Newstack `0a1d4952d687fc4f2b827568b33be91221ac0217` and SDK
`cb0505c6a77a00314cfbec804114c20c9fa2fe36`. The fixture enabled `tripwire`, so
Reactor replies used the schema-bounded owned inline response with the u16 length.
The runner needed no correction or copied replacement. Both source worktrees
were clean after the run.

Canonical fixture Wasm SHA-256:
`0e20986d61f46ca2023bc4da67229be728aed74d13a1ceb039d406b0ef9c8c97`.
The exact prepared artifact is 1,635,826 bytes. The pinned PocketIC 16.1.0
executable was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
`verifyBuild` checked all 1,000 recorded build input/output hashes before install.

The unchanged runner
`205dea364764a3017c897d84e54db8ea7631b244e6f76b0defc3d172e1877e1f`
validated genuine rejects, callback mutation rollback and cleanup, malformed and
oversized ACKs, exact saved-byte retries without duplicate dispatch, cycle
preflight and local response caps, native/handler uncertainty and accounting,
live-work KEEP rejection, explicit original-operation reconciliation, drained
KEEP and fresh post-upgrade work. `actual-ic.json` contains each assertion group,
rejection and state snapshot; its SHA-256 is
`6f7fb70a802a517210f0a97ca3ef1f39172e58f8333cb80621920f78b30146c7`.
The final active, callback-unit, permit, pending, logical and physical counts
were all zero. There was no failure file.

The canonical build used the shared exclusive warm target and no changed build
helper. Native compilation took 28.61 seconds and Wasm compilation 27.41 seconds.
The target lease was returned immediately after successful canonical packaging,
before the actual IC run. `callback-build.log` preserves the full command/output.

The runner unset `RRT_PIC_SERVER_URL` and used its own short state root
`/dev/shm/twr2cbpic`. The observed owned server was PID 2151132 on port 37001,
separate from the full B benchmark. The runner shut it down normally, and the
receipt verifies that no owned server process or state child remains.

`artifacts/` preserves all 22 canonical bundle files byte-for-byte, including the
complete source archive, prepared/raw Wasm, compiler/policy receipts, native
builder, generated Wire metadata/runtime and hashes. Their original absolute
paths remain unchanged inside receipts; archived copies are not presented as a
fresh build. `receipt.json` records every original/archive hash, launch/result
hash, final counters and cleanup observation. No A/B source or artifact was
changed by this separate fixture build/run.

The gate excludes SYS_UNKNOWN timing, call_perform failure, pre-first-poll
cancellation, delivery-tail bounds and financial application accounting. It is
behavior/recovery qualification of this fixture and selected SDK path, not a
Heavy16 performance result or a measurement of the fixture's Wasm allocation
classes.
