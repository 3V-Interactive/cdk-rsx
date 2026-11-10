# Callback and timer lifecycle fixture

The fixture exercises real callbacks, cleanup, physical permit return,
uncertainty and timer cancellation. Build with the canonical
[SDK builder](../../../cdk-rsx/docs/building.md):

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/canisters/rrt-callback-probe/Cargo.toml \
  --package rrt-callback-probe-canister --name probe \
  --out-dir tests/tmp/callback-build --offline --locked
node tests/pocketic/callback-safety.mjs \
  "$PWD/tests/tmp/callback-build/probe" "$PWD/tests/tmp/callback-result" \
  "$POCKET_IC_BIN"
node tests/pocketic/timer-cancellation.mjs \
  "$PWD/tests/tmp/callback-build/probe" "$PWD/tests/tmp/timer-result" \
  "$POCKET_IC_BIN"
```

The runners take an artifact stem, a fresh result directory and the qualified
PocketIC executable. They preserve real physical callbacks and SDK cleanup;
no ingress callback impersonation or runtime replacement is used.
