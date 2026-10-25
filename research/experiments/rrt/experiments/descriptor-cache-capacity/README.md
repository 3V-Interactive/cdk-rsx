# Fixed descriptor-cache capacity screen

This native raw-Store experiment compares SDK source candidates 16 (`8da9a436`),
32 (`39824f07`) and frozen 64 (`5388e6d2`) slots. It reuses the safe unique-backing
metadata harness in `../write-descriptor-cache`; no application or Wasm is built.
Run `python3 probe.py` only in an exclusively owned checkout whose storage source
is initially the frozen 64-slot source. The producer restores it in `finally`.

Each capacity has separate timing and cfg-instrumented counter binaries. The
counter patch counts checked descriptor hits/misses, actual decodes and saves;
it does not change admission, cache policy or persistence. Builds use the pinned
compiler, both Cargo content-freshness flags, four jobs and an exclusive target.
All dependency source hashes and binary hashes are recorded per variant.

The 216 fresh processes cover read/edit, 1/16/32/64/128/1024 resources, and one or
all resources touched per scope. Each timing profile has three trials, with
rotating capacity order; a fourth separate run records counters and heap calls.
Every process verifies exact metadata/revisions, reopening and budget-one cleanup.
Population, reopening, no-op, verification and reclaim remain outside timing.
The focused collision/owner/revision/lifetime regressions are run separately on
the two changed capacities. Timings and allocated bytes are not IC projections.

The report and indexed raw archive are
[`../../descriptor-cache-capacity-native-2026-10-19.md`](../../descriptor-cache-capacity-native-2026-10-19.md)
and [`../../qualification/descriptor-cache-capacity-native-2026-10-19/receipt.json`](../../qualification/descriptor-cache-capacity-native-2026-10-19/receipt.json).

`boot.py` separately invokes the benchmark's actual generated native root::create
in all three storage features, with cfg-only cache/Write-scope events. It changes
and restores frozen storage source in this exclusively owned tree; there is no
Wasm or native DID extraction. See the
[startup evidence](../../descriptor-cache-startup-2026-10-19.md).

The recorded timing producer is frozen in `f2906e71`. A later formatting cleanup
stores its counter patch with zero context and applies it with `--unidiff-zero`;
all three resulting instrumented storage hashes were checked against the exact
recorded builds. This changes patch packaging, not instrumentation or results.
