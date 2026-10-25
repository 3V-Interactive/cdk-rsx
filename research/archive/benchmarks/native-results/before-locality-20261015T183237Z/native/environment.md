# Native benchmark environment

- Started UTC: 2026-10-15T17:39:27Z
- Host: Linux 6.12.63 x86_64
- CPU: model name	: AMD Ryzen Threadripper PRO 3975WX 32-Cores
- Requested profile: release; workspace LTO thin, codegen-units 1
- Actual binary debug assertions: false
- Executable SHA-256: `e5c33e42040a49b49f1e2daa0e77af0b70796fbf584da5be929aa7014527551e  /srv/shared/code/icrustmem/ver1/benchmarks/results/native/icrustmem-bench`
- Instrumentation: CountingMemory<VecMemory>; successful backing reads/writes/growth
- Seed: 0x1c5eed20261015
- Warmups per workload: 1
- Measured fresh-state samples per workload: 5
- Filter: ``
- IC replica: none; these are native diagnostic measurements
- Timing includes byte-operation counters and transaction undo journals
- Setup, verification and stats reporting are outside timed ranges
- Checksums/assertions inside selected loops are included in their timing

```text
rustc 1.91.1 (ed61e7d7e 2025-11-07)
binary: rustc
commit-hash: ed61e7d7e242494fb7057f2657300d9e77bb4fcb
commit-date: 2025-11-07
host: x86_64-unknown-linux-gnu
release: 1.91.1
LLVM version: 21.1.2
```

## Build environment

- RUSTFLAGS: None
- CARGO_ENCODED_RUSTFLAGS: None
- RUSTC: None
- RUSTC_WRAPPER: None
- RUSTC_WORKSPACE_WRAPPER: None
- CARGO_BUILD_TARGET: None
- CARGO_PROFILE_RELEASE_OPT_LEVEL: None
- CARGO_PROFILE_RELEASE_LTO: None
- CARGO_PROFILE_RELEASE_CODEGEN_UNITS: None
