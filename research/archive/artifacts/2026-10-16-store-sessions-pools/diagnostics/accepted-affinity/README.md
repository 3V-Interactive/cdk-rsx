# Accepted bounded-affinity native diagnostics

This fresh cohort runs the unchanged 40-row `access_trace` harness against the
accepted production Store after bounded sequence affinity was integrated.
Earlier evidence remains unchanged in the parent directory: `access-baseline.csv`
is the qualified pre-pool baseline and `access-final.csv` is the post-active-slab,
pre-affinity candidate. `comparison.csv` joins all three by placement and case,
requiring identical operation counts and checksums.

These are **native logical backing requests and allocation counters, not IC
instructions, mappings or timings**. Each operation uses the normal rooted Actor
scope. Setup, verification and statistics are outside the measured scope; the
Store remains open between operations. System allocator request bytes are
separate from Store physical allocated bytes. Net physical allocation changes
do not count private slot allocations or reuse.

Representative retained results (stable rows are also recorded):

| Operation | Pre-pool baseline | Post-active slab | Accepted bounded affinity |
|---|---:|---:|---:|
| Map full 100k entries: read requests | 122,418 | 26,898 | 26,898 |
| Map middle 128 entries: read requests | 176 | 54 | 54 |
| Deque page 128: read requests | 142 | 19 | 19 |
| Deque first chunk rollover: read requests | 43 | 59 | 27 |
| Deque first chunk rollover: write requests | 52 | 47 | 20 |
| Deque first chunk rollover: bytes written | 1,464 | 1,500 | 776 |
| Deque first chunk rollover: net physical bytes allocated | 1,024 | 4,352 | 0 |
| Log prune remaining 128: bytes written | 2,531 | 448 | 440 |
| Ring overwrite 32: read requests | 68 | 66 | 62 |

The first rollover now reuses the same pool class for its 256-byte logical index
and 272-byte u64 chunk. Its zero net physical allocation does not mean no slots
were allocated. Existing-chunk push and pop retain their previous request counts.
The map rows are unchanged by sequence affinity. Drain/refill can retain empty
pool capacity; full before/after physical totals are present in every CSV row.

`manifest.json` pins the executable, output, comparison, compiler version and
source manifests. All 50 native compilation inputs are identical before and
after the run; their copies are under `compiled-source/`. The diagnostic source
and CountingMemory source match the original baseline harness hashes, and all
cohorts use the same thin-LTO, one-codegen-unit release profile. `capture.py`
records and checks these facts without changing production.

`bounded-source-equivalence.json` also verifies that all 42 Store and derive Rust
source files are byte-identical to the isolated bounded experiment. Consequently
the separate six-profile evidence in `../affinity-bounded/` applies to this exact
implementation. That evidence exposes a tradeoff: eligible small index/chunk
classes spread directory reads across more 4-KiB pages, while their combined
64-KiB unions stay unchanged in those fixtures. Excluded profiles exactly retain
the compact implementation's ordered ranges and footprint. Actual IC results,
recorded separately, determine the instruction effect; these native counts do
not establish universal performance gains.

The recorded run, from the repository root after sourcing `ver1/tools/env.sh`:

```sh
python3 research/artifacts/2026-10-16-store-sessions-pools/diagnostics/accepted-affinity/capture.py before
cargo run --offline --release --locked --manifest-path ver1/Cargo.toml -p cdk-rsx-bench --bin access_trace
```

The CSV stdout and built executable were archived before `capture.py after`
verified all inputs and generated the joined comparison. Preserve this directory
as evidence; use a new output directory for later implementation changes.
