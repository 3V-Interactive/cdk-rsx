# Stable System API meter probe

This is a diagnostic wasm64 WAT canister, independent of the SDK. It does not
implement module ownership, lifecycle admission or upgrades and must not be used
as an application template. Its eight separately timed operations expose stable
copy costs and heap/stable tracking history without codec or allocator work.

The harness requires the existing pinned PocketIC 16.1 server and owns only its
new instance. It deletes that instance and leaves the server and shared traces
alone. Dependency lookup is explicit so this can run from a sparse worktree.
No Cargo target or workspace member is needed.

```bash
source tools/env.sh
export POCKET_IC_BIN=/absolute/path/to/qualified/pocket-ic
npm ci --ignore-scripts --prefix tests/pocketic
mkdir -p "$PWD/tests/tmp/stable-meter-probe"
wat2wasm --enable-memory64 tests/canisters/stable-meter-probe/probe.wat \
  -o "$PWD/tests/tmp/stable-meter-probe/probe.wasm"
node tests/canisters/stable-meter-probe/run.mjs \
  --artifact="$PWD/tests/tmp/stable-meter-probe/probe.wasm" \
  --output="$PWD/tests/tmp/stable-meter-probe" \
  --dependencies="$PWD/tests/pocketic" \
  --pocket-ic="$POCKET_IC_BIN"
```

Create the ignored output directory before compiling. The harness checks copied
values, growth results, exact three-trial repetition and repeated warm copy
slopes. The checked-in [cost report](../../../research/experiments/2026-10-20-stable-runtime/ic-costs.md)
contains compact results and source pins. All span totals include counter and
dispatch scaffolding, as explained there.
