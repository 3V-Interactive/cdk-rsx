# Provisional candidate actual IC qualification

Root granted qualification of provisional source
`b4cc74d1dc2839d5d9b0fc696b29db0bfd5010e8`, SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, at
`playground/tripwire-r4-20261030/compression-fast`. Selection remains **PENDING**
the performance result and root's decision. Lifecycle passed all five checks on the actual
Heavy image `494ffe07483c4ad1d8103a264f6c63ea18dde47390ba7a504e0d496938a54d9b`
from `/dev/shm/tripwire-r4-20261030/workspace-artifacts`.
[The before guard](inputs-before.json) records 1,883 factory files, 429 SDK files,
fixtures and generated host runtime. Callback waits for its separately published
current image. These fixtures run serially; this lane launches no Heavy16 run and
uses no Cargo. Root retains the limit of two concurrent Heavy runs and owns all
build leases. The commands below document the reviewed qualification procedure.

[Lifecycle result](fourcans-lifecycle/result.json),
[stdout](fourcans-lifecycle.log) and
[command/timing receipt](fourcans-lifecycle-command.json) record exit 0 in 53.6 s.
Its owned private server and state children are gone, and only the empty
`/dev/shm/r4final-life` parent was removed; see the
[cleanup receipt](fourcans-lifecycle-cleanup.json).

## Prerequisites and scope

- Verify both real Git roots, selected commits and actual SDK gitlink. Preserve a
  complete source guard plus hashes of fixture/runner files and generated
  `tests/pocketic/.generated` runtime files before/after the callback build and
  both runs. Keep sources and runner code frozen throughout qualification.
- Both manifests must pass `verify-build.mjs`, pin PocketIC SHA256
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`, and record
  unchanged build inputs. Fourcans requires its selected typed block verifier,
  Wire descriptor and Tripwire ingress/header layouts. Retain both artifact
  manifests and receipts; the callback image is a distinct artifact.
- The selected worktree needs Node 24, the existing tests/pocketic and Fourcans
  host dependency installations, generated host runtime, and an existing
  `rrt/tmp` parent. Both output directories and private state roots must be fresh.
- Clock and common-route packing require no callback implementation adaptation:
  the callback fixture already drives the shared Reactor controller. The clock
  change still requires this fresh actual callback test. If LZ4 compression is
  selected, verify that its frozen source changes callback-probe's Tripwire
  receive adapter from `BatchPacket` to `EnvelopePacket` and uses the envelope
  receive bound. The compression owner has prepared this adaptation; it must be
  part of the selected callback build.
- Leave callback trap, uncertainty, identity, retry and KEEP assertions intact.
  These are fresh-install/current-image self-KEEP tests, not old-contract
  cross-upgrade qualification. Transport changes do not alter the native call
  mapper or handler callback implementation covered by this fixture.

Root's callback build, only under its exclusive target lease and in the selected
worktree (this lane must not run this command):

```bash
export CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target
export TMPDIR=/dev/shm/tripwire-r4-20261030/final-callback-build-temp
source tools/env.sh
python3 rrt/tools/build.py --app callback-probe --features tripwire \
  --output "$R4_CALLBACK_ARTIFACT" --target-dir "$CARGO_TARGET_DIR" \
  --pocket-ic /srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic
```

## Node commands after root's artifact grant

Run from the selected source root. Set `R4_SELECTED_ROOT`,
`R4_FOURCANS_ARTIFACT` and `R4_CALLBACK_ARTIFACT` to root's exact granted absolute
paths; do not substitute an older artifact or relocate its provenance paths.

```bash
set -euo pipefail
cd "$R4_SELECTED_ROOT"
mkdir -p rrt/tmp
node tests/pocketic/verify-build.mjs "$R4_FOURCANS_ARTIFACT/manifest.json"
node tests/pocketic/verify-build.mjs "$R4_CALLBACK_ARTIFACT/manifest.json"
test ! -e rrt/tmp/r4-final-lifecycle
test ! -e rrt/tmp/r4-final-callback
test ! -e /dev/shm/r4final-life
test ! -e /dev/shm/r4final-cb
env -u RRT_PIC_SERVER_URL RRT_PIC_STATE_DIR=/dev/shm/r4final-life \
  node rrt/tools/fourcans-lifecycle.mjs \
  --source-root="$R4_SELECTED_ROOT" --artifact="$R4_FOURCANS_ARTIFACT" \
  --output="$R4_SELECTED_ROOT/rrt/tmp/r4-final-lifecycle"
env -u RRT_PIC_SERVER_URL RRT_PIC_STATE_DIR=/dev/shm/r4final-cb \
  node rrt/tools/callback-safety-logs.mjs "$R4_CALLBACK_ARTIFACT" \
  "$R4_SELECTED_ROOT/rrt/tmp/r4-final-callback" "$R4_SELECTED_ROOT"
```

Capture each exact command, UTC start/end, exit and stdout in this directory.
Export lifecycle `result.json`, callback `actual-ic.json` and
`callback-trap-logs.json` here with hashes. Preserve any failed attempt separately.
After the sessions shut down, verify that their owned server processes and
temporary state children are gone; remove only the empty private state parents.
Touch no other server, viewer, instance or state tree.

Acceptance is the same as [Round3's final qualification](../../2026-10-30-tripwire-round3/final-qualification/README.md):
all five lifecycle checks, all 15 callback checks, and read-only IC log trap
counts 1/1/2. Lifecycle covers heavy graph/block behavior, drained KEEP and fresh
work, pending-work rejection with unchanged state, and continuation on the
original wait. Callback covers actual reply/reject classification, malformed and
oversized ACKs, exact retries, preflight/response caps, callback rollback/cleanup,
physical/logical lifetimes, uncertainty/reconciliation and KEEP barriers.

The callback fixture excludes SYS_UNKNOWN timing, call_perform failure,
pre-first-poll cancellation, delivery-tail bounds and financial application
accounting. Neither fixture establishes Heavy16 instructions, cycles, latency,
IC time-call counts or cross-format upgrade compatibility; those remain separate
root/reviewer gates.
