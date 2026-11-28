# Local history archive rollback qualification

The failed V2 KEEP restored the original Wasm module, the full Hylix stable
image, and upload receipt `2` at offset 65,536. A valid V2 then installed on
the same canister, and the original generated V1 client published the exact
262,144-byte replacement. Both candidates and the running V1 used the same
SDK snapshot and persistent declarations.
[Round 2 archive](../round-2/xx6-archive.md) ·
[SDK upgrade contract](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)

## Changes to the trial

- The fresh app under `playground/xx6-round3/` reuses Round 2's versioned
  root and Hylix memory files, ordered draft vector, upload cap and exact
  offsets. The root still opens a single physical stable provider. The
  evolving status DTO uses direct `#[derive(ic_wire::Wire)]` with
  `ic-wire = "=0.34.0"`. V2 appends optional tuple slot 4, the remaining
  byte count. An editor-only query reports the active upload receipt and
  offset in both binaries. [IC Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)
- Following the maintained Hylix probe, the isolated bad build enables
  `trap-after-restore` and `wire-v2`. The restore hook first admits and binds
  the actual canister. A scoped write confirms the populated fixture, retires
  the partial draft and its chunk, replaces the old publication with a sentinel
  blob, and increments the revision. A fresh read scope checks the sentinel
  bytes, revision and empty draft after write finalization. Only then does
  the hook call `cdk_rsx::trap` with a unique marker.
  [Hylix lifecycle fixture](../../../../tests/canisters/hylix-probe/README.md) ·
  [Fixture's trap pattern](../../../../tests/canisters/hylix-probe/src/qualification.rs)
- The host verifies the canonical receipts for all three files and installs
  the uncompressed prepared Wasm. It reads `canister_status` through the IC
  management contract to identify the installed module. Ordinary app calls
  continue to use their exact generated IC Wire TypeScript codecs.
  [Management hash example](../../../../tests/pocketic/packaged-quickstart.mjs)

## Installed result

| Stage | Observation |
| --- | --- |
| Populated V1 | Original publication remained readable after 64 KiB of a new draft committed. Wrong editor, oversize, duplicate offset and incomplete publish were refused. V2's client saw slot 4 absent in the V1 reply. |
| Failed KEEP | PocketIC returned `CanisterCalledTrap` with the marker `archive rollback probe after completed Hylix write and readback`. The management module hash still matched V1, the full 196,608-byte stable image matched the baseline, and the old client read receipt `2` and offset 65,536. The already accepted first part still rejected a duplicate append. |
| Valid KEEP | The installed hash changed to the correct V2 artifact and the image still matched the baseline. On the same V2 reply, the V1 client read the three known slots and the V2 client read an additional present remaining value of 196,608. |
| Resume and cancel | The original client resumed the same receipt, appended the remaining parts, and published 262,144 byte-identical bytes once. V2 read every part and EOF. Cancel preserved the published attachment, stale receipts were refused, and four equal-size cancellations held stable capacity at 1,114,112 bytes. |

App lockfile generation, both locked fetches, all three canonical builds,
and the installed runner succeeded on their first attempts. The deliberate
trap was the observed upgrade error. The management hash check came from
the packaged Quickstart example, while the separation between write frame,
readback and trap came from extending the Hylix fixture pattern for this app.

## Reproduction

Use the ignored app, pinned snapshot, and installed PocketIC harness
dependencies. The first archive's application code and evidence remain
separate. This run copied the previous lane's registry and Git dependency
caches into a private Cargo home. The target started empty.

```sh
archive_lane="$PWD/tmp/ai-app-trials-round3/xx6"
archive_source="$PWD/tmp/ai-app-trials-round3/source"
archive_app="$PWD/playground/xx6-round3/canister/Cargo.toml"
archive_replay="$(mktemp -d "$archive_lane/replay.XXXXXX")"
export CARGO_HOME="$archive_lane/cargo-home" CARGO_TARGET_DIR="$archive_lane/target"
export TMPDIR="$archive_lane/temp" CARGO_BUILD_JOBS=3
source "$archive_source/tools/env.sh"
cargo fetch --manifest-path "$archive_app" --offline --locked
cargo fetch --manifest-path "$archive_source/cdk-rsx/Cargo.toml" --offline --locked
python3 "$archive_source/cdk-rsx/tools/build-app.py" --manifest-path "$archive_app" \
  --out-dir "$archive_replay/v1" --name archive --offline --locked
python3 "$archive_source/cdk-rsx/tools/build-app.py" --manifest-path "$archive_app" \
  --features trap-after-restore --out-dir "$archive_replay/trap" --name archive --offline --locked
python3 "$archive_source/cdk-rsx/tools/build-app.py" --manifest-path "$archive_app" \
  --features wire-v2 --out-dir "$archive_replay/v2" --name archive --offline --locked
env -u RRT_PIC_SERVER_URL -u RRT_PIC_STATE_DIR node playground/xx6-round3/acceptance.mjs \
  "$archive_replay/v1/archive" "$archive_replay/trap/archive" "$archive_replay/v2/archive" \
  "$archive_replay/acceptance.json"
```

## Authoring implications

For a late rollback proof, put the deliberate trap after the write frame
has completed. Check the changed owner in a new read frame first so the
expected trap implies that stable writes and retirement actually ran.
Match a unique marker and error code in the host. A startup refusal exercises
a different boundary. Recovery here relies on the IC's atomic install
transaction around the entire post-upgrade method.

Check both business recovery and installation identity. Module hash and full
stable image validate the rollback, and the old client must also see the
original publication, preexisting upload ID and correct next offset. Then
apply the good upgrade and finish that same draft. To test a new optional
slot, decode the same response bytes with V1 and V2 while the field is
present. The extension marker alone and a successful new-client-only call
leave parts of this check unobserved.

This fixture covers a late restoration failure with one Hylix provider
and an unchanged persisted schema. Changed-layout conversion, catalog
rejection, and active cross-canister work each require their own cases.

## Exact run identities

- Unified commit `4c57b5943ff45130649d3e46429c7601939cbaa8`, SDK tree
  `087b314d4f2d7a8b0a4a1b9f403a340497304803`, compiler
  `nightly-2026-10-15` (`7df81381d027710708209f36b98d11b1c88f8d2e`),
  target `wasm64-unknown-unknown`, Node 24.22.3. PocketIC 16.1.0 SHA-256
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- All manifests captured the same 1,589 SDK-relative paths, including the
  canonical host-tool workspace. Their sorted UTF-8 `path<TAB>sha256<LF>`
  rows hashed to `e53daa0bcc7c377510e75ecf4023d1ecb0a186c64ea3b9291c5201ec77284fe1`.
  Every SDK source row separately matched its Git blob at the pin. The
  runner verified 1,618 inputs and outputs per artifact.
- V1 Wasm, default features
  `385b25f1db8d3e0c5cf0115a18e5789050eb10434bef379689433c5d1732e63f`.
  Bad V2 Wasm, `trap-after-restore,wire-v2`
  `45432b5a80cb9442906210a2e4ca9b79c207b66c840abb37409880554d80973e`.
  Valid V2 Wasm, `wire-v2`
  `a74eab1e5197bf4c32a272cfd3b76508be78b1bc5b920593bdfe650fc041fb05`.
- V1 Wire descriptor
  `f7874a03a4fc0dceb15ae7e0129e22e692e3bdf94fbe13e2ff24ed130d5e8dd0`
  and generated binding
  `9336920eb95942183cc6b9575a8ed8933fb4eeeee0041e28995b4f042ba7b10c`.
  Both V2 artifacts shared descriptor
  `02489a3b8fbfd67db39188b64b2de1a618dcafbea8cf3516f1f22e05f98cf01d`
  and binding
  `abc84f4987d69b276038624c47a13465f5a2c5b7305e89f58c22de98607944c1`.
- App lockfile `7596442cb0a18720ae64c431efe761e7382974d1f7c0a266665a97e83e8fb31f`.
  Runner `abc46236ea78d794a77f3cb4c861387a73d5b22a8414dcda817a38aa20683b4e`.
  Stable image `9fbc28e250e1ad0bfff84956700bc4d0cab43b84b8e50302b8aecdf6572f9a2e`.
  Final publication `aa410c09344f8604c26c04b390e5b3d9db1b76653b673481f6a7b7c1811c0707`.
- V1 build recorded 78.3 s with a fresh target. Bad V2 and valid V2 used
  the same warmed target and recorded 26.9 s and 26.6 s. Receipt
  verification and the acceptance run took 13.9 s of host time.
