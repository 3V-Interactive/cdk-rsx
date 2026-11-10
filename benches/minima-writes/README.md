# Complete Minima write pipelines

This independent wasm64 fixture adds a matched write screen for all 26 current
Minima families. Each row creates temporary owners, generates its inputs,
performs the stated mutations, verifies the complete admitted work and drops
the owners inside the measured endpoint. It asserts that all temporary stable
blocks return to the authority. These rows measure complete lifecycles and do
not isolate the cost of one mutation. The existing round-four core, sketches,
operations and papers fixtures remain the separate persistent-operation controls.

The declarative root attaches one private lab. Its complete development memory
owns the sole Minima Root, one persisted FixedVec marker and two accounting
scalars. The provider binds once and reopens after KEEP. Temporary descriptors,
input vectors and two initialized node workspaces are local to each synchronous
exercise. No collection state crosses an await and no public mutable container,
rollback journal or compatibility format is added.

| Family | Work performed and checked inside each call |
| --- | --- |
| FixedVec | Scalar push/set or extend/set_slice; verify every value; pop all values and check empty |
| SlotArena | Scalar or slice allocation/reuse; set/remove all, verify stale handles and reused generations |
| BitmapSet | Scalar/grouped insert, duplicate insert, exact contains, remove, duplicate remove and exact absence |
| FrozenHashMap | Build unsorted unique entries, verify, build/assign replacement values, verify |
| FrozenHashSet | Build, verify, build/assign replacement, verify all members and exact missing keys |
| FrozenSortedMap | Build unsorted unique entries, verify, build/assign replacement values, verify |
| FrozenPrefixSums | Build and verify each singleton sum, build/assign replacement, verify singleton and total sums |
| BlockedBloomFilter | Scalar insert or from_keys; verify every admitted key has no false negative |
| MinimaHll | Scalar/batch split observations, compatible merge, full scalar reference equality, duplicate idempotency, clear |
| CountMinSketch | Scalar/default-batch weighted additions, compatible merge, every estimate versus full scalar reference and independent host counter matrix |
| BlockedCountingBloom | Scalar/batch inserts, verify members, exact-authorized scalar/batch removals, verify empty filter |
| CuckooFilter | Admit every exact key, verify, exact-authorized removals and verify empty filter |
| FrozenBinaryFuse | Build and replace, verify all members before and after |
| FrozenRibbon | Build and replace assigned bytes, verify all known-key bytes before and after |
| RatelessIBLT | Sorted imports, bounded next/feed/advance to Complete, exact signed two-ID difference |
| MementoFilter | Exact-authorized scalar/grouped inserts/removals, verify all members and empty filter |
| SetSketch | Scalar/batch split observations, merge, full scalar reference equality, duplicate idempotency, clear |
| BreadcrumbFilter | Exact-authorized insert/remove, every positive count, empty fingerprint counts |
| QSketch | Immutable unit-weight scalar/batch observations, merge, scalar reference equality, duplicate idempotency, clear |
| OmniSketch | Unique disjoint append streams, merge_disjoint, exact total and scalar reference query equality, clear |
| DDSketch | Weighted scalar/batch observations, merge, exact count, 17 quantiles versus scalar reference and independent exact weighted ranks within the configured relative error, return actual quantile sum, clear |
| ExaLogLog | Scalar/batch split observations, merge, scalar reference equality, duplicate idempotency, clear |
| FrozenZor | Build/replace including mandatory auxiliary, verify all members before and after |
| AerisFilter | Exact-authorized scalar/grouped insert/remove with complete pre-removal backing; deterministic confirmed false-positive refinement; verify negatives and members |
| ExternalGraphSketch | Path and concentrated star insertions, bounded partial/full-buffer flush, every exact path-prefix crossing edge or every star-leaf edge, exact-authorized deletions/flush and empty samples for all the same cuts |
| FrozenPhobic | Build/replace and complete known-key bijection verification before and after |

Each row uses counts 1/32/256/1,024, warms once, then captures 32 fresh ingress
calls with a fixed independent start series. Batch preparation, sorting,
full scalar reference constructions and all verification remain measured. No
state reset or warm call occurs between those 32 executions. Graph batches are
chunked at its public 256-edge limit and flushes at 128 groups. Rateless work
calls are each bounded at 4,096, its snapshot sets overlap in all but one ID,
and its source/target versions and seed are explicit. Completion traps if any
bounded terminal outcome differs from the exact admitted two-ID difference.

The default matrix contains 156 rows (4,992 measured ingress calls): all 26
families at four counts, with thirteen families also receiving a batch or
concentrated-star alternative. Scalar/grouped write pairs perform equivalent
complete logical work; preparation, provider calls and byte traffic can differ.
The graph star is a separate access pattern. New matrix coverage does not inherit
measurements from the earlier 144-row fixture.

Sketch configurations are explicit: HLL P12; SetSketch M128; unit-weight QSketch
M128; ExaLogLog P8; Omni A1/R2/W8/B32; DDSketch accuracy 0.01 and interval
1–4,096. These choices do not qualify different geometries. Cuckoo uses 1,024
buckets to admit the entire input; bounded Full and relocation-stress rows remain
in the existing operations control. Filter deletion is authorized by the exact
input set, never by a positive response. Approximate estimates remain
approximate; merge/reference equality is an algebraic consistency check.

Reports preserve complete instructions, separate body Counter0, observed heap
page counters and accessed/dirty 64 KiB heap regions, cycles, per-call work and live
owner reservations. PHOBIC can encode a one-key placement with zero seed bytes
and zero stable blocks; its complete bijection still must hold. Reservations are observed before retirement, not a claim
about internal allocation peaks. They exclude retained metadata, physical block
zero and free stable high-water capacity. Heap trace regions are not a stable
page trace. The host window includes transport and oracle checking, and is not
guest execution latency. No no-op or page-fee subtraction is used.

One ingress can have discarded DTS attempts before its committed reply. The
host requires exactly 32 committed logical calls and complete memory details
for those commits. It attributes every discarded attempt's instruction and
recorded page counter to its original logical call, and reports discarded
instructions/counters and attempt counts separately. Accessed/dirty region
statistics cover committed attempts; unavailable discarded ranges remain null
and are counted explicitly. An unknown attempt state, uncommitted call, missing
committed memory detail or incomplete instruction total fails the capture.

`replies.ndjson` saves each response and its exact input before oracle checks
or trace parsing can fail; `warmups.ndjson` records the separate warm responses.
These host writes are included in the diagnostic host-window elapsed time.

Each row labels its work-counter unit; zero means uncollected for other families.
Frozen set/filter/PHOBIC replacements use a disjoint odd-key input. Public
replace APIs also prove old owner retirement and a changed collection identity;
exact-set replacement verifies old members are absent. Approximate filters do
not assert old-key absence. Actual HLL, Set/Q/Exa estimates, the complete
Count-Min estimate sum and DDS quantile sum are returned for matched output
comparison. Same-implementation reference equality alone does not qualify
independent statistical accuracy.

Run with the pinned environment and canonical builder:

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path benches/minima-writes/Cargo.toml \
  --out-dir /absolute/new/normal --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path benches/minima-writes/Cargo.toml \
  --out-dir /absolute/new/reject --features reject-contract --offline --locked
node benches/minima-writes/run.mjs --artifact /absolute/new/normal \
  --reject-artifact /absolute/new/reject --out /absolute/new/results \
  --pocket-ic /absolute/qualified/pocket-ic
```

Compile normal and rejected artifacts with the same compiler/profile/remapping
class. Install/upgrade uses the verified raw prepared bytes and checks the
installed hash. The runner verifies stable marker trap rollback, same-Wasm KEEP,
rejected-contract rollback, final state restoration and a fresh stable write
after KEEP. Omitting the rejected artifact records NOT_RUN. It uses the existing
typed Wire client, canonical artifact verifier and owned PocketIC session and
measurement tools. It preserves failed/partial captures and closes its owned
server on every exit.

Native and host checks do not establish IC instruction or lifecycle behavior:

```sh
cargo test --manifest-path benches/minima-writes/Cargo.toml --offline --locked -j12
node --check benches/minima-writes/run.mjs
node --test benches/minima-writes/oracles.test.mjs
node --test benches/minima-writes/executions.test.mjs
node benches/minima-writes/run.mjs --self-test
node benches/minima-writes/compare.mjs /before/result.json /after/result.json /new/comparison.json
```

`--counts 1,32` or `--families FixedVec,SlotArena` selects an explicit partial
screen and records only those rows. `--modes 0,1 --families SlotArena`
adds a separate matched slice-allocation cohort without changing the default
156-row matrix. Both paths preserve input-to-handle order and perform the same
set/remove/stale-handle checks. The old scalar guest accepts this mode flag and
ignores it, allowing a matched pre-API control. Unmeasured paths in this new fixture include
alternative custom-scratch policies, Count-Min forced dense/sparse variants,
frozen SortedMap from_sorted, malformed/exhausted builders, saturation/overflow,
additional hash seeds and precisions, arbitrary graph cuts and interrupted
Rateless/graph progress across KEEP. The ordinary Breadcrumb geometry does not
reach primary overflow/promotion; the Aeris fixture does not admit duplicate
stored identities. Their existing control and library tests
remain separate evidence; this fixture does not inherit or replace them.
