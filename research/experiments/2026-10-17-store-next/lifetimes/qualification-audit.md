# Final integrated qualification and authoring audit

Read-only command audit, 17 October 2026. No broad gate was run for this audit.
Run against the final integrated SDK, after all selected code is frozen; lane
receipts built against isolated component patches are not integrated receipts.

## Smallest complete correctness gate

| Existing command | Coverage relevant to this batch |
| --- | --- |
| `ver1/tools/check.sh` | Formatting; all workspace native tests and doctests; Shop/Store/Collections without defaults; eager codec and third-party adapter contracts; isolated Principal feature authoring; builder tests; architecture and Wasm suspension contracts. No actual IC execution. |
| Recursive fixture native tests with all features | Independent workspace omitted by `check.sh`; recursive structural/object/semantic schemas, root conversion, exact adopted identities and alias accounting. |
| `run-examples.sh` | Ten canonical app Wasms; ordinary typed endpoints, populated Shop root/opaque-child conversion, adopted collections, async callbacks and drain boundaries. |
| `run-standalone.sh` | Four canonical independent app Wasms; constructor/feature configuration and recursive actual V1-to-V2 conversion. |
| `wasm-retain/smoke.sh` | Three memory-demo Wasms; actor DTS, rollback after activation/cleanup, mixed placement, staged cross-binary restart, nested conversion/aliases, adopted Cell/Blob identity and high addresses. |
| New-collection qualification | Twelve Wasms; actual Map/HashMap/RadixMap V1-to-V2 value conversion in **both placements**, mutation/trap/retry/KEEP; four collection boundary fixtures in both placements. |
| Raw-lifetime fixture | One newly built Wasm; conflicting and unchanged raw callbacks, metadata-only constructors, immortal anchor retain/release/reclaim and explicit retirement rejection. These exact cases are absent from the canonical IC runners. |

`Cell` and NodeStore generic adapters have native coverage in the workspace;
memory-demo additionally checks adopted Cells and nested generic tasks on the IC.
Do not describe adoption as a type-changing Cell/Node conversion on the IC.
The new oversized first-item allowance has focused native custom-Stack coverage;
many small items in a large IC population are not an oversized-item IC probe.
No new PocketIC client or duplicate suite is needed.

The parent's final matched migration/Principal/descriptor/normal-operation
campaigns remain a separate performance gate. In particular, post-conversion
Map mutations must be compared against post-conversion baseline mutations;
native backing IO is not an IC instruction claim. Reuse a final receipt only
when its complete source/artifact hashes match the integrated selection.

## Runnable environment and output routing

Use an unused artifact directory and serialize Cargo builds against the shared
target. This recipe assumes the existing PocketIC 16 executable. The qualification
runner specifically uses `ver1/tmp/pocketic16/pocket-ic`, even when the caller sets
another `POCKET_IC_BIN`.

```sh
set -euo pipefail
repo=/srv/shared/code/icrustmem
cd "$repo"
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
export CARGO_HOME="$repo/ver1/.cargo-home" CARGO_TARGET_DIR="$repo/ver1/target"
export TMPDIR="$repo/ver1/tmp"
source ver1/tools/env.sh
export RUSTUP_TOOLCHAIN="$ICRUSTMEM_TOOLCHAIN"
export CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export POCKET_IC_BIN="$repo/ver1/tmp/pocketic16/pocket-ic"
test "$("$POCKET_IC_BIN" --version)" = 'pocket-ic-server 16.0.0'
mkdir -p research/artifacts/2026-10-17-store-next
out="$(mktemp -d "$repo/research/artifacts/2026-10-17-store-next/final.XXXXXX")"
git rev-parse HEAD > "$out/commit.txt"
python3 ver1/tools/source-manifest.py "$out/source-before.sha256"
bash ver1/tools/check.sh > "$out/check.log" 2>&1
cargo test --offline --locked --target "$ICRUSTMEM_HOST_TARGET" \
  --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml \
  --all-features > "$out/recursive-native.log" 2>&1

# The app runner has a fixed tracked report path. Park and restore its old
# receipt; archive the new report even if the command fails. Neither old
# receipt's contents nor any historical artifact directory is overwritten.
app_report=ver1/tests/apps/report.json
mv "$app_report" "$out/apps-report.before.json"
trap 'test ! -f "$app_report" || mv "$app_report" "$out/apps-report.json"; mv "$out/apps-report.before.json" "$app_report"' EXIT
bash ver1/tools/run-examples.sh > "$out/examples.log" 2>&1
mv "$app_report" "$out/apps-report.json"
mv "$out/apps-report.before.json" "$app_report"
trap - EXIT
cp -a ver1/target/ic-apps "$out/apps-artifacts"

# This script intentionally accepts only 1..4 jobs.
CARGO_BUILD_JOBS=4 bash ver1/tools/run-standalone.sh "$out/standalone" \
  > "$out/standalone.log" 2>&1
export ICRUSTMEM_IC_REPORT="tmp/$(basename "$out")-memory-demo.json"
bash ver1/tools/wasm-retain/smoke.sh > "$out/memory-demo.log" 2>&1
cp "ver1/$ICRUSTMEM_IC_REPORT" "$out/memory-demo-report.json"
cp -a ver1/target/ic "$out/memory-demo-artifacts"

qual=research/experiments/2026-10-17-new-collections/qualification
export RSX_NEW_COLLECTIONS_QUALIFICATION_OUT="$out/new-collections"
bash "$qual/build.sh" > "$out/new-collections-build.log" 2>&1
python3 "$qual/run.py" > "$out/new-collections-run.log" 2>&1
git diff --exit-code -- "$qual/runner/Cargo.lock" \
  "$qual/conversion-canister/Cargo.lock"

lane=research/experiments/2026-10-17-store-next/lifetimes
python3 ver1/tools/build-app.py --manifest-path "$lane/ic-fixture/Cargo.toml" \
  --offline --locked --out-dir "$out/raw-lifetimes" --name raw-lifetimes \
  > "$out/raw-lifetimes-build.log" 2>&1
cargo run --offline --locked --target "$ICRUSTMEM_HOST_TARGET" \
  --manifest-path "$lane/ic-runner/Cargo.toml" -- \
  "$out/raw-lifetimes/raw-lifetimes.wasm" "$out/raw-lifetimes-report.json" \
  > "$out/raw-lifetimes-run.log" 2>&1
python3 ver1/tools/source-manifest.py "$out/source-after.sha256"
cmp "$out/source-before.sha256" "$out/source-after.sha256"
```

Unset encoded flags rather than exporting them empty: `check-wasm-contracts.py`
and `wasm-retain/env.sh` set `RUSTFLAGS`, which Cargo ignores when an inherited
`CARGO_ENCODED_RUSTFLAGS` exists. Standalone clears its own flags internally;
that occurs in a child shell and does not alter the environment above.

The new-collection build regenerates its two lockfiles offline before freezing;
the final `git diff` requires their checked-in versions to remain unchanged.
It freezes SDK, benchmark and fixture sources, audits all twelve compiler input
closures, hashes final artifacts and runner, and verifies them before/after its
ten cases. Its fresh output override avoids historical receipts. `run.py` starts
up to eight workers, so schedule it outside an instruction/performance campaign.

Earlier component runs recorded a shared-target rustdoc E0463. A Cargo command
that reaches that error has failed; do not omit doctests or call executable-test
passes a complete gate. Diagnose the artifact resolution and finish all later
`check.sh` steps if the script exits early. The same doctests previously passed
using the warm `target/codec-contracts` cache without a source change.

## Remaining authoring UX

The earlier trial's large Principal error cascade is already fixed by the SDK's
Store `principal` dependency feature and isolated `check-authoring.py` controls.
`Bindings` already reports private/one-memory/concrete-path requirements;
`MemoryContract` already validates complete boundaries eagerly and diagnoses
generated setter collisions. The contract checker includes invalid and valid
constructor/privacy fixtures. Current schema/examples/Blob docs and compiled
recipes explain constructor argument order, opaque handles, accessor calls,
named service locals, root-local tests and bounded uploads. The parent's new
typed PocketIC guide covers tuple arguments, DTOs, outer rejection versus domain
results and public storage statistics. These findings do not justify another
wrapper, runtime check or token-based type inference.

One concrete remaining collision was the generated `MemoryView::__from_bound`
constructor versus a field with that name. At the parent's request, a separate
small follow-up now emits a field-local rename diagnostic, including raw-identifier
spelling. Its one permanent compile-fail fixture sits beside the existing setter
collision fixture. Focused actual Cargo builds and the existing valid private
child service control are recorded separately in `constructor-diagnostic.md`.
No general constructor API change is proposed. Missing companion handles or a
type alias hiding `Memory` still use ordinary Rust diagnostics; there is no new
reproduction demonstrating that a new static abstraction would improve them.
