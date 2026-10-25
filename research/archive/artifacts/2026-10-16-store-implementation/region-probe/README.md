# PocketIC 16 memory-region probe

This isolated wasm64 canister measures memory access on the **same executable**
as the phase-one RSX benchmarks: `pocket-ic-server 16.0.0`, SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
The runner uses an application subnet with server defaults. The source revision
and effective tracker configuration were not independently recovered from that
binary; the charges below are observed behavior of this exact probe.

There are 126 cases, three trials each, with 378 verified update calls. Every
counter and checksum is identical across trials. Each trial has a newly
installed canister. Each case is a separate update message containing two timed
passes. No Store, CDK allocator, Candid codec or collection runs in the canister.

Initialization commits a nonzero `u64` every 4 KiB in 128 retained regions at
16 MiB and in 128 stable regions. Operations access eight bytes. Strides are
zero, 4 KiB and 64 KiB; counts are 1, 2, 4, 8, 16, 32 and 64. Retained accesses
are volatile. Stable calls use one already-touched stack word, so source-region
effects are separated from allocating or first-writing a new scratch region.
Writes restore the same expected values, leaving identical logical data for
later calls. All results are checked, with an additional verification after the
two counters. Timers use `performance_counter(0)` and exclude request handling,
reply encoding, final verification and final message accounting.

## Selected results

Instructions for **64 eight-byte operations per pass**, median of three
identical trials; these are total pass counts, not instructions per operation:

| Backing | Passes | Stride | First pass | Second pass |
|---|---|---:|---:|---:|
| Retained | Read / read | 0 | 82,406 | 2,406 |
| Retained | Read / read | 4 KiB | 322,406 | 2,406 |
| Retained | Read / read | 64 KiB | 5,122,406 | 2,406 |
| Retained | Write / write | 0 | 161,470 | 1,470 |
| Retained | Write / write | 4 KiB | 641,470 | 1,470 |
| Retained | Write / write | 64 KiB | 10,241,470 | 1,470 |
| Retained | Read / write | 64 KiB | 5,122,406 | 5,121,470 |
| Stable | Read / read | 0 | 84,909 | 4,909 |
| Stable | Read / read | 4 KiB | 4,909 | 324,909 |
| Stable | Read / read | 64 KiB | 4,909 | 5,124,909 |
| Stable | Write / write | 64 KiB | 10,244,141 | 4,141 |
| Stable | Read / write | 64 KiB | 4,909 | 10,244,141 |

Let `R = 1 + floor((N - 1) * stride / 65536)`. Across every tested count/stride:

- Retained read/read first minus second is exactly `80,000 * R`.
- Retained and stable write/write first minus second is exactly `160,000 * R`.
- Retained read/write's second pass minus the matched warm write pass is
  exactly `80,000 * R`.
- Stable read/read with nonzero stride has **second minus first** exactly
  `80,000 * R`. The distinct 4-KiB source pages are cheap on their first read;
  the repeat incurs the region cost.

A single stable eight-byte read measures 310 instructions on its first pass
and 80,310 on its second. With stride zero and multiple operations, the first
pass itself contains both first and repeated accesses: do not describe the
whole pass as uniformly cold. The observed asymmetry agrees with the inspected
IC `stable_read_first_access` path, which can read a requested PageMap slice
without mapping the native stable source region; a later read can use the mapped
path. This is not a universal 80,000-instruction fee for `stable_read`.

## Limits and use

The probe qualifies region-access behavior for the pinned binary and conditions;
it does not assign a fraction of an RSX lookup's cost to it. A real Store call
has different source ranges/order, warm metadata, decoding, allocation and
destination writes. In particular, a stable header read followed by a payload
read in the same source page is a reason to test combined bounded reads.
Store's offset-zero payload and header share a 4-KiB page; arena magic and live
bits are on different 4-KiB pages, so their first reads alone are not equivalent
to rereading a source page.
It is not proof that caching entire 64-KiB regions is best: copying, scratch
dirtying, memory pressure and invalidation have costs.

The counter intervals still include ordinary loop, dispatch, assertions and
counter overhead. Infer region costs through matched differences, not by
dividing a complete pass by its number of regions. "First" means first within
this execution; it does not claim cold host caches or physical disk I/O.

## Evidence and reproduction

- [Raw rows](results.csv), [results and settings](results.json).
- [Source/build/artifact hashes](manifest.json), [compiler](toolchain.txt).
- [Canister](canister/src/lib.rs), [runner](runner/src/main.rs), [Wasm](probe.wasm).

The original workspace is `ver1/tmp/region-probe/`. The manifest records exact
build/run commands and Wasm flags. To reconstruct it, copy this archive's
`canister/` and `runner/` directories into that workspace, create its `artifacts/`
and `tmp/` directories, build with the repository's pinned environment, and copy
the built `region_probe_canister.wasm` to `artifacts/probe.wasm` before running.
Use the pinned PocketIC executable; the runner verifies its hash and the installed
module hash. Keep `TMPDIR` and the target directory within the repository.

This is research evidence, not a second production storage implementation.
An independent reviewer checked the canister, runner, recorded hashes,
CSV/JSON agreement and all stated matched-difference equations.
