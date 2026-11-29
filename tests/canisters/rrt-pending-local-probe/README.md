# Pending local-work KEEP probe

This qualification canister opts native RRT into unchanged local work across
KEEP. Its root pins the full definition source/configuration contract; ordinary
applications and definitions retain full-drain policy. Native schemas, the
compiler class and retained anchors remain strictly admitted.

`launch(absolute_ns)` saves a local wait. `launch(u64::MAX)` sends a real native
self-call. Fixture controls can hold its physical handler, trap its reply mapper,
or trap after new-code retained rebinding. These are deliberate test controls.

The `revision2` feature changes only an unrelated public revision method and
reverses transient workflow/inert-driver registration. `bad-definition` changes
terminal behavior under the same graph shape and is rejected by its compiled
source contract before root interpretation. `bad-namespace` deliberately keeps
the same graph/source contracts but binds namespace 2; the runtime's cached
namespace-bound identity rejects it before the controller can arm. Build all four variants with the
canonical SDK builder, then run `tests/pocketic/pending-local-lifecycle.mjs` with
`--runtime-root`, `--output`, `--pocket-ic`, `--v1`, `--v2`, and
`--bad-definition`, and `--bad-namespace` artifact stems. Use the pinned JS modules and shared server
as recorded in the [upgrade review](../../../research/experiments/2026-10-20-store-next/ic-upgrades.md).

## Rehearse the dispatch pause

Use `python3 tools/test.py run --task integration:dispatch-pause` to build
V1 and `revision2` and run the
[dispatch pause rehearsal](../../pocketic/dispatch/pause-lifecycle.mjs).
It installs two canisters so the peer can hold a real physical callback while
the target pauses. It checks controller authorization, queued request bytes,
raw-call and timer admission, manual resume, failed restore, and automatic
resume after a successful Running KEEP.

To replay existing canonical artifacts, pass their original stems.

```sh
node tests/pocketic/dispatch/pause-lifecycle.mjs \
  --pocket-ic="$POCKET_IC_BIN" --v1="$V1_STEM" --v2="$V2_STEM" \
  --output="$RSX_TRIAL/dispatch-result"
```

This is not active definition migration, unresolved remote-work restoration or
cross-compiler qualification. Never use the fixture controls as an application
authoring pattern.
