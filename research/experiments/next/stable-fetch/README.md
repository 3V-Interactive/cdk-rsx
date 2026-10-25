# Stable access strategy experiments

16 October 2026. Isolated research; no production source changes. Preserve the
app/root composition API while testing substantially different physical access.

## Matched tree fixture

The raw wasm64 fixture uses a three-level fanout-32 search tree, containing
32,768 u64 keys and values in 1,057 fixed nodes. Every variant uses identical
binary search, node bytes and checks of magic, identity, incarnation, length,
node kind and result. It compares 96-byte header plus 528-byte payload reads,
one statically bounded 624-byte extent, an endpoint-local validated-node cache,
and a 4 KiB source-page cache. Node strides are 64 KiB or 640 bytes. Retained
controls borrow the same bytes directly. This is deliberately **not the actual
Map implementation** and omits Store ownership, liveness, allocation, reference
edges and lifecycle costs.

The exact qualified PocketIC 16 server hash is
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
An application subnet uses server defaults; source revision and effective tracker
configuration were not independently recovered. All 216 observations (72 cases,
three trials each) have identical counters between trials and verified contents.
Each case is a new update or query execution with two measured passes. Each
trial uses a fresh installation. Nonzero nodes and scratch are committed during
initialization. Counters include access/search/checks and exclude request/reply,
initialization and final message accounting.

These tables include the first scratch destination touches inside the first
pass. Counts are instructions for the whole pass, not per lookup. Pre-touched
workspace variants are retained in the raw data; their preparation is measured
separately and must not be treated as free. In particular the node-cache warmup
touches its complete 80 KiB reservation, although 32 lookups use approximately
40 KiB.

| Update, stable, 32 lookups | 64 KiB stride: first | Second | 640 B stride: first | Second |
|---|---:|---:|---:|---:|
| Split header/payload | 5,302,545 | 102,545 | 1,142,545 | 102,545 |
| Bounded extent | 499,473 | 4,899,473 | 339,473 | 899,473 |
| Bounded extent + node cache | 264,636 | 59,873 | 344,636 | 59,873 |
| 4 KiB page cache | 1,197,859 | 137,825 | 927,991 | 127,033 |
| Retained direct control | 5,076,017 | 36,017 | 916,017 | 36,017 |

| Query, stable, 32 lookups | 64 KiB stride: first | Second | 640 B stride: first | Second |
|---|---:|---:|---:|---:|
| Split header/payload | 5,222,545 | 102,545 | 1,062,545 | 102,545 |
| Bounded extent | 419,473 | 4,899,473 | 259,473 | 899,473 |
| Bounded extent + node cache | 184,636 | 59,873 | 264,636 | 59,873 |
| 4 KiB page cache | 797,859 | 137,825 | 607,991 | 127,033 |

A single scattered update lookup costs 403,452 with split reads, 163,356 with
one bounded read, or 163,566 with the node cache, including scratch's first
write. Repeating that same lookup costs respectively 3,452, 243,356 and 1,493.
The combined fetch by itself largely **moves source mapping cost to the next
access**; it is not a persistent saving across repeated reads. A node cache
retains the first fetched bytes for the duration of this immutable endpoint and
avoids that reread. For the scattered 32-hit first pass, its measured ratio is
20.04×. This is not a claimed Store or application speedup.

The 4 KiB cache reads 63 pages for the scattered workload and 39 dense pages;
the node cache stores 63 nodes. Larger copied windows add instructions and dirty
scratch regions. The page cache loses to node caching here. Conversely, dense
placement greatly benefits retained direct access (5,076,017 → 916,017 on the
first 32-hit pass) without changing its warm search work. The best access policy
therefore depends on backing and actual metadata/payload placement; counting
syscalls alone is insufficient.

## Safety and integration boundaries

- All physical source windows have static or validated bounds. Stored lengths
  never size a syscall. Node identity and incarnation are checked before use.
- Private node-cache slots are immutable until the endpoint ends. No reference
  escapes a copied scratch window; page-crossing nodes are copied from at most
  two cached 4 KiB pages into a distinct bounded destination.
- This fixture has no mutation. A production cache needs exact invalidation or
  write-through for writes, frees, relocation and incarnation changes, plus a
  hard capacity policy. A reused Store must not silently reuse query writes or
  survive upgrade with invalid cached authority.
- A per-node cache avoids extra page copying but may reread shared source pages
  containing different nodes. A page cache avoids that case at a memory/copy
  cost. Neither result establishes a universal page size or policy.
- Current Store performs other authority reads. A full Store experiment follows
  under `store/`; the raw results cannot predict its savings.

Independent read-only review checked exact source/Wasm/server hashes, every
checksum and cache occupancy, CSV/JSON consistency, allocation/stack separation,
page-straddle bounds and equivalent update/query function exports. Query and
update scratch charges differ, so their rows remain separate.

## Reproduction and evidence

Run `bash research/experiments/next/stable-fetch/run-fixture.sh` from the repository.
The script uses the pinned local compiler and canonical wasm64 flags from
`ver1/.cargo/config.toml`; no final-artifact transformation is needed for this
raw no-std fixture. The recipe rebuilds sources and reruns all cases.

- `canister/src/lib.rs`, `runner/src/main.rs`: complete fixture and runner.
- `artifacts/probe.wasm`, `artifacts/toolchain.txt`: executed binary and compiler.
- `artifacts/results.json`: source/manifest/lock/Wasm/server/runner hashes,
  counter settings, raw rows and verification flags.
- `artifacts/results.csv`, `artifacts/run.log`: inspectable observations and log.
- `artifacts/manifest.json`: additionally binds this recipe and build flags.

## Actual Store follow-up

The [two actual Store cohorts](store/README.md) retain the current rooted Map
canister and algorithm. Coalesced node/value reads plus an immutable Read cache
improve stable 100k single hits by 48.9%, 32-hit batches by 26.6% and misses by
43.9%. Stable 10k batch hits regress 7.0%; retained reads regress 0.3–1.3%.
These actual Store results supersede any extrapolation of the raw 20.04× ratio.
The evidence supports a backing-specific access primitive and denser authority,
not integration of the prototype cache as a universal default.
