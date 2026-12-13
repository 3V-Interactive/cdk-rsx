# Allocator choices for an off-chain leanVM proof worker

On this Linux run with eight physical cores, retaining large allocations
in a single glibc arena cut median paired N100 proving time by **35.5% for leanSPHINCS and
33.4% for leanXMSS**. The leanSPHINCS process kept 1.61 GiB resident
after the last request. Use this setting only on a dedicated worker with
enough memory to keep that heap. The command uses the paths below.

```bash
GLIBC_TUNABLES=glibc.malloc.mmap_max=0:glibc.malloc.trim_threshold=4294967295:glibc.malloc.arena_max=1 \
  taskset -c 12-19 "$F" --prover fast --guest "$D/prepare/guest.deflate" --worker 8
```

This changes the reuse of memory by the whole process. Large buffers that
glibc would ordinarily release can serve later proofs without another
round of page faults. The cost is sustained RSS when idle. Multiple workers,
different batch sizes and longer-lived processes can consume more memory
than these fixed-size trials. Recheck the tradeoff under the actual memory
budget and concurrency.

## Controlled comparison

The [driver](../../../../benches/crypto/lean-vm/tuning/allocators.py) sends
the same 100 distinct signed records to each [worker](../../../../benches/crypto/lean-vm/fixture/src/main.rs)
over a local pipe. For each request the worker checks all source signatures,
reconstructs the expected claims, generates a fresh protocol 7 proof at
`log_inv_rate = 2` and runs both the upstream and local native verifiers.
The driver also checks the corpus, claims and proof SHA-256 against the
[leanSPHINCS](../2026-12-13-pq-leanvm/README.md#identities) and
[leanXMSS](../2026-12-13-pq-proof2/README.md#source-and-artifacts)
references. There is no IC step.

Each policy runs once per block in a fresh process for each scheme. The
starting policy rotates each block. Each process runs one first proof and
three warm proofs, with a single prepared guest and eight workers including
the dispatcher. The fixture's `prove_us` times only `aggregate`. It excludes
guest setup, input validation, pipe traffic, final proof serialization
and the two verification passes. Linux process counters cover the whole worker.
Warm minor faults are differences between successive responses. Last RSS
is the resident set after the fourth response. Peak RSS is the largest
`VmHWM` read through that point.

The four blocks generated 128 proofs. First-proof timings and last RSS
use four processes per cell. Warm timings and fault counts use
12 proofs per cell. Values are medians except for the peak column, which
reports the maximum. All 128 matched the reference bytes.

| Scheme | Allocator | First ms | Warm ms | Warm minor faults | Last MiB | Peak MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| leanSPHINCS | glibc | 2618.7 | 2666.8 | 718,136 | 278.4 | 1677.0 |
| leanSPHINCS | glibc-retain | 1932.9 | 2040.1 | 1,940.5 | 1694.7 | 1706.5 |
| leanSPHINCS | glibc-one | 1653.6 | 1257.0 | 34 | 1628.4 | 1635.6 |
| leanSPHINCS | jemalloc-retain | 1654.1 | 1972.1 | 2,110 | 2152.9 | 2159.5 |
| leanXMSS | glibc | 540.0 | 583.2 | 91,079.5 | 226.5 | 490.2 |
| leanXMSS | glibc-retain | 545.7 | 502.0 | 2,846.5 | 505.5 | 513.5 |
| leanXMSS | glibc-one | 406.0 | 358.5 | 63 | 462.6 | 476.9 |
| leanXMSS | jemalloc-retain | 397.7 | 416.9 | 3,175.5 | 560.7 | 567.1 |

`glibc-retain` sets `mmap_max=0` and `trim_threshold=4294967295`.
`glibc-one` adds `arena_max=1`. The unmodified executable also ran with
jemalloc preloaded and `dirty_decay_ms:-1,thp:never`. All three retention
settings reduced faults. Fault counts alone cannot explain their different
timings. Restricting glibc to one arena also reduced the final resident
set compared with letting it choose its arena count.

## Alternating requests

The shared machine's load changed appreciably. Default glibc's warm
leanSPHINCS block medians ranged from 1.86 to 3.05 seconds. To compare
nearby requests, a second run kept two workers alive for each scheme.
Each generated a first proof, then 12 warm pairs ran with alternating
order. Only one process worked on a request at a time. Both processes
kept their own resident memory. Each of the 52 responses underwent the
same checks.

All 24 warm pairs favored the retained single arena. Times and faults are
warm medians. Last RSS follows proof 13. The saving is the median of
`1 - glibc-one time / default time` within each pair. A ratio of the two
column medians answers a different question.

| N100 | Default ms | One arena ms | Paired saving | Minor faults, default → one | Last MiB, default → one |
| --- | ---: | ---: | ---: | ---: | ---: |
| leanSPHINCS | 2581.6 | 1622.3 | 35.5% | 711,756 → 33 | 294.8 → 1648.9 |
| leanXMSS | 489.0 | 306.6 | 33.4% | 94,134 → 50 | 284.0 → 477.1 |

Use the paired result to judge the size of the gain on this host. Neither
run establishes a throughput guarantee or a general choice of allocator.

## Other settings

The [upstream benchmark allocator](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/allocator/src/lib.rs)
requests transparent huge pages on Linux and retains dirty pages. This
host used `madvise` for both transparent huge pages and defragmentation.
An earlier exploratory fixture based on `3f616c6422059e05eef9dd518101f0fe7043ce38`
with the same experimental prover showed long first-proof stalls when
requesting huge pages with either jemalloc or glibc. A concurrent build
made the cause ambiguous. The controlled comparison therefore tests
retention without requesting huge pages.

### Why low-memory mode makes no difference here

The [pinned WHIR implementation](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/experimental_prover/pcs/src/whir.rs)
requests a rebuild above 4 GiB by default or 1 GiB with
`--low-memory` on this target. The execution header starts after the
384-byte deferred claim. Passing its memory log and six row counts through
`verifier::layout::table_log_heights` and `stacked_placements` with
bytecode log 19 gives the following sizes. Round lanes up to a multiple of
eight, then multiply by `2^(stack_log - 6 + 2)` positions and eight bytes.

| N100 | Stack log | Lanes | Padded lanes | Level-0 codeword |
| --- | ---: | ---: | ---: | ---: |
| leanSPHINCS | 25 | 41 | 48 | 768 MiB |
| leanXMSS | 23 | 33 | 40 | 160 MiB |

Both fit under either threshold. A separate low-memory run
also reproduced both reference proofs. Larger populations can cross
the threshold.

## Reproduce

The measured unified source is `8ff99fce7167ff8098f5efff11567a9d29450c3d`,
benchmark tree `6ad606afaa4c581a1be10c0f20ae1778bc00444e`, SDK tree
`403f2c30bf8870655307a093b44fc59f5519ad1b`. No SDK crate is in the
native fixture's normal dependency tree. Upstream leanVM is
`05d8a464e96ee79132fdfc3ca9323ea6b427f76f`, tree
`712b90727f961ee91ad3ad863d6ba1a968a8de03`. Rust
`7df81381d027710708209f36b98d11b1c88f8d2e`, thin LTO, one codegen
unit, panic abort. The host was a Ryzen Threadripper PRO 3975WX, Linux
6.12.119 x86-64, glibc 2.42, Python 3.12.16. CPU IDs 12–19 cover eight
physical cores across two L3 groups. This was a shared host with other
builds running. The affinity mask constrained the worker without reserving
those cores.

| Object | SHA-256 |
| --- | --- |
| Benchmark lock | `480f1f31b446ddb28f037b3b85369d0ece76ff5755ec40d0c08dbdb4344b2dcd` |
| Native fixture | `e0f90fdb8e20dae7473ea364480813d2b80bfcef286feb4fe72ddf6da1945cd9` |
| jemalloc 5.3.1 shared library | `443e97fc0434dba62ac2b3633c9c7920d0293ecc0d9913869d1efd18b3e989c6` |

Follow the [benchmark setup](../../../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
for the pinned compiler, Cargo cache and clean upstream checkout.
Set `UPSTREAM` to that checkout and `JEMALLOC` to an unprefixed
`libjemalloc.so.2`. The latter option may be omitted for glibc alone.
Use CPU IDs for distinct physical cores on the local machine.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/lean-alloc.XXXXXXXX")
export CARGO_TARGET_DIR="$D/target" TMPDIR="$D/temp"
source tools/env.sh
B=benches/crypto/lean-vm
S=benches/crypto/cases/src/lean_sphincs/distinct.bin
bash benches/crypto/cases/src/lean_xmss/generate.sh "$UPSTREAM" distinct 100 > "$D/xmss"
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path "$B/Cargo.toml" \
  --locked --offline --release -p lean-vm-fixture --features fast-prover
F="$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture"
taskset -c 12-19 "$F" --prover fast "$S" "$D/prepare" 8 1
(
  ulimit -v 16777216
  run=(taskset -c 12-19 python3 "$B/tuning/allocators.py" "$F"
       "$D/prepare/guest.deflate" "$S" "$D/xmss")
  "${run[@]}" --jemalloc "$JEMALLOC" > "$D/results.jsonl"
  "${run[@]}" --paired --warm 12 > "$D/paired.jsonl"
)
```

Each JSON line records one process. Its first sample includes all faults
since startup. Subtract successive `minflt` values only within that line.
