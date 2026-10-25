# Native access diagnostics

The latest accepted production cohort is [accepted-affinity/](accepted-affinity/).
This directory preserves the earlier post-active-slab, pre-affinity measurements
and their original manifests; the discussion below refers to that cohort.

The first candidate is preserved under `pre-active/` because the actual-IC pilot
exposed an allocator list-placement issue. The current `access-final.csv` and
final manifests were refreshed after the active-slab fix froze. See the
[ordered region investigation](../../../2026-10-16-pool-region-diagnostic.md).

`access-baseline.csv` measures the frozen baseline Store with the same
`access_trace.rs` and `counting.rs` harness used for the optimized Store. The
baseline package depends directly on `../baseline/source/ver1/crates/cdk-rsx-store`;
that frozen source tree is not changed. `harness-source.json` records the common
harness source hashes. `access-final.csv` is the earlier post-active optimized run;
`access-comparison.csv` joins all 40 verified baseline/final cases. The manifests
hash the archived native binaries and CSV files. All 50 compiled source/config
inputs matched before and after the final run. Both releases use thin LTO and
one codegen unit, and the baseline's external package versions/checksums match
the frozen workspace lockfile. `access-exploratory.csv` is an interim development
sample, not accepted final performance evidence.

These are logical backing-memory requests and native allocation requests, not
IC instructions, copied byte counts, physical page faults or message latency.
Both retained and stable placements use native `VecMemory`, which can lend its
bytes. Native allocation totals use `System`; they do not model the Wasm runtime
allocator. Allocation byte counts are requested sizes, and reallocation byte
counts are requested new sizes, not live memory or measured bytes copied.

The fixture uses a single root, opaque child memory and ordinary generated
`Bindings` views. Every sample includes one complete `Actor::read` or
`Actor::update` scope. Construction, setup, correctness checks, Store statistics
and CSV formatting are excluded. The Store stays open between samples, so its
location caches are warm while each scope creates its own access caches.

The 40 rows cover both placement choices:

- A 100,000-entry Map, inserted in deterministic shuffled order. Stored key is
  `2 * rank`; value is `3 * rank`. Scans consume 32 or 128 entries starting at
  rank 50,000, or all 100,000 entries starting at rank zero. Entry and key-only
  scans are separate. Cursor creation and payload consumption are included.
- Queue insertion within a chunk and at the first 16-to-17-entry boundary;
  pages contained within one chunk and crossing multiple chunks; pop freeing a
  chunk, pop within a chunk, full draining, and refill of the emptied sequence.
- Log prefix pruning, complete pruning and refill, plus Ring overwrite.

Sequence rows are a documented sequence of operations in one fixture, not
independent restored snapshots. The baseline and optimized builds execute the
same sequence. Queue sums, complete page lengths, empty lengths after draining,
log absolute positions and scan checksums are asserted outside the measured
interval where possible. Counter output is emitted only after the operation
returns successfully.

`allocated_blocks_delta` and `allocated_bytes_delta` are **physical Store
allocation net changes**, so a reusable pool can have zero delta while acquiring
or freeing logical slots. The `before` and `after` columns show its retained
capacity. Pool capacity is not additional to physical allocated bytes. These
rows do not establish bounded retention or eventual reclamation by themselves;
the separate pool statistics and lifecycle tests qualify those properties.

Run from the repository root, using the shared native target:

```sh
source ver1/tools/env.sh
cargo run --release --locked \
  --manifest-path research/artifacts/2026-10-16-store-sessions-pools/diagnostics/baseline-harness/Cargo.toml \
  --bin access_trace_baseline
cargo run --release --locked --manifest-path ver1/Cargo.toml \
  -p cdk-rsx-bench --bin access_trace
```

The baseline executable deliberately has a distinct Cargo binary name; otherwise
two manifests using a shared target could reuse the other's executable path.
`CountingMemory` forwards the backend lending method directly, and its focused
test rejects an accidental fallback through copied `read` requests.

## Observed changes

Selected retained-placement rows below use total backing requests. The CSV also
contains the stable-placement rows and separate retained/stable traffic.

| Case | Metric | Baseline | Optimized |
|---|---|---:|---:|
| Map consume all 100,000 entries | Read requests | 122,418 | 26,898 |
| Map consume all 100,000 entries | Native allocation requests | 5,264 | 786 |
| Map consume all 100,000 entries | Native requested allocation bytes | 11,191,800 | 1,592,760 |
| Map consume all 100,000 keys | Native allocation requests | 4,849 | 370 |
| Queue page across 128 values | Read requests | 142 | 19 |
| Queue push within existing chunk | Reads / writes | 11 / 3 | 11 / 3 |
| Queue pop within existing chunk | Reads / writes | 12 / 2 | 12 / 2 |
| Queue first chunk rollover | Read requests | 43 | 59 |
| Queue first chunk rollover | Written bytes | 1,464 | 1,500 |
| Queue first chunk rollover | Net physical allocated bytes | +1,024 | +4,352 |
| Queue refill 160 after draining | Net physical allocated bytes | +3,584 | 0 |
| Log prune remaining 128 | Written bytes | 2,531 | 448 |

The earlier exploratory rollover wrote 5,452 bytes because it initialized a
whole new pool slab. That finding led to initializing slab metadata and claimed
slots separately, reducing it to 1,516 bytes; separating the active allocation
slab then reduced it to the final 1,500 bytes. Initial pool construction
still requires more reads and physical reserved capacity than the baseline, and
small emptied sequences retain reusable slots. Existing-chunk push/pop traffic
is unchanged. These are explicit remaining tradeoffs, not claimed IC speedups.

The separate exact `region-probe/` trace reproduces the pilot's 10k/100k
single-read and prefix-removal cases. The active-slab fix removes every extra
write region in all eight Deque/Log removal cases. Its 12 single-read ordered
traces are byte-identical before and after that fix, isolating the allocator
mutation correction from the remaining cold-read placement effects.
