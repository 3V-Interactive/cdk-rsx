# Normal empty updates with a large live Rust heap

This diagnostic uses literal empty `#[cdk_rsx::update]` methods. The normal
argument decoder, reply encoder and executor run unchanged. A Wasm observer
records the instruction counter immediately after the generated endpoint returns.
Its small observer overhead is included; scheduler-only round accounting is not.

Two wasm64 controls use the same fixture: Rust's default allocator and a
benchmark-only widened copy of the production segregated Arena. The latter has
304 bins and a maximum3GiB arena; it does not change the SDK's14MiB heap profile.
A raw, unmeasured setup method configures the arena before any SDK allocation,
after checking actual linker statics/stack bounds below2MiB. No Store/root,
retained startup transformation or upgrade behavior is involved.

```sh
bench/heap-noop/run.sh
```

The pinned toolchain and PocketIC16 must already be installed as for the other
benchmarks. `CARGO_TARGET_DIR`, `TMPDIR`, `HEAP_NOOP_ARCHIVE`, `POCKET_IC_BIN`,
`HEAP_MIB` (default `1,100,500,2048`), `HEAP_CONTROLS` (`default,arena`) and
`BENCH_TRIALS` (3) can override locations or the focused matrix. Deep worktrees
need a short absolute `TMPDIR` inside the repository for Unix sockets.

Each case starts a fresh actor and measures empty-heap calls. It then reserves a
single Vec and initializes every payload byte in prior committed updates of at
most16MiB. Sentinel queries validate each chunk. The same one-call and32-call
measurements run afterward, each preceded by one untimed empty update. There are
no queries or other canister calls between the32 updates. Counter queries happen
outside the sequence, and committed memory must remain unchanged. Repeated trials
reuse the same live actor without snapshots. Large cases execute sequentially.

The report separates live bytes, Vec capacity, Arena capacity, and Wasm main
memory capacity. Arena capacities are8/128/640/2560MiB for payloads of
1/100/500/2048MiB. Rust's default allocator grows on demand. This contiguous
allocation tests size and liveness; it does not reproduce the allocation history
or fragmentation of a populated map and cannot attribute map-wrapper costs to
heap size alone.
