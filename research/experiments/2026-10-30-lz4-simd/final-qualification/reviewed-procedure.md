# Selected LZ4 qualification procedure

Prepared for factory `945d81c5226f009683fb96a46be4e52e2473701f`, SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, at
`/srv/shared/code/newstack/playground/lz4-simd-20261030/selected`.
The selected change is the E2 hybrid SIMD encoder; the upstream decoder remains.
No source, fixture, generated runner or production code changes belong to this lane.
The original `7efbba36` before guard is preserved as
`inputs-before-pre-doc-7efbba36.json`, together with its original capture helper.
Root's subsequent `945d81c5` changes only the LZ4 patch notes and vendor README;
the actual Heavy and callback qualification images must use the new commit.
The current `inputs-before.json` is a fresh strict guard at that commit. Earlier
source probe receipts keep their original `7efbba36` identities.

Execution completed with root's exact artifact and serial run-window grants:
all five lifecycle checks, all 15 callback checks, and trap counts 1/1/2 passed.
The lifecycle image is `0e83f8056472c542ce80db0692b29af39d9ae76022684cf7bb8938081f93e7ac`;
the separate callback image is `974e3a70269135d1dd26050f52a69975e13ea223b3f94066fec5751cee41004d`.
See [the qualification receipt](qualification.json) for immutable raw evidence,
source/runtime equality, exact commands and owned cleanup. The commands below
preserve the reviewed procedure used for those actual runs.

The lifecycle run must use the exact root-published selected Heavy image. The
callback run requires its own current, canonically published `callback-probe`
image, built from this same frozen tree with `--features tripwire`. Root owns
the target lease, all Cargo/build commands, artifact publication and run window.
This lane starts no build, server or fixture until root grants its artifact and
run window. Artifact directories are persistent `playground` directories; old
absolute-path receipts and deleted `/dev/shm` artifacts cannot qualify this tree.

## Before the callback build

Read both repository instructions, `docs/rrt.md`, `docs/takt-authoring.md`, and
the Round 4 final qualification procedure. Record the actual factory and SDK
Git roots, clean statuses, HEADs, HEAD/index gitlink and complete hashes of
materialized tracked sources. The guard also freezes the tracked inventory,
fixtures, host locks and generated `tests/pocketic/.generated/wire-*` runtime.
Canonical RRT publication generates that runtime; the preparation snapshot may
record its absence, but cannot substitute for the strict before guard.

```bash
python3 "$LZ4_QUAL/capture-inputs.py" "$LZ4_SELECTED_ROOT" \
  "$LZ4_QUAL/inputs-before.json"
```

Root then builds the separate callback image under its exclusive target lease.
Capture `inputs-after-callback-build.json` immediately after publication and
require strict equality with `inputs-before.json` except the capture timestamp.
Preserve callback build stdout, command/exit/time receipt and the complete
published manifest. Verify that the fixture still receives through
`EnvelopePacket` and `MAX_ENVELOPE_BYTES`. Keep all trap, uncertainty, exact
identity/request/deadline, physical/logical lifetime and KEEP assertions intact.

## Actual IC commands after the artifact/run-window grant

Use root's exact absolute artifact paths in `LZ4_FOURCANS_ARTIFACT` and
`LZ4_CALLBACK_ARTIFACT`. `LZ4_QUAL` is this persistent evidence directory.
Do not substitute an earlier image or alter a manifest's provenance paths.
All output and state paths below must be absent before their first use.

```bash
set -euo pipefail
cd "$LZ4_SELECTED_ROOT"
mkdir -p rrt/tmp
node tests/pocketic/verify-build.mjs "$LZ4_FOURCANS_ARTIFACT/manifest.json"
node tests/pocketic/verify-build.mjs "$LZ4_CALLBACK_ARTIFACT/manifest.json"
test ! -e rrt/tmp/lz4-final-lifecycle-001
test ! -e rrt/tmp/lz4-final-callback-001
test ! -e /dev/shm/lz4life
test ! -e /dev/shm/lz4cb
env -u RRT_PIC_SERVER_URL RRT_PIC_STATE_DIR=/dev/shm/lz4life \
  node rrt/tools/fourcans-lifecycle.mjs \
  --source-root="$LZ4_SELECTED_ROOT" --artifact="$LZ4_FOURCANS_ARTIFACT" \
  --output="$LZ4_SELECTED_ROOT/rrt/tmp/lz4-final-lifecycle-001"
env -u RRT_PIC_SERVER_URL RRT_PIC_STATE_DIR=/dev/shm/lz4cb \
  node rrt/tools/callback-safety-logs.mjs "$LZ4_CALLBACK_ARTIFACT" \
  "$LZ4_SELECTED_ROOT/rrt/tmp/lz4-final-callback-001" "$LZ4_SELECTED_ROOT"
```

Run fixtures serially with Node 24 and the existing typed client/runners. Each
manifest must verify both before and after the actual runs. Require the selected
factory commit, SDK commit/gitlink, feature set, unchanged build sources, typed
block verifier, Wire descriptor and Tripwire header/ingress layouts. Bind all
21+ outputs and complete provenance records through the published manifests.
Hash the server executable immediately before use and require
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` at
`/srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic`.
The separate short state parents prevent Unix socket path overflow. Do not set
`RRT_PIC_SERVER_URL`; each session must own its private server and state child.

Capture each exact argv, environment override, working directory, UTC start/end,
exit and stdout. Copy unchanged raw lifecycle `result.json`, callback
`actual-ic.json` and `callback-trap-logs.json` here, with file hashes. Preserve any
failure attempt under its own fresh suffix rather than replacing evidence.
Capture `inputs-after.json`; require equal strict guards before callback build,
after callback build, and after actual runs. Keep frozen receipts unchanged.

After each session shutdown, inspect `/proc` only for processes whose command
lines mention this lane's exact private state path. Verify no such server
remains and the state parent has no children. Remove only its empty parent with
`rmdir`; do not delete other state or processes. Record cleanup results.

Acceptance is all five lifecycle checks, all 15 callback checks, and read-only
IC log trap counts 1/1/2 for Reactor finalization, native mapper, and the two
handler callback paths. Lifecycle covers heavy graph/typed block behavior,
drained KEEP preserving history/replay/counters/peers/metrics, fresh heavy work,
atomic pending KEEP rejection and original wait continuation followed by KEEP.

This gate qualifies fresh install and same current image KEEP only. It makes no
old-class-ABI, old-contract, other-codec or migration claim. Callback scope
excludes SYS_UNKNOWN timing, call_perform failure, pre-first-poll cancellation,
delivery-tail bounds and financial application accounting. Heavy16 instructions,
cycles, page charges, latency, memory and final performance selection remain
separate root/reviewer gates; this lane launches no Heavy16 run.
