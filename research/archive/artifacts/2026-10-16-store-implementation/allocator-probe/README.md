# Isolated IC transient-allocator probe

Measured 16 October 2026 with the pinned compiler and PocketIC 16.0.0. These are
actual Wasm64 `performance_counter(0)` instructions, with three deterministic
trials and independently checked expected payload checksums. Both implementations
run in the same artifact over the same 14-MiB arena, initialized before timing.

The frozen old address-sorted allocator is diagnostic source in this artifact;
it is not a production fallback. Phase one is the initial segregated allocator.
Final is the segregated allocator with the free end extent outside bins and
unchanged predecessor tags preserved. The final `canister/src/current.rs` matches
the production `transient.rs` hash recorded in `settings.json`.

| Workload | Payload bytes | Old | Phase one | Final | Final / phase-one change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Immediate pair | 8 | 265.02 | 833.02 | 274.02 | -67.1% |
| Immediate pair | 16 | 265.02 | 833.02 | 274.02 | -67.1% |
| Immediate pair | 32 | 265.02 | 833.02 | 274.02 | -67.1% |
| Immediate pair | 64 | 265.02 | 833.02 | 274.02 | -67.1% |
| Immediate pair | 512 | 265.02 | 833.02 | 274.02 | -67.1% |
| Immediate pair | 2040 | 265.02 | 854.02 | 285.02 | -66.6% |
| Mixed 128 live | 16 | 494.14 | 744.45 | 544.18 | -26.9% |
| Mixed 128 live | 64 | 494.14 | 744.90 | 544.63 | -26.9% |
| Mixed 128 live | 512 | 498.31 | 749.51 | 549.24 | -26.7% |
| Resize sequence | 8 | 1,013.42 | 1,170.16 | 802.66 | -31.4% |
| Resize sequence | 64 | 4,537.92 | 4,631.66 | 4,264.16 | -7.9% |
| Resize sequence | 512 | 32,733.92 | 32,337.66 | 31,970.16 | -1.1% |
| 512 guarded holes | 2040 | 41,746.22 | 864.22 | 357.22 | -58.7% |

Units are instructions per allocation/free pair, except the resize sequence,
which divides by its four resize steps. Initial allocation, final free and
payload verification are included and amortized in that resize figure. These
are isolated allocator workloads, not attribution of whole-Map cost. The raw
CSV retains complete counters, operation counts and checksums.

- Immediate pair: 10,000 allocate/write/read/free iterations per query.
- Mixed 128 live: 100 rounds of 128 varying-sized allocations, alternating frees,
  replacement allocations and reverse release. Each round contains 192 pairs.
- Resize sequence: 100 rounds, growing base size to 2x/4x/8x and shrinking to 2x.
  Payload filling and full preserved-prefix verification are inside the counter;
  this deliberately limits claims about allocator-only realloc speed.
- Guarded holes: setup outside timing allocates 1,024 sixteen-byte blocks and
  frees alternate blocks, leaving 512 undersized holes between live guards.
  The counter covers 1,000 larger allocation/free pairs. Guard payloads are
  checked after timing. This adversarial case exposes the old linear scans; it
  does not describe typical Map heap fragmentation.

The first segregated implementation made low-fragmentation churn substantially
more expensive. Keeping the end extent outside bins removes most of that cost.
The final immediate pair remains about 3.4% above old for payloads through 512
bytes; the mixed pattern remains about 10% above old. The fragmented case is
about 117x cheaper than old. No claim of universal speedup follows from these
microbenchmarks; application benchmarks must determine the practical effect.

## Reproduction

Use the repository's pinned `ver1/tools/wasm-retain/env.sh`, keeping targets and
temporary files inside the repository. Build `canister/Cargo.toml` with
`--release --target wasm64-unknown-unknown -Zbuild-std=core,compiler_builtins`.
The canister is a standalone raw benchmark with no Store/CDK access and no
upgrade contract; install it directly, without the retained-profile transform.
Set `ALLOCATOR_PROBE_WASM` to the built artifact when running the native
`runner/Cargo.toml` binary and set `POCKET_IC_BIN` to PocketIC 16.0.0.

For phase one, use the identical harness and wrapper with `phase-one/transient.rs`
as `canister/src/current.rs` in an isolated scratch copy. The archived
`phase-one/probe.wasm` and `final/probe.wasm` are the exact measured artifacts.
The old counter matches exactly across those two builds. `settings.json` records
compiler/linker flags, source ancestry and server/runner hashes; `sha256.txt`
records all archived files. Runtime initialization occurs outside the counter;
method argument decoding and reply construction are also outside it.
