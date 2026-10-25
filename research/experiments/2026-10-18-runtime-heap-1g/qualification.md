# 1 GiB runtime heap: actual IC qualification

Passed on PocketIC 16 with the selected split-arena allocator. The [runtime receipt](qualification-final/runtime-heap.json), [codec receipt](qualification-final/codec.json) and [provenance summary](qualification-final/qualification.json) describe the executed gates. These are correctness and capacity tests; matched application instruction measurements are in [the performance comparison](bench-split/comparison/comparison.md).

The runtime address span is 1 GiB, including the 32 KiB codec allocator, starting at 2 MiB. Its general allocator has separate regions below and above the fixed 64-byte bootstrap at 16 MiB. Retained data starts at 1,075,838,976 bytes (1026 MiB). Upgrade startup resets only the first 2 MiB; ordinary allocation cannot assume that previously used heap bytes were zeroed.

| Executed case | Result |
|---|---|
| Fully initialized ordinary `Vec` | 100 MiB populated in 25 committed 4 MiB updates; every byte checked |
| Ownership across an await | The 100 MiB buffer stayed owned by its pending future during interleaved allocation, query and trap calls |
| Forced realloc | A live 20 MiB following allocation forced a move from address 16,777,296 to 148,897,872; all 100 MiB preserved, then 20 MiB added in five updates and verified |
| Reclamation | Repeated 20 MiB scratch allocation reused its address; later release made the large allocation reusable |
| Changed-binary KEEP | Retained root values preserved; transient vectors and async counters reset |
| Zeroed allocation after KEEP | A fresh 100 MiB zeroed vector reused exactly 100 MiB of previously dirty payload; all bytes checked zero |
| Largest allocation tested | 900 MiB capacity allocated and freed twice at the same address; only the first and last bytes were initialized and read using volatile accesses |
| New retained layout above 4 GiB | Markers across both absolute and backend-relative 4 GiB boundaries; high marker address 5,370,871,931; trap rollback, KEEP and subsequent root writes/allocator churn passed |
| Small previous image | IC rejected the saved 18,153,472-byte memory because the new module requires at least 1,075,904,512 bytes |
| Grown previous image | Exact archived old canister grew sparsely to 4,311,875,584 bytes, reached the transformed bootstrap guard, and rejected the incompatible geometry with `unreachable` |

Both rejected upgrades preserved the old executable, ordinary root, live heap allocation and physical memory capacity, and allowed fresh writes and allocations. The grown-image case also preserved its high-address markers. Guard-before-reset ordering is established by the transformed startup source; successful rollback by itself would not establish that ordering.

The codec-only suite uses the same fresh V1/V2 artifacts. An actual decoded 4 KiB argument remained in the compact allocator across an await. Twelve pinned arguments forced four compact and eight general allocations; a 64 KiB argument exercised fallback. Interleaved compact and fallback queries discarded their mutations. Trapping while codec selection was active restored ordinary general allocation, and a late trap restored pinned bytes and the retained root. Reallocation outside the codec scope, free/reuse and changed-binary KEEP all passed, with the decoded-argument await repeated after upgrade.

These results distinguish allocation capacity from initialized live bytes and physical Wasm capacity. The populated heap case used a 100 MiB or 120 MiB vector plus its 20 MiB guard and temporary allocations; its initial populated physical main memory was 1,077,215,232 bytes. The 900 MiB and retained high-address cases were sparse. This is not a densely populated 1 GiB heap benchmark or a test of all bytes up to the 6 GiB Wasm ceiling.

## Provenance and reproduction

All 386 shared source-input hashes matched before build, after build and after both runs. All 35 additional artifact, host-runner, archived-control and server hashes matched before and after execution. Three fresh Wasms were installed: async-probe V1/V2 and raw memory-demo V1. The two incompatible controls are exact archived binaries, not rebuilt compatibility implementations. [Old sparse build lineage](qualification-final/old-sparse-lineage/lineage.json) and the [old async manifest](qualification-final/old-async-SHA256SUMS) pin their identities. The [cleanup receipt](qualification-final/cleanup.json) confirms that both owned PocketIC servers exited.

The [runner](../../../ver1/tests/ic/src/bin/runtime_heap.rs) and [fixture](../../../ver1/canisters/async-probe/src/heap.rs) are test-only. From the repository root, source `ver1/tools/env.sh`, build the async V1/V2 artifacts with `ver1/tools/build-app.py`, and prepare `memory-demo-v1.wasm` with the freshly built canonical `cdk-rsx-wasm` tool. Place all three under `ver1/target/ic-apps`, with the matching before/after source manifests and async artifact `SHA256SUMS`. Use the pinned PocketIC server and a short repository-local `TMPDIR`:

```sh
cargo build --manifest-path ver1/tests/ic/Cargo.toml --bin runtime_heap --target x86_64-unknown-linux-gnu --locked
cargo build --manifest-path ver1/tests/apps/Cargo.toml --target x86_64-unknown-linux-gnu --locked
export TMPDIR="$PWD/tmp/p-runtime-heap"
export POCKET_IC_BIN="$PWD/ver1/tmp/pocketic16/pocket-ic"
ver1/target/x86_64-unknown-linux-gnu/debug/runtime_heap \
  ver1/target/ic-apps "$OLD_ASYNC_WASM" "$OLD_MEMORY_DEMO_WASM" result.json
ver1/target/x86_64-unknown-linux-gnu/debug/cdk-rsx-app-tests --codec-only
```

The runner rejects archived controls with unexpected hashes. Binaries are ignored, so reproducing the two historical rejection gates requires those separately retained artifacts. Current-layout positive tests use freshly built source. The [earlier preflight](qualification-preflight-hole/failure.json) is explicitly rejected: it expected the SDK guard for an image that failed the IC minimum-memory check first, and used the superseded permanent-hole allocator candidate. It is not part of the accepted result.
