# Independent review of the next Store experiments

16 October 2026. This is a benchmark and interpretation audit, not approval to
ship an experimental runtime. The reviewer and three delegated readers inspected
sources and raw results without changing production code or rerunning builds.
The 314 files in the frozen production `final-manifest.json` matched their hashes
at the start and during consolidated-report review. Only this review document is
owned by this audit.

## Status

| Experiment | Reviewed evidence | Status and limits |
|---|---|---|
| Matched mo:fast | 432 samples; 144 cases; three trials; six Wasm artifacts | Numerical, input-trace, artifact and counter-boundary audit passed. |
| Host lifetime | 216 measurements; 72 host/workload combinations; three trials; six qualification sequences | Numerical and artifact audit passed. Production SDK lease integration remains incomplete. |
| Stable fetch, fixed-tree fixture | 216 observations; 72 cases; three trials | Trial/content/hash checks passed; its custom immutable tree is not production Map. |
| Resource publication / checked-resource access | 504 observations; 168 trial groups; three reports | All 84 comparisons, controls and archived variants passed; original publication Wasm has renamed archival paths. |
| Stable fetch, production Store copy | Two 168-observation cohorts; 56 trial groups each | Counters, all controls, memory, both 323-file source archives and executed Wasm hashes passed. |
| Direct Store | Both authority cohorts: 336 case rows, 5,184 build messages, 24 statistics records | Arithmetic, batch coverage, controls and hashes passed; substantial omitted lifecycle semantics. |
| Typed access | 108 case rows; 120 build messages; 10,017-item population | All 21 table rows, verification/reuse checks and final provenance passed. Typed sequence changes representation and functionality. |

All measured variants are complete, with no remaining numerical blocker. The
[consolidated report](../../archive/benchmarks/reports/bench-2026-10-16-171312.md), including its final
production-Store stable-fetch section, has passed numerical and interpretation
review. Every report link resolves. The frozen production manifest was checked
again after that review: all 314 files are unchanged. Final stable-fetch READMEs
and their 21-entry evidence manifest also passed review. No measured variant or
archival review remains pending; full product qualification remains future work.

## Comparisons that are supported

The fresh [matched mo:fast cohort](matched-mofast/README.md) corrects the earlier
historical comparison. At 100,000 entries, RSX retained endpoint-body costs are
5.4881 times mo:fast for Map construction, 0.5481 times for 32 distinct Map hits,
and 1.5186 times for 64 repetitions of one key. Queue construction/push32/pop32
ratios are 20.0196, 52.6196 and 42.0133 respectively. These are endpoint-interval
ratios, not whole-call ratios or an isolated language ranking.

Independent checks reproduced all 48 body rows, ten inner-loop rows and 18
memory rows from the raw JSON. All 432 samples have three distinct, identical
trials per case. The six memory64 artifacts and recorded source/plugin/runner
hashes match. Build trace hashes were reconstructed independently. All 180 RSX
rows overlapping the frozen production benchmark match its instruction counts
exactly.

The algorithms and physical layouts remain different. Both implementations now
retain actor-rooted collections across messages and use the same server, Map
keys, batching and snapshot restoration. This is substantially better matched
than the old archive, while still measuring complete storage stacks.

The [host-lifetime tables](host-lifetime/artifacts/tables.md) correctly show that
reopening the unchanged Store has a measurable fixed cost. Acquisition-only
savings are not application savings. At 32 operations in one scope, measured
endpoint changes span 15.2% better for retained Cell reads to 1.25% worse for
stable Map replacements. All 36 table comparisons, 216 observations, CSV values
and 80 manifest file hashes were independently checked.

The [stable-fetch fixture](stable-fetch/README.md) supports comparing access
strategies for its identical three-level immutable tree. Its result is not
evidence that one combined read universally removes region charges: the bounded
extent variant shifts substantial cost into the second pass. A node cache
avoids rereading fetched nodes; a 4 KiB cache performs more copying and scratch
touches in this fixture. The reported 20.04-times scattered first-pass ratio is
a fixture ratio, not a Store or application speedup.

The actual rooted Store follow-up retains its existing Map algorithm, contracts,
graph machinery and benchmark endpoints. Both 168-observation cohorts have
identical repeated trials; all 84 controls in each exactly match frozen
production instructions and memory. The final coalescing-plus-cache variant
reduces 100k stable single-hit cost from 615,709 to 314,665 instructions (48.894%),
32-hit cost from 183,991.56 to 135,120.25 per operation (26.562%), and 32-miss
cost from 51,124.13 to 28,689.28 (43.883%). However, 10k stable 32-hit cost rises
from 65,277.59 to 69,858.72 (7.018%); every retained case slightly regresses, up
to 1.304%. All reported memory records match their controls. These mixed results
support targeted stable-access work, not adopting this policy unchanged.

Coalescing alone already reduces 100k stable 32-hit cost by 26.65%, but makes
32-miss cost 11.89% worse. Adding caching halves that miss cost relative to the
coalescing-only variant while making its single-hit result 5.739% worse. The
benefit depends on range reuse and workspace behavior, not simply syscall count.

Both [Direct Store cohorts](direct-store/results.md) preserve the production
Map/Deque algorithms and have identical current-Store controls. At 100,000
entries, the compact authority variant reduces Map/Deque construction cost by
approximately 32%/41%, and first-pass 32-item Map-hit/Deque-get cost by 15%/40%.
Every measured read's first-minus-second count equals 80,000 times the matching
native trace's distinct backing-region count. This is evidence about these
paired fixtures, not a universal physical-fault tariff.

The [typed-access probe](typed-access/README.md) demonstrates a larger scalar
opportunity. Its 1,024-read second pass falls from 897,076 to 7,871 total
instructions; overwrites fall from 1,919,057 to 12,608. Admitting the typed handle
on every operation instead yields 49,427 and 53,517, so the result is not solely
an effect of one long admission. All 108 case rows, construction coverage,
checksums and reuse statistics match. The changed sequence representation must
remain a separate architectural lower bound.

The [resource-session experiments](resource-session/README.md) provide negative
evidence for these particular optimizations. Publication alone changes Map
method-body counts by −0.022% to +0.023%; publication plus active-resource proof
reuse changes Map by −0.101% to +0.176% and Deque by −0.558% to +1.207%. All 252
baseline observations match frozen production counters and memory exactly. The
native publication trace saves one 8-byte Map replacement write (four writes to
three, 512 bytes to 504); it does not produce a meaningful IC improvement here.
This does not isolate proof reuse from publication/namespace changes or refute
a redesigned capability interface.

## Counter and temperature boundaries

- Body, loop/inner, endpoint and absolute-end counters are different intervals.
  None of these experiments measures all billed message work. Reply handling,
  later runtime work and final accounting can occur after the last counter.
- Matched mo:fast excludes Candid decode/encoding and post-endpoint GC. Result
  array and output-record construction can remain inside the measured interval.
  Separate Motoko
  boundary artifacts observe work before the first source-level counter. Their
  absolute entry/end numbers cannot be added to another artifact's deltas.
- Repeating one key 64 times includes the first lookup. It is not a separately
  timed already-warm workload. A fresh message does not prove physical disk
  coldness or an untouched heap: runtime work can touch regions first. Prefer
  “first-access costs inside the measured interval” to “cold region performance.”
- Host lifetime's `inner` interval still includes the Read/Write Store frame.
  Its two passes execute in one update. The cached Store is warm from population
  and preceding calls; descriptor/block caches are fresh within each access
  scope. Workload rows do not restore snapshots, and identical-value writes still
  change revisions. Both host modes follow the same order.
- The stable-fetch fixture's two passes share an endpoint-local immutable cache.
  Pre-touching scratch has a separately measured cost and must not be omitted
  when comparing total work. Updates and queries remain separate rows.
- Direct Store's baseline keeps production Store open but creates a fresh
  Read/Write frame inside each measured pass. Two passes share one update;
  workload cases proceed sequentially, without snapshot restoration. Those
  intervals cannot be divided by the matched mo:fast or ordinary app intervals
  to establish a cross-fixture speedup.

## Semantics that the experiments have not established

Host lifetime's cached path uses an experiment-local `LEASE`, while production
SDK scheduling and upgrade readiness use `STORE_OPEN`. Production integration
must unify that authority. The fixture contains no active async/callback lease
case. Its `query_snapshot` qualification checks repeated read queries and later
access; it is not an explicit query-write rollback test. Upgrade qualification
uses the same binary with keep-memory upgrade, startup rebuilding and a stable
Map write afterward, not a changed-schema upgrade or pending-callback scenario.
The write-trap test checks changed Cells, a Map replacement/insertion and lengths;
the growth trap checks capacities, allocation counters and builder lengths, but
not grown payload bytes. Nested lease rejection is separately tested. There is
no reference-bearing or nested-disposal workload.

Direct Store retains the actual production Map/Deque source but replaces a
combined set of mechanisms: metadata, allocation policy and access-scope path.
Dense metadata and free lists are ordinary transient Rust Vec/scalar state
behind the canister's static fixture state. They survive ordinary calls without
constituting a declared upgrade ABI. Resource retention, retirement, disposal and
reclamation operations reject use. Block generation reuse, ownership and bounds
checks remain, but resource retirement/reuse and root graph lifetimes are absent.
Groups preserve an owner association, not production locality policy. The
experiment verifies full post-build contents, then targeted mutation results and
lengths; it does not rescan every untouched entry after each mutation.

Typed sequence uses 32-slot linked chunks rather than the production Deque's
radix indexing and encoded slot representation. Its result tests that whole
representation, not solely removal of Store validation or codecs. Neither typed
nor direct results establish the complete opaque-module/root/upgrade product.
The typed heap has a fixed owner and capacities, real slot-generation admission
and chunk reuse, but no upgrade or mixed-placement ABI qualification. Its
10,017-element population intentionally frees/reuses a tail chunk even for the
single-item pop/restore case.

Publication occurs at the successful outermost collection operation boundary;
payload writes remain immediate. The final implementation overlays a pending
revision when descriptor cache entries are evicted. Native tests and scalar IC
cohorts validate these variants; they add no IC upgrade, reference-bearing or
rollback qualification. The checked-resource variant combines three small
changes, so its result cannot isolate each one.

The raw stable-fetch fixture omits allocation authority, ownership, retaining
edges and lifecycle. Its cached bytes are immutable within one endpoint. A
production cache needs bounded capacity and correct invalidation for mutation,
free/reuse, retirement, query rollback and upgrades.

The actual Store cache belongs to immutable `Read`, so Rust borrowing excludes
mutation during its lifetime and the cache expires before a later write. It
keeps checked owner/incarnation/liveness and allocation bounds; callbacks see
only validated allocation bytes. `Rc` keeps a borrowed buffer valid through
nested reads and eviction. Cold range coalescing is limited to a 4 KiB prefix;
long ranges retain the ordinary checked path. Bounded-format reads may still
fetch surplus bytes up to the caller's static maximum, clipped to the arena.
The 128 KiB budget counts cached buffer capacity, excluding map/Rc bookkeeping,
ordinary scratch and evicted buffers retained by active nested callbacks. Native
tests exercise wrong/stale identity, malformed lengths, live-bit/order failures,
arena bounds, nested eviction and later mutation. The IC cohorts contain scalar
Map values; they do not add new upgrade or reference-bearing qualification.

## Memory and provenance interpretation

Management-canister Wasm/stable capacity is not live heap, resident memory,
allocation traffic or physical page faults. Native requested-region counts are
not charged IC page accesses. Native region probes can omit transient Vec/table
memory even when they account for every Store backing request.

In host lifetime, `size_of::<Store<Memory>>() == 208` excludes cache heap storage.
Its retained adapter's exposed length is not the whole Wasm capacity. Matching
reported statistics therefore does not prove equal runtime working-set size.
Dense Store's zero allocation-stat fields mean unavailable, not zero allocation.

Host lifetime records and verifies the executed Wasm, server and runner source;
its manifest does not hash the runner executable or all sourced environment
scripts, and lacks an independently archived before/after dependency-check log.
These are provenance limitations, not evidence that the binary differs. Direct
Store final source/artifact hashes match, as do typed access's 16 experiment-file
and 47 dependency hashes. Dense Store's returned zero allocation-stat fields
must not be compared to actual allocation accounting.

The original resource-publication report records `artifacts/rsx-{tier}.wasm`,
which now points to the subsequent combined variant. Its actual executed bytes
are preserved as `artifacts/publication-{tier}.wasm`, matching the original raw
hashes. Both archived source manifests match their raw reports and tar members;
this archival path mapping is required when reproducing the first variant.

Stable-fetch phase1 has the same archival-path issue: its original Wasm lives in
`store/phase1/{retained,stable}.wasm`, and its original manifest/source are
preserved there. Its raw artifact stack label inaccurately mentions a checked
resource proof; the inspected archived source implements bounded coalescing,
without the separate resource-session treatment. Interpret the source and
artifact hashes as authoritative rather than that stale descriptive label.
Both phase1 and final source archives independently match all 323 recorded file
hashes, and their preserved Wasm matches the respective raw reports.

Consolidated-report review verified the selected table numbers and ratio bases.
Two small wording corrections were requested and applied: distinguish Candid
reply encoding from timed output construction, and describe host rollback checks
as the checked Cell/Map values and lengths, rather than every Map entry. Neither
changes the measured result.

Do not multiply speedups from these experiments. They overlap in metadata,
allocation, scratch, host work and region access; combining them changes the
layout and access temperature. Any proposed combined architecture needs its own
measured artifact and restored product semantics.
