# Placement simulation results

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

These are synthetic heap-placement measurements, not RSX benchmark results or
complete instruction counts. All page charges use the explicit model
`80,000 × (access64 + dirty64)`. The [model](../simulator-notes.md) and
[workload notes](../workload-notes.md) define the paid costs and omissions.
No production allocator, Rust or PocketIC changes are part of this study.

## Selected metadata experiment

The most useful comparison keeps payload placement fixed and moves allocation
summaries into compact metadata. Every row below uses seed 1 and a cleanup budget
of 32 consecutive jobs from the same canister and due tick. The large case has
100,000 business records over two canisters and a common 128 KiB directory;
the other cases use 64 KiB. Values are **millions of modeled page-charge
instructions**, not total execution instructions.

| Workload | Dense | Shared packed, scattered scans | Shared packed, compact summaries | Compact vs dense | Reserved MiB: dense / packed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Workflow transitions | 156.16 | 79.36 | 79.36 | −49.18% | 0.50 / 0.25 |
| Transport and ACKs | 167.36 | 98.88 | 98.88 | −40.92% | 1.50 / 0.75 |
| Mixed workflow/reducer | 149.36 | 141.60 | 117.44 | −21.37% | 2.50 / 2.00 |
| Uniform reducer, 16,384 records | 47.36 | 74.96 | 50.40 | +6.42% | 5.125 / 5.625 |
| Uniform reducer, 100,000 records | 82.56 | 326.64 | 85.92 | +4.07% | 28.50 / 32.25 |

Raw evidence: [compact.json](compact.json), [compact.csv](compact.csv),
[compact-large.json](compact-large.json), [compact-large.csv](compact-large.csv).

The two packed policies have identical payload-allocation address digests, exact
logical work, trace/final-state digests, geometry, fit-probe counts and reserved
data in all five cases. They both pay updates to the physical backing header;
the compact variant additionally pays summary initialization, reads and writes.
It reserves 16 KiB of summary capacity per canister inside the existing directory,
displacing segment descriptors. This is not free metadata or a changed layout of
application objects.

In the large case compact summaries reduce accessed-region totals from 3,646 to
637 while dirty totals stay 437. The dense baseline has 612 accessed and 420
dirty regions. Compact packing therefore closes most of the scattered-scan gap
but still uses more memory and a slightly larger page footprint than dense
allocation for these reducer accesses. The 512 used backing summaries are summed
across both canisters, each with its own directory and summary bank:
each canister uses 256 rows, or 8 KiB of its 16 KiB bank. The p95/max page charges
are 7.04M/7.12M for compact and 6.96M/7.04M for dense. Compact p95/max in the mixed
case are 0.96M/1.12M versus dense 1.12M/1.44M.

This supports studying compact allocator controls alongside packing, rather
than rejecting packing because a first allocator scans scattered headers.
It does not select one geometry for all collections. The compact policy still
does the same O(n) scan; its CPU cost is not priced as Wasm instructions here.
Future work can test bounded availability lists separately. The current one-heap
model may also co-locate retained-like data and scratch that have separate reset
zones in the actual runtime. A production Store design must preserve that hard
lifecycle separation and include omitted authority/reference machinery.

## Earlier controls and sensitivities

The original matrix has six policies, three core families and seeds 1 and 7.
Those initial controls use one cleanup job per physical cleanup execution.
They remain useful evidence, but must not be mixed with the selected cleanup-32
table as though scheduling were identical.

| Packet | Rows | Purpose |
| --- | ---: | --- |
| [core](core.csv) | 36 | Dense, aligned, collection proxy, role and two packed policies; mixed/uniform/skewed families; two seeds. |
| [adverse](adverse.csv) | 32 | Wrong hints, tiny cohorts, shared reads/writes, size boundaries, deteriorating hints and long/short lifetimes. |
| [offsets](offsets.csv) | 20 | Zero and 16 KiB absolute arena offsets, supplementing the 4 KiB core offset. |
| [large](large.csv) | 4 | Initial 100,000-record comparison with common 128 KiB directory. |
| [no-init](no-init.csv) | 12 | No implicit payload initialization; reserved padding remains untouched in both modes. |
| [workload-sensitivity](workload-sensitivity.csv) | 24 | Workflow-only, transport-only, batching, one-step turns and low/high concurrency. |
| [executions](executions.json) | 3 | Individual measured 4/64 KiB read/access/dirty set counts and categories for the mixed case. |
| [cleanup-batched](cleanup-batched.csv) | 12 | Same three core families, one seed, cleanup budget 32; exact work and due times preserved. |
| [compact](compact.csv), [compact-large](compact-large.csv) | 15 | Selected same-placement compact-summary experiment above. |

Each packet also has a JSON file with complete configurations, source receipts,
all logical counters, trace/final-state digests, per-canister memory, execution
quantiles/phases and the exact command. There are 158 replay rows including three
duplicate rows retained for individual-execution evidence. Packet runtime totals
about 210 seconds on the recorded host; the selected compact study takes about
37 seconds. Runtime includes Python replay and is not application throughput.
All text/JSON/CSV evidence totals only a few MiB; traces are not archived as giant
event files.

Interpretations that survive those controls:

- Alignment alone changes core page charges by −0.34%, −0.53% and −0.05% on the
  mixed, uniform and skewed means. It adds address padding when the arena is
  shifted. The aligned and dense controls agree when their starts already align.
- The collection proxy improves the initial mixed mean by 17.55%, but regresses
  uniform/skewed reducer means by 6.36%/5.95%. It is a small-segment proxy, not a
  reproduction of current Store.
- A mandatory role split regresses those same means by 31.52%, 40.85% and 46.30%,
  and increases reserved memory. Shared small working sets should not be forced
  into a separate 64 KiB region for every role/size-class product.
- Wrong hints make cohort packing 23.49% more expensive than shared packing in
  that mixed trace. Many tiny cohorts make it 15.14% more expensive and double
  reserved capacity from 1.25 to 2.50 MiB. Four hashed cohort buckets bound this
  damage; they do not make the hint useful. The cohort policy also segregates
  cold roles, so the pair does not isolate cohort identity alone.
- The shared-read-only/shared-written pair has identical 64 KiB charges in this
  geometry: the written shared counter already shares a region dirtied by other
  accesses. This is not a claim that shared writes are universally free.
- Removing payload initialization changes boundary-case charges (dense 152.00M
  to 139.20M) but leaves the small-object mixed and uniform cases unchanged. Their
  allocation/header writes already dirty the relevant regions.
- Execution batching is material. Cleanup-32 reduces mixed cleanup executions
  from 256 to 20 and reducer cleanup executions from 384 to 12, without changing
  turn counts, due times, work or final state. Placement recommendations therefore
  use the explicitly matched boundary configuration.

No offline oracle, budget-feedback schedule, automatic moves, omitted logical
effects or hidden per-policy warmup produced these differences. This successful
trace study does not qualify retry/recovery, upgrades, rollback or memory safety
of a production kernel.

## Reproduction and receipts

From the repository root, using Python 3 standard library only:

```sh
python3 -m unittest discover -s research/memory-layout/sim -p 'test_*.py'
python3 research/memory-layout/sim/run.py --scenarios workflow-turns transport-acks mixed-batched reducer-uniform --seeds 1 --policies dense shared-packed shared-compact --set cleanup_batch=32 --out research/memory-layout/results/compact
python3 research/memory-layout/sim/run.py --scenarios reducer-large --seeds 1 --policies dense shared-packed shared-compact --set cleanup_batch=32 --directory-bytes 131072 --out research/memory-layout/results/compact-large
python3 research/memory-layout/sim/run.py --scenarios mixed-batched reducer-uniform reducer-skewed --seeds 1 7 --policies dense aligned collection-proxy role shared-packed cohort-packed --out research/memory-layout/results/core
```

The first-study default core policy list is explicitly the original six; the compact
variant is selected by name. The other packets record their complete argument
lists in their JSON `command` field. Re-running on the current source preserves
the deterministic default trace/work/state/page/memory fields; timestamps,
Python runtimes, source receipts and newly added diagnostic fields can differ
from the earlier source snapshot. Default core trace digests were checked
unchanged after adding optional cleanup batching.

The selected candidate was frozen at model SHA-256
`012d9eba8092afb94c2af53bf63e1194bf01d55374e769033c0c168406636705`,
policy `475db21e94af1265c8b7f102ac9ed2e7623f92e122ab603220610b837b6dd1fd`
and workload `33200bea1f590b90623052924146ed08347bdf2a7c356d754041dd2ac3b35a94`.
Earlier receipts intentionally identify the earlier research source, not a
production release or a compatibility layer. [manifest.json](manifest.json)
hashes the packets and records equivalence/placement checks.

This packet is frozen at commit `6f9876d3`. The manifest's historical
`current_source_sha256` field means the source at that freeze, not the latest
simulator. The [fresh audit](../audit-summary.md) and
[correction packet](../audit-fixes/README.md) add stronger controls and continuous
live-range validation without rewriting these results.

The first-study suite had 40 tests. Independent
[IC](../reviews/ic-model.md), [implementation](../reviews/implementation.md),
[advocate](../reviews/region-argument.md) and
[skeptic](../reviews/region-counterargument.md) reviews record their exact scope and
reproduction. Tests and review cover absolute crossings, resets, write-before-
read, zero ranges, reuse/pinning, disjoint slots, metadata unions, explicit caps,
contiguous-unit fragmentation and paid summary-bank crossings. They are model
validation, not production allocator qualification.
