# Compact compile-selected values — 2026-10-19

This is an isolated candidate, not an adopted or finally composed runtime.
Matched Four8 throughput is reported below; broader claims remain unqualified.
`67a13bc8` plus backing-offset proof fix `8f88568c` replaces the unreleased
`ValueSlot<T, N>` API with one `ValueSlot<T>` policy. The baseline is selected
`2ef15ee4`, with the same executable SDK/Reactor/Takt runtime as selected `30620aa9` before
join-result pooling. No TinyVec, descriptor-internals, writer-gap or result-pool
candidate is included.

Concrete derived retained slots select an exact initialized byte buffer up to
384 bytes; larger values select a Cell handle. Generic and handwritten Retained
implementations retain the conservative 384-byte default. Scalar slots select
their exact width. Ordinary application derives and workflow authoring stay the
same; the library alone enables associated type defaults. There are no generic
const expression bounds on consumers and no runtime representation tag.

The buffer is sealed, initialized and explicitly represented; compile-time checks
cover the selected extent and the existing full allocation maximum. Reads and
writes use unaligned Retained operations. Ownership traversal, multiplicities and
fallback Cell admission follow the selected representation. Physical ABI2 covers
actual buffer width/alignment, policy, inline-versus-Cell choice and selected
child graph. ABI1 has no reader or converter. The shared policy intentionally
changes errors above the previous 64-byte threshold to inline storage when they
fit 384 bytes.

## Native mechanism and limits

The existing engine fixtures ran five ABBA cycles: 40 fresh processes, 140 rows,
ten samples per arm in seven groups. Inputs, successful work, results and bounded
cleanup assertions are unchanged. The matched binaries build in 62.526/60.360 seconds (control/candidate), and the
40-process run takes 3.431 seconds. The final candidate binaries rebuilt after
`repr(transparent)` have exactly the same SHA256 hashes as the measured binaries.
These are native elapsed-time medians, including cleanup, not IC instruction or
throughput measurements.

| Engine case | Work plus cleanup change |
| --- | ---: |
| Scalar, ordinary | −13.61% |
| Scalar, Local | −14.01% |
| 304-byte owning value, ordinary | −0.38% |
| 304-byte owning value, Local | −1.20% |
| Parallel 304-byte owning value | −1.69% |
| Generic fallback, ordinary | +0.44% |
| Generic fallback, Local | **+2.09%** |

The scalar fixture's retained allocation falls 359,936→261,632 bytes and pooled
reserve 131,072→32,768 bytes. The owning-medium and generic-fallback allocation
counters are unchanged; compacting a head does not necessarily change its slab
capacity. The generic fallback regression remains part of the selection evidence.
The parallel CSV row is headerless; the initial host parser omitted it. Replaying
the preserved raw rows corrected the summary without executing another workload.

Native gates pass: Store 310, Collections 539, Takt 61, Store documentation 33,
Collections documentation 15, and all 101 public positive/negative build-contract
checks. The old descriptor-page fixture failure was already reproduced on the
selected baseline; test-only `f0016e3b` fixes its bounded-cache assumption and is
included as `09821d0f`, without changing production caching.

## SDK and actual persisted-layout gates

The populated SDK screen compares selected `30620aa9` with three fresh canonical builds,
fresh native `root::candid()`, prepared Wasm and unchanged-body observers. All 96
rows / 288 intervals / 2,568 calls match exactly in whole/no-op instructions,
cycles, actions, outcomes, inspections and reported memory. Build stages total
20.855 seconds; the measured run takes 18.647 seconds. The independent IC audit
checks all 355 frozen sources, 31 benchmark pins and 18 canonical completion hashes.
This screen protects the shared SDK; its applications do not instantiate the new
compact ValueSlot representation.

Seven small canonical lifecycle artifacts take 52.814 seconds wall time to build
(51.822 seconds summed artifact stages). Two separate
minimal roots isolate the physical ABI changes:

- A real persisted `Cell<ValueSlot<u64>>` changes 384→8 bytes.
- A real persisted medium error changes 64-byte Cell-backed storage to 112-byte
  inline storage; its visited owning-edge count changes 1→0.

Both old ABI1 roots reject ABI2 with `SchemaMismatch` before interpretation.
The failed KEEP preserves the old module, exact state and memory size, and the
old executable accepts another write. These two checks run in 1.234 seconds.
There is no legacy decoder or migration in the new product.

The existing owning lifecycle gate passes ten checks in 5.152 seconds: 4/2→2/1
owning multiplicities, last-reference movement, scalar replacement, a trap after
scope publication with state/memory rollback, two changed-binary ABI2 KEEP
upgrades and post-upgrade writes, nested incompatible-contract rejection, stale
copies, reuse, and three 32-payload cleanup batches of exactly 160 budget-one units.
It also reads real custom and generic conservative 384-byte slots throughout its
snapshots. Independent IC review verifies 336+335 source pins, 42 canonical completion
hashes and both host harnesses without rerunning the gate. The independent source
review found no remaining blocker after the
transparent-buffer proof fix; execution and source review remain distinct.

## Fourcans selection gate

The isolated short screen preserves all 1,920 workflows, 59,400 visits, 18,000
deliveries, 2,760 blocks and zero tails. Complete returning-entry instructions fall
87,191,704,015→86,102,861,568 (−1.24879%); ordinary cycle charge falls 1.06505%.
Feed-plus-drain rounds stay 18 and p50/p95/maximum latency stay 6,000/7,200/9,600ms.
Physical batches rise 465→470 and returning entries 3,205→3,218. Independent review
checks 567 source pins, six canonical completion hashes, both packaged modules,
four raw results and callback/Counter0 closure. Fresh native DID equals selected `30620aa9`.
Canonical build wall time is 152.711 seconds; ordinary/observer run wall times are
14.506/14.764 seconds. Original function bodies and memory/table/data/imports are
preserved by the qualified observer; complete-entry totals include its small cost.

The ordinary module is 19,612 bytes larger. Aggregate logical Wasm memory growth
is 106,954,752→108,003,328 bytes (+1 MiB on one of eight canisters); initial Wasm
lengths are equal. These status measurements report allocator high-water lengths,
not live retained payload or physical residency. There is no Four memory-win or
short throughput-win claim.

The exact source-derived C layout of the actual workflow types explains the
capacity thresholds. Its arithmetic reproduces all existing compiled native head
widths; it does not invoke a new compiler or read private IC types. All workflow
schemas match selected `30620aa9` byte-for-byte; all Error native slots are 4 bytes. The
selected ValueSlot buffers have alignment 1, versus old 384/64-byte, alignment 8
buffers. NativeMap slots still align to 8 for their other fields.

| Workflows | Progress native bytes | Node old→new | Execution old→new | Per-slab Node / Execution capacity old→new |
| --- | ---: | ---: | ---: | --- |
| Local, sequence, scheduled, child |264|1632→1264|968→728|2/4→3/5|
| Parallel, relay |304|1632→1384|968→808|2/4→2/4|
| Fanout |320|1632→1432|968→840|2/4→2/4|

Each private slab has 3,968 usable bytes and an element stride rounded to 8, at
least 64. Only the 264-byte group crosses both head-pool capacity thresholds;
smaller copies and smaller result Cells may still matter in other groups. The
whole-application counters, rather than this geometry alone, decide selection.
`experiments/compact-values/four-layout.py` records field/source hashes and the
calibration.

The full8 pair preserves all 19,200 workflows, 594,000 visits, 180,000 deliveries,
27,600 blocks and zero tails. Complete-entry instructions fall
956,011,275,696→937,871,721,699 (−1.89742%); ordinary cycle charge falls 1.68639%.
Both placements finish in 181 feed-plus-drain rounds versus 187 (108.6 versus
112.2 simulated seconds, +3.315% throughput). p50/p95/maximum latency improves
97.2/106.2/108.6→92.4/102.6/105.0 seconds. Batches increase 3,477→3,542 and
returning entries 28,488→28,552. Ordinary and observer placement/latency are equal
within each arm. Independent full8 review verifies all 567 source pins, raw and
canonical artifact hashes, exact work and callback/Counter0 closure. The two fresh
PIC runs overlap; their 173.244/173.000 second
host wall times are recorded separately from the reused canonical build and are
not a sequential speed comparison.

The full8 logical Wasm memory growth is 667,942,912→673,185,792 bytes (+5 MiB);
stable sizes are unchanged. This negative remains alongside the instruction and
virtual-throughput gain. Native slab arithmetic does not establish an application
memory improvement. The candidate is worth final composition evaluation, but no
isolated full16 or Chat is run and no adoption/composed-runtime claim is made.

Raw receipts, canonical artifacts and copied binaries remain outside the checkout
under `/srv/shared/code/icrustmem/rrt/tmp/perf-round4/compact-values-{native,sdk-app,lifecycle,fourcans-canonical}`.
The compact [receipt and replay evidence](qualification/compact-values-2026-10-19/receipt.json)
pin these results, source guards, canonical completion records and independent
audits without duplicating old control binaries.

## Active consumer migration

The inventory scans all 4,618 tracked Rust files and finds 92 single-policy uses
in 14 files, with no old threshold argument. Active consumers changed in Takt's
engine/memory/migration types, Store's inline tests, two Collections tests,
NativeMap's lifecycle canister, and the ValueSlot/descriptor-cache lifecycle
fixtures. No application example or other buildable canister retains the removed
API. The separate old-ABI control and archived fixed-buffer snapshots are frozen
negative evidence, not compatibility code in the candidate.

The retained guide and current qualification summaries now describe the one
policy and explicit ABI change; dated fixed-buffer reports are labeled historical.
The descriptor-cache fixture's stale lock is refreshed to the already selected
local const-SHA package, with every other package unchanged and locked offline
metadata checked. This fixture/docs-only follow-up changes no executed runtime
or guarded canonical input.
