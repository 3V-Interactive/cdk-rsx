# Audit fixes and missing-baseline evidence

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

This packet follows the frozen research study at commit
`6f9876d3dd69a6a2bfd9851bca7dfde91cc9b6f9`. It changes only the Python research
model, tests and documentation. The original `results/` raw files and manifest
are unchanged. No Rust, production allocator or PocketIC work is included.

## Assurance and accounting corrections

The [physical audit](../reviews/physical-audit.md) exposed a real validation gap:
the old end-only overlap check accepted an injected duplicate slot when both
objects were freed before replay ended. The correction rejects that second
allocation before either subsequent payload write or free. It uses an independent
64 KiB-binned interval index, outer reservation/segment-containment indexes and
per-segment live-slot checks. It never sorts the whole population on each operation.
These are unmetered **host checks**, not additional modeled kernel metadata.

Free-link storage is now visible. Active free slots in nonempty segments retain
an assumed eight-byte `u64` next link inside a 16-byte reusable header. For the
audit's 200 allocations followed by 199 frees, the model now reports 199 records,
1,592 link bytes and 3,184 resident header bytes. These overlap 50,944 reusable
slot-capacity bytes; they add no reservation and are not permanently lost space.
The resident metadata total includes controls, live headers and those active
free headers. Empty ordinary segments' stale slot headers are separate; released
packed units have no surviving owned slot-header record.

The suite now has **46 tests**. Six additions cover transient overlap rejection,
cross-segment corruption, free consistency, crossing/reuse in the interval index,
free-link residency and exact registration of the audited baseline. The old
successful-trace/final-state equivalence claim does not retroactively establish
continuous disjointness for the frozen source.

## Official globally shared small segments

`shared-segmented` is the exact class tested by the independent
[experiment audit](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/audit-experiment/run_probes.py): shared affinity, 4/16/64 KiB
size-class segments, eight-byte alignment, ordinary allocation/free controls and
empty-segment reuse, with no explicit 64 KiB backing or compact-summary layer.
Its geometry matches `collection-proxy` while removing collection partitioning.
The old dense baseline used 64 KiB segments, so it did not isolate the value of
the extra backing mechanism from the value of small shared segments.

All rows below use the same traffic, seed 1 and cleanup budget 32. Large-map rows
use a common 128 KiB directory; other rows use 64 KiB. Values are millions of
**modeled heap page-charge instructions**, not complete execution instructions.

| Workload | Dense | Shared small segments | Compact 64 KiB backing |
| --- | ---: | ---: | ---: |
| Workflow transitions | 156.16 | 79.36 | 79.36 |
| Transport/ACKs | 167.36 | 101.92 | 98.88 |
| Mixed workflow/reducer | 149.36 | 114.08 | 117.44 |
| Uniform reducer, 16,384 records | 47.36 | 47.84 | 50.40 |
| Uniform reducer, 100,000 records | 82.56 | 84.56 | 85.92 |

Raw evidence: [selected.json](selected.json), [selected.csv](selected.csv),
[large.json](large.json), [large.csv](large.csv).

Shared small segments reserve fewer bytes than the explicit compact-backed
candidate in all five cases. They match its workflow charge, trade a small
transport regression for smaller reserved space, and improve mixed/reducer
charges. This control therefore weakens a claim that the extra 64 KiB backing
layer caused the earlier gains. It supports testing simple small shared segments
and compact controls first. One seed is not a universal ranking; the independent
experiment audit contains the additional seed/offset/geometry sensitivities.

These remain synthetic working sets. Several real B+tree maps, full Store and
engine metadata, retained/transient separation, recovery and the user's aggregate
2–4 GiB heap target are unqualified. The current model's capacity limits and
explicit per-record host representation cannot establish that target; see
[simulator-notes.md](../simulator-notes.md#scale-beyond-this-experiment).

## Reproduction and preservation checks

```sh
python3 -m unittest discover -s research/memory-layout/sim -p 'test_*.py'
python3 research/memory-layout/sim/run.py --scenarios workflow-turns transport-acks mixed-batched reducer-uniform --seeds 1 --policies dense shared-segmented shared-compact --set cleanup_batch=32 --out research/memory-layout/audit-fixes/selected
python3 research/memory-layout/sim/run.py --scenarios reducer-large --seeds 1 --policies dense shared-segmented shared-compact --set cleanup_batch=32 --directory-bytes 131072 --out research/memory-layout/audit-fixes/large
python3 research/memory-layout/audit-fixes/verify.py
```

[verification.json](verification.json) checks all historical measurement fields
for ten carried controls and all relevant fields for five independent audited
baseline cases. Trace/work/final-state/address digests, page sets, charges,
physical metadata accesses, existing memory metrics and execution phases match.
New host-assurance and free-link fields are additional diagnostics. The checker
hashes the four new raw files and the unchanged frozen study manifest.

The verifier also loads the frozen model directly from Git for three alternating
host-timing samples of the mixed compact case. Median Python replay rises from
about 1.026 to 1.123 seconds, **9.4%** on this host. This small timing check measures
host validation/reporting overhead; it is neither an IC runtime overhead nor a
statistical performance qualification. All old logical and physical measurement
fields remain identical in that comparison.

Input receipts are embedded in every new JSON packet. Frozen fix source hashes:
model `f6a8cec5680c581f704dc0ac18e2f23a9f337bc881eeacf795fd2fbbb5b4a442`,
policies `47893c8f5023f351637a2ef3b9bc24044a7011d9a3279c3951dedbb14a396f9f`.
The 15 selected replays take about 38 seconds; no historical matrix was rerun.
