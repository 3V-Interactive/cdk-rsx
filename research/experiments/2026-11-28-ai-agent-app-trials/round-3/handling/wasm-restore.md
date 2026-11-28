# Fully qualified Wasm predecessor restore

The maintained Ashroot fixture qualifies the restore idiom used in the
[maintenance desk](../xx4-maintenance.md). After generated catalog admission,
its Wasm restore callback compares the retained module tag from
`Store::root_contract()` with `<memory::v1::Memory as ModuleMemory>::CONTRACT`.
It selects the typed predecessor, reopens the shared Hylix/Minima provider,
and delegates the V1 database to the target owner. Verify this branch on Wasm,
which type-checks the predecessor lookup that native descriptor generation omits.
V2 moves unchanged primary storage and reindexes a mixed
Nyxus, Hylix and Minima database. The added age index is on the Nyxus People
table. The Hylix Cars and Locks rows and indexes are also included in the
complete oracle. [Fixture source](../../../../../tests/canisters/ashroot-probe/src/root/mod.rs) ·
[Lifecycle fixture](../../../../../tests/canisters/ashroot-probe/README.md)

## Result

All seven maintained lifecycle check groups passed on PocketIC 16.1.0. They
include an earlier committed population of 32 rows per table, pre-upgrade
relationship checks, a deliberate update trap, V1-to-V2 KEEP with exact
primary and secondary/reverse index oracles, byte-exact stable-image query
purity, repeated same-V2 KEEP, and fresh indexed writes and cascade. The
late-trap V2 companion trapped after conversion and left the V1 executable,
complete snapshot and stable image intact. An undeclared downgrade was
rejected and left the V2 state readable. The runner handled two expected
`CanisterInstallCodeRateLimited` responses by advancing 100 scheduler rounds
each before retrying the exact upgrade.

A separate six-row-per-table check imported and kept the actual V1 generated
TypeScript module throughout another install and upgrade. The V1 binding
seeded, read and wrote V1, and read the same preserved rows and rebuilt age
index in V2. It observed tied age 21 at IDs 1 and 2 in consecutive bounded
pages, resumed at ID 2 from the full key/ID cursor and returned no entries at
page size zero. Through the original binding, a V2 write changed a Hylix Cars
row and changed People ID 2's age from 21 to 42. Readback preserved the Hylix
row and moved that age index entry to the exact last position. The fixture,
SDK and maintained lifecycle runner were used unchanged.

## Exact artifacts

Unified revision `596b948f650616eb6d84cb03a4ed9ec4d0be8386`, SDK Git tree
`5806afa790fd483c89e95bfda4b924c821860b27`, pinned Rust `nightly-2026-10-15`
with commit `7df81381d027710708209f36b98d11b1c88f8d2e` and prepared wasm64.
The pinned PocketIC executable is
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Cargo features | Prepared Wasm SHA-256 |
| --- | --- |
| `mixed` | `599a71467060f94fe9df89fc7b40551838999b472a5a1fd07402566fdfdd7361` |
| `mixed,v2` | `5109ecca399f44f29758cfa377559e90f5a0066a38d401f19f0ef33550b12e2f` |
| `mixed,v2,trap-upgrade` | `d356f914387977b8468a9ca69413244844d81161963ef35cb38644c14421ac83` |

The generated client and descriptor are byte-identical across all three
images. Their SHA-256 values are
`59709807b169f9f93f7a2ea5690462e0d301dec660f92d7680d0863091fb9386` and
`a1c1e031dfcdf4e2ae4b34bdad9b16aa12f3e1d5a239fb80d3fd800db984af77` respectively.
Each build captured 1,837 source paths, including 1,589 in the SDK closure,
and the runner verified 1,857 input and output paths per image. The shared
source receipt SHA-256 is
`f84c6e53f761f275dacce968c334b428e5c4cc288aed3e81657601226b81e1a3`.
The SDK subset digest is
`2c029ab8a5ab2aee183a4a784de7fea1d23380bf23f2fb94bc02101099f911e9`, hashing
records sorted by SDK-relative path as `<sha256> <bytes> <SDK-relative path>\n`.

## Reproduce

The actual build used the pinned source archive under
`tmp/round3-handling/source`, a lane-private Cargo home seeded from round three,
and a lane-private target. The host lifecycle runner and its measurement helpers
were separately extracted from the pinned commit because the build archive did
not include those benchmark-side files. The host used the repository lock's
PocketIC JavaScript package 0.16.1 and ICP SDK core 6.1.0.

```bash
lane="$PWD/tmp/round3-handling/ashroot"
snapshot="$PWD/tmp/round3-handling/source"
images="$(mktemp -d "$lane/artifacts.XXXXXX")"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target"
export TMPDIR="$lane/temp" CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0
source "$snapshot/tools/env.sh"
cargo fetch --locked --offline --manifest-path "$snapshot/tests/Cargo.toml"
cargo fetch --locked --offline --manifest-path "$snapshot/cdk-rsx/Cargo.toml"
for spec in 'v1|mixed' 'v2|mixed,v2' 'v2-trap|mixed,v2,trap-upgrade'; do
  python3 "$snapshot/cdk-rsx/tools/build-app.py" \
    --manifest-path "$snapshot/tests/Cargo.toml" --package ashroot-probe-canister \
    --out-dir "$images/${spec%%|*}" --name probe --features "${spec#*|}" --offline --locked
done
printf '%s\n' "$images" > "$lane/active-artifacts"
env -u RRT_PIC_SERVER_URL bash "$lane/run-host.sh"
```

The local `run-host.sh` runs the maintained `ashroot-lifecycle.mjs` with
`--mixed`, `--mixed-v2`, `--mixed-v2-restore-trap` and `--rows=32` before running
the private `generated-client.mjs`. It creates a fresh directory for each
run. The recorded artifacts are in `artifacts.pWi2rM/`, and the two passing
reports are under `host/tests/tmp/mixed-reindex.20zVsJ/` in that lane.

To run the maintained test directly with the prepared host copy:

```bash
host="$lane/host"
results="$(mktemp -d "$host/tests/tmp/mixed-reindex.XXXXXX")"
CDK_RSX_BENCH_TMPDIR="$lane/pic-work" \
CDK_RSX_WIRE_RUNTIME="$images/v1/probe.wire.runtime.mjs" \
env -u LD_LIBRARY_PATH -u LD_PRELOAD node "$host/tests/pocketic/ashroot-lifecycle.mjs" \
  --source-root="$host" --pocket-ic="$PWD/tmp/pr-benchmark-server-download/pocket-ic" \
  --mixed="$images/v1/probe" --mixed-v2="$images/v2/probe" \
  --mixed-v2-restore-trap="$images/v2-trap/probe" --rows=32 --output="$results/lifecycle"
```
