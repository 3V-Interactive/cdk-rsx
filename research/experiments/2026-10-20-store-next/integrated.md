# Combined Store qualification

Frozen code: `f294d1a59a2e09ec5261db5a6db4a8aadd5a3ee3`. All selected lanes are
integrated into the current SDK, native RRT and stable RRts. The
[compact receipt](integrated-receipt.json) pins commands, 18 artifacts, raw logs,
checks, traces and source guards. Documentation changes follow that code freeze.
The 1,199 unique manifest source/output files were rehashed without a mismatch.
An independent IC reviewer also recomputed both complete raw Heavy16 trace sets.

## Selected design

Memory declarations generate owner-private keys and complete owning-type
catalogs, including generic contracts with explicit semantic dependencies.
Scoped services generate binding/view plumbing and dependency projections;
existing generic RRT services use a static adapter. Roots derive admission from
their actual actor field and publish only after restoration succeeds with App
installed. Custom semantic inputs and additional transient roots stay explicit.

Stable keeps the same root and module composition, with small native kernel
anchors. The arena owns allocation, reuse and bounded byte access. Collections
choose geometry, read lengths and operation-local buffer reuse. There is no
general cache. Scoped `read_with` lets codecs use the provider's initialized
workspace without a second output buffer/copy. Stable API/copy charges still
apply on repeated reads, and buffering also incurs heap access/write costs.

Stable Map decodes only probed keys and the selected value; replacement writes
the value span. Scoped temporary owners support move/share/retire, while named
`OwnedRecord` fields make structural conversions concise. Their safe helpers
require the build-time `FieldwiseValue` certificate. Key/count-preserving Map
conversion drains source nodes and builds balanced target nodes once, reusing
freed source storage. General filtering/key changes retain pop/insert costs.

Wire implementation/configuration changes propagate into rooted admission,
including native RRT interpreted byte owners and RRts carriers. Exact serializer
versions are pinned. Arbitrary consumer DTOs and custom serializer semantics
still need explicit owner/peer contracts; the core policy cannot infer them.

Full drain remains the upgrade default. Native RRT has an explicit source,
graph and namespace-pinned local-work KEEP path. Physical callbacks, external
waits and uncertain effects remain excluded. The ordinary default path performs
no per-turn source hashing. RRts does not opt into pending-work KEEP implicitly.

## Complete Heavy16

Both final uninstrumented artifacts execute the matched 16-canister workload:
19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint deliveries,
360,000 transport frames and 27,600 blocks. All seven graph byte sequences and
1,024 typed block samples pass; no traps, rejected admissions or reoffered frames.
Settings remain 500M turn budget, 1,024 items / 1.9MB batches, 4,096 concurrency,
40 callbacks, 30 arrival rounds at 600ms and the same topology.

| Artifact | Complete instructions | Rounds | Admission-to-completion p50 / p95 / max |
| --- | ---: | ---: | --- |
| Retained control `d24e6087…` | 105,190,233,309 | 49 | 4.8 / 11.4 / 18.6s |
| Final retained `42b8da18…` | 105,261,812,195 | 49 | 4.8 / 11.4 / 18.6s |
| First stable `3080b0ed…` | 2,211,971,170,483 | 349 | See baseline receipt |
| Selected stable access `2972dea3…` | 1,132,656,131,451 | 188 | See performance receipt |
| Final stable `839eeb49…` | 1,132,909,046,630 | 179 | 78.6 / 99.6 / 103.2s |

Final retained is **+0.0680%** instructions versus its control. Final stable is
**+0.0223%** versus the selected access candidate, retaining **48.7828% fewer
instructions** than the first stable baseline. Stable remains **10.76×** current
retained instructions. These combined-source comparisons do not isolate the
cause of a round or instruction difference.

| Final trace observation | Retained | Stable |
| --- | ---: | ---: |
| Finished replicated executions | 25,091 | 34,121 |
| Included heap-page instructions | 61,367,040,000 | 48,927,760,000 |
| Accessed / dirty 64KiB page events | 404,295 / 362,793 | 323,757 / 287,840 |
| Physical peer calls | 2,434 | 5,616 |
| Grown fleet Wasm capacity | 269,484,032 B | 269,484,032 B |
| Grown fleet stable capacity | 0 B | 324,927,488 B |

Page counts sum execution-local events, not unique fleet pages. Heap fees are
already included in complete instructions; this trace field does not attribute
stable source/copy costs. Totals include the normal maintenance tail, excluding
observer queries, aborted DTS attempts and scheduler-only accounting. Capacity
is not live payload or RSS. Host execution overlapped builds; host wall time is
not a performance comparison. See [performance](performance.md) and the
[original matched baseline](../2026-10-20-stable-runtime/rrts-heavy16.md).

## Actual IC upgrades and ownership

Fresh final artifacts pass 3 ordinary SDK scenario groups, 4 generated-root
groups, 5 stable ownership/conversion groups, 10 pending-local groups, and all
5 Fourcans lifecycle checks for each backend. These cover early admission
rejection, late restoration rollback, V2 publication/downgrade rejection,
forgotten owners, stable-image rollback, fresh work after KEEP, pinned local
identities/deadlines and rejection of physical or uncertain remote work.

| Final named-row conversion | Bracketed instructions | Complete post-upgrade instructions | Install rounds | Allocation frontier before / after |
| --- | ---: | ---: | ---: | ---: |
| 10,000 rows | 33,037,632 | 53,947,826 | 1 | 3,696,832 B / unchanged |
| 1,000,000 rows | 3,210,318,319 | 3,231,228,513 | 2 | 331,643,072 B / unchanged |

The row is the frozen named `Row { value: Shared<Blob> }`, with the same 16-byte
encoding as the earlier raw-owner probe. The collection carrier remains 80 bytes;
Queue/watch descriptor bytes are preserved, while rebuilding may change the
Map descriptor. The million-row run crosses the normal 2B install slice with
DTS enabled and a 300B total install limit; it does not enable benchmarking
limits. Physical stable capacity is 331,677,696 bytes. Sixteen ordinary fixed-clock
cooldown rounds refill the install-code rate limit before exact KEEP, which
preserves the entire stable image and does not repeat conversion.

The million-row run skips small cases and rollback; the final 10,000-row run
checks them, including a late conversion trap and complete source-image recovery.
The historical raw-owner conversion used 2,443,920,042 bracketed instructions.
The final named-field path is **31.36% more expensive**, despite unchanged row
encoding/frontier. Complete sources differ, so this is not an isolated estimate
of field-owner overhead. Temporary field-token bookkeeping is a follow-up target;
the build-time certificate itself has no runtime methods. Neither result proves
constant space for arbitrary value growth, key changes or allocation classes.

## Native and build checks

| Cohort | Final result |
| --- | --- |
| Selected SDK packages | 170 passed across 41 cohorts; 0 failed/ignored |
| Native RRT workspace | 180 tests + 8 doctests passed |
| RRts workspace | 165 tests + 5 doctests passed |
| Each RRT/RRts standalone state contract | 14 passed + 2 intended compile failures |
| Memory authoring | 14 external-client compile cases passed |
| Local-work contract | Both valid builds pass; source-without-graph fails with E0080 |
| Architecture check | Passed |
| Canonical wasm64 builds | 16 SDK/probe variants + 2 Fourcans artifacts passed |

These dependency cohorts overlap; they are not a unique summed test count.
RRts native tests ran at `c978b8fa`; its only subsequent change before the final
freeze fixes SDK probe test expectations for the mandatory Wire policy. All final
artifacts and actual IC gates use `f294d1a5`. The first SDK run exposed that stale
expectation; the final selected SDK run passes after the test-only fix.

PocketIC 16.1.0 is pinned to
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`;
JS clients are `@dfinity/pic` 0.16.1 and `@icp-sdk/core` 6.1.0. Raw outputs remain
in `rrt/tmp/store-round2/final/`; their hashes and commands are in the compact
receipt. No executables or duplicate full trace packet are committed here.

## Next work

Stable still needs substantially less codec, snapshot/publication and owning
record work. [The read-only next-step analysis](stable-next.md) identifies these
and Queue prefix overreads; it does not claim they are implemented. Collection-
specific buffering is appropriate only where complete-execution measurements
justify it. Heap independence is not a requirement. General pending-remote KEEP,
cross-compiler image migration, tracing/moving collection and native replacement
Hash/Radix/spatial containers remain outside this qualification.
