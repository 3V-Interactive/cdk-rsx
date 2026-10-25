# Actual Store: bounded stable fetch and immutable read caching

16 October 2026. Isolated copies of the current Store, CDK, root-based Map
canisters and benchmark harness. **No production source changes; do not integrate
this prototype as-is.** The Map algorithm, persisted layout, ownership graph,
allocation and mutation paths remain the current implementation.

The actual Store gains are much smaller than the raw tree fixture. The final
variant improves stable 100k single hits by 48.9%, 32-hit batches by 26.6% and
miss batches by 43.9%. It **regresses stable 10k 32-hit batches by 7.0%**, and
retained reads by 0.3–1.3%. Mutation/build changes are within +0.01–0.10%; this is
not a mutation optimization or a complete route to mo:fast parity.

## Treatments

The baseline is the exact frozen final production Wasm from the earlier Store
optimization cohort. The first variant changes only immutable stable bounded
node reads: fetch the 96-byte allocation header and caller-bounded payload
window together, then apply all existing arena geometry, live-bit, incarnation,
resource-owner, header and allocation-size checks before exposing bytes.

A static caller maximum and the validated arena end bound the private fetch to
at most 1 MiB. It may fetch bytes beyond the allocation into private scratch;
only the validated allocation length reaches the callback. Thus the contract
changes from checking stored size before scratch growth to bounding scratch by
compiled/caller facts and checking stored size before exposure. This is an
intentional experiment, not an assertion that arbitrary overreading is free.

The final variant additionally:

- Coalesces a cold checked header and known value range when the resulting
  prefix is at most 4 KiB. Larger offsets retain the ordinary checked header plus
  selected-range path, so an eight-byte tail read cannot fetch an entire MiB.
- Retains validated stable node/range bytes for one immutable `Read` scope.
  Full resource and block incarnation form the key. No mutation or await can
  overlap that scope; no Write or cross-message payload cache is introduced.
- Uses `Rc<Vec<u8>>` to keep an active callback's slice alive during nested cache
  eviction. The cache holds at most 128 entries and 128 KiB of buffer capacity;
  a single entry above 16 KiB is not cached. These limits exclude map/Rc
  overhead, ordinary scratch and buffers kept alive by active callbacks after
  eviction; they are **not a total live-memory bound**.
- Removes the first variant's extra retained descriptor lookup. The larger Read
  structure and additional branches still leave small retained regressions.

Cached prefixes that cannot satisfy a later request fall back to checked access.
The prototype deliberately retains existing block/descriptor authority caches;
it does not replace them with an unchecked pointer path.

## Matched actual IC results

Both cohorts have 168 observations: four implementations (two frozen controls,
two treatment backends), two populations, seven workload shapes, three trials.
All rows pass content verification; each construction verifies every entry.
Every point operation restores the same populated snapshot. All 84 baseline
observations in each cohort match the earlier frozen production measurements.
The server is PocketIC 16 with SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`,
using an application subnet and server defaults.

These are median **body instructions per operation**. A `× 32` row divides one
32-operation message by 32. Body counters include root/Store scope entry and
exit, while excluding Candid request/reply and final IC message charges. They
are not complete-call instruction costs. All three trial counters agree.

| Population | Backing | Workload | Frozen baseline | Coalesced nodes | Final combined | Final change |
|---:|---|---|---:|---:|---:|---:|
| 10,000 | retained | lookup-hit × 1 | 274,979.0 | 277,975.0 | 276,973.0 | +0.73% |
| 10,000 | retained | lookup-hit × 32 | 59,315.2 | 61,176.9 | 60,088.7 | +1.30% |
| 10,000 | retained | lookup-miss × 32 | 34,476.7 | 35,829.2 | 34,739.0 | +0.76% |
| 10,000 | stable | lookup-hit × 1 | 360,694.0 | 282,408.0 | 294,222.0 | -18.43% |
| 10,000 | stable | lookup-hit × 32 | 65,277.6 | 67,304.4 | 69,858.7 | +7.02% |
| 10,000 | stable | lookup-miss × 32 | 40,191.7 | 43,978.6 | 23,792.4 | -40.80% |
| 100,000 | retained | lookup-hit × 1 | 769,959.0 | 773,648.0 | 772,281.0 | +0.30% |
| 100,000 | retained | lookup-hit × 32 | 176,859.7 | 179,382.3 | 177,929.1 | +0.60% |
| 100,000 | retained | lookup-miss × 32 | 54,478.4 | 56,265.2 | 54,810.0 | +0.61% |
| 100,000 | stable | lookup-hit × 1 | 615,709.0 | 297,587.0 | 314,665.0 | -48.89% |
| 100,000 | stable | lookup-hit × 32 | 183,991.6 | 134,963.4 | 135,120.2 | -26.56% |
| 100,000 | stable | lookup-miss × 32 | 51,124.1 | 57,203.1 | 28,689.3 | -43.88% |

The plain coalescing variant is slightly better on single hits than the final
cache, while the cache fixes its miss regressions. This is evidence against
selecting a universal eager cache purely from the raw fixture. Avoiding duplicate
source access is useful, but cache construction, copied capacity, directory
lookups, value slabs and metadata placement still matter. All paired persistent
allocation counters and reported Wasm/stable capacity metrics are identical;
these metrics do not measure transient peak allocation or copied bytes.

## Validation and remaining limits

Four focused native tests verify cold stable bounds/ownership/liveness/header
checks, arena-end clipping, nested immutable lending, cache eviction, cache
capacity accounting and expiration before a later write. Seventeen Map tests
and seven tree-access tests pass. The stable trace assertion was updated to
observe bounded `Memory::read` calls rather than require the old `with_bytes`
copying hook. Existing tests named “before payload copy” prove rejection and
bounds here; those names do not establish that no private bounded bytes were
fetched before validation.

The separate `../range-test` regression proves that an eight-byte read near the
end of a 1 MiB allocation keeps each backing request at most 224 bytes. It would
fail the uncapped prefix implementation. Its log is
`../artifacts/range-test.log`.

Independent read-only review found no missing authority check, aliasing or
cache-lifetime blocker. It identified the prefix expansion hazard and the
cached/uncached bounds-error difference; both were corrected before the final
recorded cohort. No upgrade/rollback qualification was repeated for this isolated
read-only experiment. This is research evidence, not a newly qualified release.

Recommended direction: preserve the backed-specific bounded-fetch primitive and
one-scope immutable capability, but redesign dense authority and block identity
so a node can be accessed without rereading scattered allocation metadata. A
compiled small extent or size class would bound a first fetch without copying an
arbitrary maximum. Treat caching as an explicit policy to benchmark against
cold/single, warm/batch and range-heavy workloads. Keep retained direct access
independent of stable-copy machinery. The current eager cache and conservative
node overread should not simply become a mandatory layer for every collection.

## Exact evidence and reproduction

- `phase1/results.json`, `phase1/retained.wasm`, `phase1/stable.wasm`,
  `phase1/source-manifest.json`, `phase1/source.tar.gz`: the first variant.
- `final/results.json`, `final/retained.wasm`, `final/stable.wasm`,
  `final/source-manifest.json`, `final/source.tar.gz`: the final variant.
- Each source archive reconstructs all 323 source/build inputs byte-for-byte
  against its manifest. Archive entries use paths relative to this `store/`.
- `bench/artifacts/baseline-{retained,stable}.wasm` are the unchanged controls,
  matching earlier `bench/results/store-final-map-after.json` artifact hashes.
- `final/{native-test,native-map-test,build,run}.log` record successful checks.
- `manifest.json` binds these artifacts, source archives and extra range test.

**Historical raw-label caveat:** phase1 raw labels `rsx-proof-*` and stack text
“checked resource proof plus bounded coalesced node reads” were inherited from
the reused runner. No resource-proof/publication implementation was present.
The archived phase1 source is authoritative; its treatment is bounded node
coalescing only. Raw JSON is preserved unchanged. Its originally recorded
`artifacts/rsx-*.wasm` paths refer to the phase1 binaries now archived explicitly
under `phase1/`, not the current files at those mutable build paths.

To rerun the final variant:

```bash
bash research/experiments/next/stable-fetch/store/build.sh
python3 research/experiments/next/stable-fetch/store/fingerprint.py
BENCH_SIZES=10000,100000 BENCH_TRIALS=3 \
  BENCH_OUT=results/cached.json \
  TMPDIR=/srv/shared/code/icrustmem/research/experiments/next/stable-fetch/store/tmp \
  research/experiments/next/stable-fetch/store/target/x86_64-unknown-linux-gnu/release/cdk-rsx-map-bench-runner
```

Builds use the repository's pinned local toolchain and canonical wasm64 profile,
then the existing `cdk-rsx-wasm prepare`/Candid validation tool. The source
fingerprint is checked by the runner before and after execution. The raw runner
records the exact server, compiler, source and executed Wasm hashes.
