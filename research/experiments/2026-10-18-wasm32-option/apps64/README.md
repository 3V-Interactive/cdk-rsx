# Paired wasm64 generated-root application qualification

Passed on PocketIC 16.0.0 with the pinned nightly-2026-10-15 compiler. This is
the wasm64 lifecycle regression counterpart of [the wasm32 run](../apps32/README.md).
Ten freshly built artifacts use the same canister sources and exact same native
host driver as that run. The canonical builder validated the final Wasms and
Candid metadata; source and artifact manifests matched before and after execution.

| App | Successful queries | Successful updates | Expected rejections | V1 Wasm bytes | V2 Wasm bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Quickstart | 15 | 8 | 6 | 839,146 | 839,146 |
| Shop | 38 | 24 | 24 | 1,142,956 | 1,585,134 |
| Workflow | 9 | 24 | 6 | 987,673 | 987,317 |
| World | 99 | 22 | 29 | 1,050,224 | 1,050,224 |

The four rows total 161 queries, 78 updates and 65 expected rejections. They
exclude management/status calls and the additional cross-subnet async campaign.
These are behavior qualification counts, not performance measurements. The
same assertions passed on both targets; this does not establish identical
instruction costs or unchanged throughput.

All four applications passed generated-root changed-binary KEEP upgrades.
Shop converted root, branch inventory and stock memory while adopting unchanged
attachments. World preserved its bounded spatial cursor. Quickstart rejected
REPLACE in the early guard, preserved the old module hash, latest values and
exact stable image, then accepted an insert and removal in the old runtime
before completing KEEP.

The async campaign also passed cross-subnet callbacks, interleaved ingress,
64 callback-trap cleanups with a live 256-KiB future, two deliberate query
growth/mutation discards, update traps after both backings grew, exact stable
image and physical-page recovery, and successful retries. Upgrade with a pending
callback was rejected without losing the old runtime. Stop/drain followed by
generated-root KEEP restored timer registration, retained both arenas and
accepted another real asynchronous call. Six successful growths reached
7,680,000 verified payload bytes per backing after upgrade.

Every artifact has a checked wasm64 profile with a 6-GiB main-memory ceiling.
This bounded application suite does not exercise that ceiling or sparse high
addresses. No SDK, fixture or harness source changed between the successful
wasm32 and wasm64 runs. The separate standalone/recursive campaign and raw
memory-demo campaign were not run here. The previous tracked
`ver1/tests/apps/report.json` was restored after archiving this report.

## Reproduction

Select repository-local Cargo and short temporary directories, then:

```sh
export CDK_RSX_WASM_TARGET=wasm64-unknown-unknown
export POCKET_IC_BIN=/absolute/path/to/pocket-ic-16
bash ver1/tools/wasm-retain/build-apps.sh
source ver1/tools/env.sh
cargo run --locked --offline --release \
  --manifest-path ver1/tests/apps/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET"
```

`receipt.json` binds the source/harness commits, native host driver and PocketIC
binary. `SHA256SUMS` binds all final artifacts and metadata. The exact Wasms are
in the ignored `ver1/target/ic-apps` build directory of the qualification worktree.
