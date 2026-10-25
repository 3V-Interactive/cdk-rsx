# Independent review of the four new collections

This review covers the separately developed HashMap, HashSet, RadixMap and
BloomFilter. They are absent from the [optimization-only composition](../../archive/artifacts/2026-10-17-round2/combined/composition.json).
Source approval permits integration and qualification; it does not establish
compilation, IC behavior or measured performance.

**Final decision: ACCEPT.** Source, native/build checks, all 25 actual IC
qualification artifacts and the complete expanded benchmark pass independent
review. This accepts the implementations and measured absolute baseline; it
does not establish a performance win over different workloads or prior harnesses.
The 38-file integration and 74-file benchmark patch were independently reconstructed
in memory against commit `3c6aacb62e2199a9c9277ce7dd85db4db698b943`.
Every reconstructed file matches the canonical file and its author manifest.
The 331-input existing-qualification snapshot matches both live files and its
archive; all 411 benchmark inputs match, including 215 shared source entries.
The regenerated benchmark lockfile adds only the four local canister packages
and their Candid dependencies; external packages are unchanged. The accepted
RTree optimization remains byte-identical to the base.
The [initial composition](../../archive/artifacts/2026-10-17-new-collections/composition.json)
and [final host followup](../../archive/artifacts/2026-10-17-new-collections/composition-final.json)
identify the exact inputs. The final benchmark freeze differs only in three
reviewed host oracle files: unordered clear now verifies every surviving key and
value outside the timed operation. All 411 final hashes match, and the 331-input
production freeze is unchanged. The dedicated qualification-fixture correction
has its own reviewed freeze, described below.
The benchmark author subsequently refreshed proposal paths already referenced
by the initial composition. [Input lineage](../../archive/artifacts/2026-10-17-new-collections/input-lineage.json)
preserves exact initial and final bytes under immutable artifact paths. All seven
snapshot hashes and both unchanged composition records were independently
verified; no source or artifact guard was affected.
The [corrected composition](../../archive/artifacts/2026-10-17-new-collections/composition-corrected.json)
then updates seven benchmark inputs: six host/test files replace the oversized
survivor response with exhaustive 512-key queries and one feature-only fixture
fixes Blob chunking. Verification checks every original key, exactly 32 missing
keys, unchanged surviving values and final cardinality. Timed requests remain
unchanged. All 411 corrected live hashes, immutable patches and this explicit
successor chain match; all 331 production inputs remain unchanged.

The authoring boundary stays shared: independent collections use the same public
Store interface as built-ins. Root ownership, per-occurrence references, changing
resource revisions, initialized private ranges and IC rollback remain required.
Compiled shape and codec facts should not become repeated runtime checks.

## Reviewed source checkpoints

| Input | SHA-256 | Status |
| --- | --- | --- |
| [HashMap/HashSet core](../2026-10-17-new-collections/hash/src/hash_map.rs) | `36032634a80d97ee709066d819fc360acc5d3f76a057642df313d430d1671cf2` | Source pass |
| [Raw hash tests](../2026-10-17-new-collections/hash/tests/hash_map.rs) | `483cb462a85e27ba702f95b86a65510231d6dff4a776e6f3d7af87afcce7fe48` | Native pass |
| [Bloom core](../2026-10-17-new-collections/bloom/src/bloom.rs) | `8ad7e4b556f49ea95e11be5f4462b20c65e575e38d00838556289d1b5401f4d8` | Source pass |
| [Scoped Bloom view](../2026-10-17-new-collections/bloom/src/binding/bloom.rs) | `2d92137af497217a4f724da67b7e142b0f42dd3bdfea002feec4cc037a8fc605` | Source pass |
| [Raw Bloom tests](../2026-10-17-new-collections/bloom/tests/bloom.rs) | `22a10a5a5d67eb2a57eef6d3670aea717f85eb0402183c15b3170e508aa9098e` | Native pass |
| [Radix core](../2026-10-17-new-collections/radix/src/radix.rs) | `4ab3e6d9be7bf55110ea8f1388fdd83713f45da9ead7696828c9f09e95b65751` | Source pass |
| [Scoped Radix view](../2026-10-17-new-collections/radix/src/binding/radix.rs) | `17b93afdd9845e6e772bcd08d09079ee63a4b0bce16d6c01d79eb17909a91df9` | Source pass |
| [Raw Radix tests](../2026-10-17-new-collections/radix/tests/radix.rs) | `5d7b9cab1b5eba0f68ee71f62eab038e8a8d33815d74a375a23c54ecea43ff50` | Native pass |

Four-view/shared integration source also passes review at
[patch](../2026-10-17-new-collections/integration/integration.patch)
`c94a76fe3da50000a52133ff8cf9be256df4ab222b5179cbdea57310df6ae0b1`
and manifest `49482b9d9485ee81b3ce233c0fd2367ccc8cf0eebcb49a38a5b0154c3ac5b05b`.
All 21 overlay hashes match. Query compile-fail fixtures require `MutAccess`
for writes; shared projections use `CollectionAccess`. The opaque-child example
moves ownership from HashMap to Radix inside one root scope and keeps root code
limited to attachments and service wiring. This patch is baseline-relative:
integration must preserve the selected optimization changes when applying its
narrow Store alignment hunks.

Hash replacement retains new references before releasing the previous value.
Equal-key replacement preserves the stored representative; HashSet duplicate
insertion does not pin an incoming reference-bearing key or perform a write.
The fixed-key read window follows the exact encoded-width writer contract.
Scoped callbacks and input advancement occur outside Store borrows, and iterators
return owned values with revision checks and fused completion/error behavior.
Tests cover exact-hash collision chains, long common hash prefixes, reference
ownership and small-to-large allocation replacement at chain head, middle and
tail, with reopening and stale cursors in both placements.
In-place value capacity reuse retains the same ownership ordering; a variable
reference-vector regression exercises ledger relocation and multiplicities
`[a,b]` → `[a]` → `[b,b]` → `[]`, checking exact references/content after reopening.
Logical-key `cursor_after` reconstructs traversal from current admitted state
instead of persisting private addresses.

The final seven-file Hash API followup
`279b68c22f23f962557701a04b6abb0813d25aaa762d3802020c210c2e25f62a`
also passed review. `insert` reports insertion without decoding an old value;
`swap` and `upsert` decode it once when needed. The captured vacant position
remains valid under exclusive Store access, preserving collision links, the
stored key and reference ordering. Scoped methods follow the established
Map/Set naming and return types without forwarding lookups or longer borrows.

Exact-hash collision lookup, replacement and removal can take linear time in
the collision chain; correctness does not depend on good hash distribution.
Trie splitting bounds directory depth and distinct groups, not arbitrary value
or reference work. Clear budgets count removed entries, not instructions.
`StableHash` explicitly requires equivalent keys to hash identically and pins
its algorithm contract in the schema. A runtime equality scan is not a remedy
for an invalid trait implementation.

Bloom private links originate in admitted, initialized directory nodes. Integer
bounds establish the bit-address and radix limits without extra count checks.
Clear publishes a new epoch and zero set-bit count atomically; it does not walk
or free all allocated blocks. Reusing a stale-epoch block zeros its complete bit
payload before publishing new bits. Epoch overflow traps instead of wrapping.
`set_bits` is not an item count, and insertion's changed-bits result is not exact
novelty. Reviewed tests use disjoint keys for observed false-positive counts
across distributions/load factors, while separately asserting no false negatives.
Broad statistical test bounds are not an API accuracy guarantee.

Radix review identified and resolved a shared author-contract gap: tagged private
slot addresses need a public eight-byte alignment guarantee. The integration
patch exports the existing alignment constant and proves allocator geometry at
compile time; it adds no collection privilege or runtime check. Review also
requested static validation on the fixed/object encoding path and an outer
mutation boundary around multi-entry clear. Those fixes are present in the
reviewed final source. `clear(budget)` removes a bounded number of first entries,
dropping each traversal before mutation; it is neither constant-time detach nor
an instruction budget. Static shape/codec validation reaches construction,
opening, all codec paths and fixed/object encoding. Scoped tests cover immutable
queries, alias invalidation/error fusion, unrelated writes during iteration and
key-only traversal without value decoding. Final assembled identity and native/IC
qualification passed.

## Executed qualification

The final canonical [native summary](../../archive/artifacts/2026-10-17-new-collections/existing-qualification/native-summary.json)
passes independent log/hash reconciliation: 692 all-feature, four Shop V1,
141 Store without defaults and 253 Collections without defaults executions,
totaling 1,090 across overlapping configurations. There are no failures and
three existing ignored documentation cases. This supersedes the narrower
isolated discovery checks for compiled-source coverage. Static and actual IC
checks for the existing thirteen artifacts also pass, as recorded below.

The existing [actual IC qualification](../../archive/artifacts/2026-10-17-new-collections/existing-qualification/qualification.md)
passes independent audit: 331 live/archive source inputs, 320 matching build
guards, 51 live/archive artifacts including thirteen Wasms, and exact runner,
PocketIC and report hashes. Both runners exited successfully; owned servers
stopped and temporary directories were removed. All 83 recorded artifact,
evidence and executable entries reconcile with the published provenance.
Typed and nested conversion, saved contract rejection, query discard, checked-out
Store and live-frame traps, async cleanup and SDK cached-host growth/retry pass
on this integrated source. The actor conversion used 4,103,701,840 instructions
over three observed rounds; late failure restored 1,327,616 retained bytes,
1,376,256 stable bytes and the old binary exactly. This is installation time
slicing, not time slicing of ordinary updates. Store-open samples were
241,463–241,568 instructions; the same-geometry nested lookup used 1,038,418
with and without 8,192 pending retirements. These are the probe's stated counter
intervals, not whole-call performance claims.

The isolated [IC qualification](../2026-10-17-new-collections/qualification/source-ready.json)
passes source review at manifest
`0c16e3f619f006dda6adc49548d1fcf6c994fb708571d0f7539567ccf07d2801`;
all 23 owned files match. The prior fixture build failed because native code
referenced an endpoint body removed by the query macro. The reviewed correction
extracts the same revision value into a shared constant; reversing its two-file
delta exactly reconstructs the prior approved source. The failed receipt and
source remain preserved, and the retry has a separate freeze.
Twelve feature-matched Wasms cover ten isolated cases:
the eight original placement/boundary cases plus distinct Hash/Radix V1/V2
conversion fixtures. The runner verifies installed artifacts, source/compiler
closures, wasm64/placement, stable-image equality, logical values, capacities and
retry after query discard/traps. Cleanup identifies owned processes and private
ports. The completed retry below supplies execution evidence for the final
merged runner/protocol overlay.

The first complete dedicated execution built all twelve artifacts but failed
the two HashMap boundary cases: their fixture configured 64-byte BlobBuilder
chunks then appended 128 bytes at once. The other eight cases, including both
distinct-version conversions, passed with verified output/provenance and all ten
owned-process cleanups. The failed run is preserved. The reviewed correction
`2018c78857f35acf8344f61cb1a6a138403a020bf010b4d86e1db42fcf8a1b8a`
uses two 64-byte appends, keeping the intended 128-byte shared-reference test. This
is a fixture failure, not evidence of a Store defect.

The corrected [dedicated execution](../../archive/artifacts/2026-10-17-new-collections/qualification-retry2/execution.json)
passes independent audit for all twelve Wasms and ten cases. Its execution hash
is `c6e246e6fc15dc671dcb50b290d6e769584c28a117f4cbf7aa427051381d9684`.
The audit verifies 432 frozen sources, 435 archived members including three
declared supporting files, 62 artifacts, twelve compiler closures/wasm64
profiles, and all ten reaped drivers, stopped owned servers and removed temporary
directories. Each case agrees with the final runner, PocketIC, source and artifact
identities. The two HashMap boundary probes now return `[4080,17,128,1]` as
expected. Query discard, intentional trap, successful retry, exact stable images,
capacities, Store state and same-artifact KEEP pass for all eight collection
placement cases. Retained memory is checked through logical contents and capacity
here, not a complete retained-image comparison; that separate rollback coverage
comes from the existing suite. No Store, Collections or SDK source changed between the failed
retry and this completed run; only the two HashMap qualification Wasms changed.

The conversion fixtures change recursive root/child contracts and eight-byte
values to sixteen-byte values through the public rebuild helpers. The Radix
fixture saves a full 4,096-byte cursor through generic Frame; destination
placement is checked after conversion and V2 reopening. Both actual conversion
cases pass, including exact V1/V2 value vectors, new fields and mutation before
same-V2 reopening. These checks remain separate from native one-item paused recovery
and the existing IC suite's late-failure rollback checks. A second same-V2
upgrade is labeled reopening, not another schema conversion.

Additional HashMap/RadixMap rebuild adapters and the shared continuation fix pass
source review at [patch](../2026-10-17-new-collections/integration/upgrades.patch)
`8425a535a32d12d99f0fe06ee31b5fd4fb8eb8d170fe30bf98b1f6d97e43f1e8`
and seven-file manifest
`cd413da7824b76e980b045b665e57df72fcfce7590e5d857ab77bbbc83100652`.
The initial draft exposed a real mismatch: default Radix keys exceeded Store's
512-byte rebuild-cursor cap. The shared fix sizes each frame as
`56 + 2 * Cursor::MAX_SIZE` from compiled adapter facts, with static overflow
and allocation-limit checks. Allocation, read, save, replay and completion use
that same bound; no capacity field, discovery or legacy reader is added.
Zero/odd window tests and default/max-key nested conversions cover both cursor
buffers. One-item steps with reopening now actually suspend nested collection
work, addressing the original test's missing active-continuation coverage.
Hash logical-key resumption reconstructs links under current admission, but a
long exact-hash collision chain can make a whole rebuild quadratic; entry budgets
are not instruction limits. Dedicated Hash/Radix actual conversion receipts and
the complete corrected new-family campaign pass.

The shared frame-layout change was qualified by rerunning the existing root and
nested-conversion IC fixtures on final source and by the two new distinct-version
conversion cases. The four collection probes' same-artifact KEEP checks alone
would not establish conversion behavior. Their temporary deep/collision/epoch
boundary resources are not represented as upgrade-persisted edge shapes.

## Expanded benchmark — PASS

The [full report](../../archive/benchmarks/reports/bench-2026-10-17-022339.md) and
[raw gzip](../../archive/benchmarks/results/2026-10-17-022339/merged/api.json.gz)
pass independent numeric/provenance review. The raw SHA-256 is
`5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1`.
All 2,940 cases, 8,820 samples, 78 cohorts and 31,902 measured messages are
present, with three exact repeated body/inner and memory trials. Twenty-six
ordinary Wasms match the corrected 411-source freeze, 193 compiler inputs and
recorded runner/PocketIC identities. Ordinary artifacts contain no qualification
exports or qualification-module compiler dependencies. All 78 worker shard
identities and cleanup receipts pass; no cohort was discarded. Cleanup removed
only 78 verified plaintext duplicates totaling 121,017,625 bytes, preserving
the compressed shards and canonical archive.

Independent reconstruction matches every instruction summary, 1,590 population
memory rows, 118,680 operation-memory rows, 177,696 canonical per-trial memory
rows and 59,232 canonical memory-summary rows. No metric is dropped or zero-filled.
The rendered full report matches all 2,940 instruction rows and 2,940 memory
rows, all 26 artifact sizes/hashes and all 38 local links. The concise summary's
26 instruction rows and 26 population rows also match the audited CSVs.
The final [concise summary](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md), SHA-256
`1fb50d7d67f9213a50687e9128dd1d0afa8674848a218858d9b444e8322f55c5`,
passes its final 22-link and ten-input-hash audit, including the accepted decision
record. Final live checks still match all 331 application and 411 benchmark
inputs. There are no remaining source, correctness, numeric or provenance
blockers to commit.

Bloom entries remain null at every recorded boundary. Its 4,096 absent probes
produce 12, 15 and 26 positives at configured capacities 100, 10,000 and 100,000,
respectively, in both placements and all three trials. These observed rates of
approximately 0.293%, 0.366% and 0.635% characterize this workload, not a universal
false-positive bound. Committed/net memory remains distinct from allocation
traffic and an intra-call peak, neither of which is measured here.

The expanded benchmark preserves
the existing nine-family controls and distinguishes four new baseline measurements
from matched optimization comparisons. Full-function coverage, instruction
intervals, memory snapshots and output oracles remain required; no speedup can
be claimed against an absent earlier implementation.

The expanded runner/protocol has a distinct identity, including optional entry
counts for approximate membership. Its thirteen-family run is a new baseline
with absolute tables. The preceding nine-family optimization comparison remains
intact under its original harness identity; report generation must not silently
relax that equality check. Comparisons between collections inside the expanded
run require matching operation semantics and fixtures.

The [expanded reporter](../2026-10-17-new-collections/reporting/README.md)
passes independent source review at `report-suite.py`
`ec117f6f6210d489b4e63fbd6a9f4ab0118407459c94e46a000b80b26f006f8f`
and validator `7d34e301c8cdc0b03f66fd363601abd65a64b1afd27803252bd1b7297e01e43f`.
An initial draft's old-family percentage comparison was removed before approval.
The accepted reporter emits absolute measurements for all thirteen families,
uses `014045` only as historical lineage, and retains strict source, artifact,
compiler, shard, catalog and cleanup checks. Missing entry counts and memory
metrics stay unavailable rather than becoming zero. The final measured matrix
and rendered output passed that validation.
