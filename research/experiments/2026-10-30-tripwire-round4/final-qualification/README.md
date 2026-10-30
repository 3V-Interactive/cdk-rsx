# Selected candidate actual IC qualification

All five Fourcans lifecycle checks and all 15 callback checks pass for factory
`b4cc74d1dc2839d5d9b0fc696b29db0bfd5010e8`, SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. Root selected clock + safe LZ4 +
coalesced receive workspace after its separate complete performance audit; see
[the selection record](../selection.json). No performance conclusion is inferred
from these fixtures. The frozen qualification receipt below records the earlier
pre-selection handoff; this note supplies the subsequent decision.

[qualification.json](qualification.json) binds source, commands, exits, result
hashes, scope and cleanup. The complete [before guard](inputs-before.json),
[after callback build guard](inputs-after-callback-build.json) and
[final guard](inputs-after.json) match: 1,883 materialized tracked factory files,
429 SDK files, generated host runtime, and fixture/runner files. Source SHA256 is
`524598dce0aa2dde9f9237ce3ea7db046c397f2a7d62416037dd37549955262a`.
Both independent Git roots remain clean. No source or fixture code changed
throughout qualification.

## Fourcans lifecycle: five checks pass

The unchanged runner installs the actual provisional Heavy image
`494ffe07483c4ad1d8103a264f6c63ea18dde47390ba7a504e0d496938a54d9b` from
`/dev/shm/tripwire-r4-20261030/workspace-artifacts`. Its 1,026 manifest input/output
records verify before lifecycle and again after the callback build.

- Heavy graphs and typed permanent block bytes.
- Drained composed-root KEEP preserving history, replay, counters, peers and metrics.
- Fresh heavy work after KEEP.
- Pending-work KEEP rejection without deadline refresh or state loss.
- Original scheduled wait continuation followed by successful drained KEEP.

The [result](fourcans-lifecycle/result.json), [stdout](fourcans-lifecycle.log),
[exact command/timing receipt](fourcans-lifecycle-command.json) and
[artifact receipt](fourcans-artifact-receipt.json) record exit 0 in 53.6 seconds.
The ignored `rrt/tmp` parent was created before running; no setup failure occurred.

## Callback fixture: fifteen checks and four intentional traps pass

Root canonically built the separate current callback image
`5e61e0d2afa59f34285966c7d56f207aa4d19d5a0fd8524dab3b606ce1d7c5b8`,
1,651,712 bytes, with `--app callback-probe --features tripwire` at the same frozen
source/SDK. All 21 published outputs and 1,023 manifest records verify. The
[build receipt](callback-build-receipt.json), [build log](callback-build.log) and
[published manifest](callback-build/manifest.json) preserve its identity. This lane
ran no Cargo or build command.

The unchanged `callback-safety-logs.mjs` passes real reply/reject classification,
malformed and oversized ACK handling, exact retry bytes, cycle preflight,
response limits, physical/logical lifetime, trap rollback and cleanup,
uncertainty/reconciliation, KEEP barriers and fresh work after drained KEEP.
Read-only IC logs prove intentional trap counts 1/1/2 for Reactor finalization,
native mapping and the two handler callback paths.

[Actual IC results](callback-safety/actual-ic.json),
[trap logs](callback-safety/callback-trap-logs.json), [stdout](callback-safety.log)
and [exact command/timing receipt](callback-safety-command.json) record all 15
checks passing, exit 0 in 23.7 seconds. The fixture uses the selected LZ4 envelope
receive adapter and bound. Transport changes leave its native mapper and handler
callback implementation unchanged; the fresh build also exercises the current
shared Reactor clock/pump.

## Scope and isolation

Both runs used verified PocketIC SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`, with
`RRT_PIC_SERVER_URL` unset and separate fresh short private state roots. Session
shutdown removed each owned server and temporary state tree. The
[lifecycle cleanup](fourcans-lifecycle-cleanup.json) and
[callback cleanup](callback-safety-cleanup.json) verify no owned server remains;
only the empty `/dev/shm/r4final-life` and `/dev/shm/r4final-cb` parents were removed.
No other server, viewer or state was touched. The runs were serial and this lane
launched no Heavy16 run. The [reviewed procedure](reviewed-procedure.md) preserves
the command plan and prerequisites used for these runs.

These are fresh-install/current-image self-KEEP checks, not old-contract
cross-upgrade qualification. Callback scope excludes SYS_UNKNOWN timing,
call_perform failure, pre-first-poll cancellation, delivery-tail bounds and
financial application accounting. IC time-call counts, full Heavy instructions,
cycles, page charges, latency and final selection remain separate root/reviewer
gates.
