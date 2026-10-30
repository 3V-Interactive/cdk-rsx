# Selected LZ4 actual IC qualification

All five Fourcans lifecycle checks and all 15 callback checks pass for factory
`945d81c5226f009683fb96a46be4e52e2473701f`, SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. Read-only IC logs confirm intentional
trap counts 1/1/2. [qualification.json](qualification.json) binds the exact images,
source guards, commands, exits, raw results, artifact receipts and cleanup. This
is the actual IC lifecycle/callback gate; performance selection remains separate.

The unchanged Fourcans runner used the exact canonical selected Heavy image
`0e83f8056472c542ce80db0692b29af39d9ae76022684cf7bb8938081f93e7ac`,
3,674,688 bytes, from persistent
`playground/lz4-simd-20261030/selected-finish-artifacts-001`. Its 1,050 manifest
records verify before and after the runs. The [result](fourcans-lifecycle/result.json),
[stdout](fourcans-lifecycle.log), [command receipt](fourcans-lifecycle-command.json)
and [artifact receipt](fourcans-artifact-receipt.json) record exit 0 in 58.042 s:

- Heavy graphs and typed permanent block bytes.
- Drained composed-root KEEP preserving history, replay, counters, peers and metrics.
- Fresh heavy work after KEEP.
- Pending-work KEEP rejection without deadline refresh or state loss.
- Original scheduled wait continuation followed by successful drained KEEP.

Root separately canonically built the current callback image
`974e3a70269135d1dd26050f52a69975e13ea223b3f94066fec5751cee41004d`,
1,652,427 bytes, with `--features tripwire` from the same frozen tree. Its 21
published outputs and 1,047 complete manifest records verify. The
[build receipt](callback-build-receipt.json), [build log](callback-build.log) and
[manifest](callback-build/manifest.json) preserve its identity. This lane ran no
Cargo or build command.

The unchanged `callback-safety-logs.mjs` passed real reply/reject classification,
malformed and oversized ACK handling, exact retry bytes, cycle preflight,
response limits, physical/logical lifetime, trap rollback and cleanup,
uncertainty/reconciliation, KEEP barriers and fresh work after drained KEEP.
[Actual IC results](callback-safety/actual-ic.json),
[trap logs](callback-safety/callback-trap-logs.json), [stdout](callback-safety.log)
and [command receipt](callback-safety-command.json) record all 15 checks passing,
exit 0 in 24.544 s. The current fixture retains its `EnvelopePacket` receive
adapter and bound, native mapper, handler callbacks and original assertions.

The [before guard](input-guards.tar.gz) (`inputs-before.json`),
[before lifecycle guard](input-guards.tar.gz) (`inputs-before-lifecycle.json`),
[after callback build guard](input-guards.tar.gz) (`inputs-after-callback-build.json`) and
[final guard](input-guards.tar.gz) (`inputs-after.json`) match apart from capture time: 2,050 materialized
tracked factory files, 429 SDK files, complete tracked inventory, actual
HEAD/index SDK gitlink, generated host runtime and fixtures. Source SHA256 is
`2ec2150586cf02365351efac1376c745ef79c792629b41bdcb8f4cd5241e34e2`.
Both selected Git roots remain clean. No source or fixture code changed during
qualification. [Final manifest verification](manifest-verification-after.json)
passes for both artifacts. This lane's separate preservation guard covers 44
tracked files: 42 crypto files, the Chat memory file and the encoder research
note. All retain their exact bytes; see the
[preservation comparison](main-tracked-wip-after.json). That tracked-only guard
has a different population from root's
[original local-file receipt](original-local-files.json),
which also covers the untracked `2026-663.pdf`.

Both runs used verified PocketIC SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`,
with `RRT_PIC_SERVER_URL` unset and separate fresh short private state roots.
The [lifecycle cleanup](fourcans-lifecycle-cleanup.json) and
[callback cleanup](callback-safety-cleanup.json) confirm each owned server and
state child is gone; only empty `/dev/shm/lz4life` and `/dev/shm/lz4cb` parents
were removed. No other server or state was touched. Runs were serial and this
lane launched no Heavy16 run. The [procedure](reviewed-procedure.md) records the
reviewed prerequisites and exact commands.

The earlier `7efbba36` [before guard](input-guards.tar.gz) (`inputs-before-pre-doc-7efbba36.json`) and
[capture helper](capture-inputs-pre-doc-7efbba36.py) remain unchanged.
The [documentation follow-up receipt](documentation-followup-945d81c5.json)
proves that only LZ4 patch notes and vendor README text changed before the fresh
`945d81c5` guard and images. Earlier source probes retain their original identity.
A [preflight note](preflight-feature-assumption.json) preserves an incorrect
local feature-list assertion made before any server or fixture launch; the
published Heavy configuration is exactly `tripwire` plus `tripwire-workload`.

These are fresh-install/current-image self-KEEP checks. They do not qualify an
old class ABI, old contract, other codec or migration. Callback scope excludes
SYS_UNKNOWN timing, call_perform failure, pre-first-poll cancellation,
delivery-tail bounds and financial application accounting. Heavy16 instructions,
cycles, page charges, latency and memory remain separate root/reviewer gates.

The six full source/inventory guard snapshots are stored together in
[input-guards.tar.gz](input-guards.tar.gz), with exact original file hashes in
the [archive index](input-guards-archive.json). Frozen JSON receipts retain
their original paths. Extract the archive into this directory before replaying
those references; extracted copies are ignored. This keeps repeated full
inventories out of ordinary text diffs without changing captured bytes.
