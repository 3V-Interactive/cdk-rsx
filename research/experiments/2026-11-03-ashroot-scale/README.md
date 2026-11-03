# Ashroot schema and public API size

Capacity measurements use **uncompressed Wasm**;
gzip is excluded. The application planning budget is 10 MiB, with total module
bytes and executable Code bytes reported separately. This budget is not an
assertion about the current network's separate limits.

The [selection ledger](trials.md) records measured candidates, rejected planner
outlining, diagnostic reductions, public-interface counts and qualification.
The [layout choice](layout-choice.md) records the user's prototype decision to
enlarge the reservation directly, without a backwards-compatibility subsystem.
See the complete [capacity matrix](capacity.md), [RRT comparison](rrt.md),
[host-wall observations](rrt-host-wall.md) and [actual API/migration gates](scale-gates.md).

## First 100-table result

The first linked image contains 100 distinct record types, 100 primary tables,
400 ordinary indexes and 100 reverse foreign-key indexes. Relationships include
Cascade, Restrict and SetNull in 25 four-table components. Every table is
reachable through real CRUD, batch and read operations in one private database.

| Uncompressed section | Bytes |
| --- | ---: |
| Linked module | 10,561,651 |
| Code | 3,658,858 |
| Data | 4,705,568 |
| Function names | 2,176,514 |

**This first image is not deployable.** The canonical SDK preparation rejected
active data crossing protected memory zones. The guard correctly protects the
Store and page-authority control region. The release compile completed in
16m07s; its failure, linked image and hashes are retained. No prepared-image,
installation or migration claim applies to this point.

The source is Newstack `2d82bfc7e859207de65871593483fec3a7227b11`, SDK
`7500a65998c1e8798822a7af94905444d2ae5213`. The linked SHA-256 is
`d77679ed5685330f0f18053e77e49446cdf63e618a02f8493c7f98365c65f180`.
The SDK change removes an incidental depth limit on finite certified child
groups; its independent qualification is separate from capacity qualification.

## Public interface is an independent axis

The first point has six application methods: queries `info`, `get`, `page`,
`score`, `inspect`, and update `run`. `run` dispatches CRUD and batch operations.
Seven named Wire DTOs are shared across all tables: Info, Input, Request, Row,
Entry, Outcome and TableStatus. Primitive, tuple, Option and Vec codecs are
included too. The module also contains SDK admission, lifecycle and timer
exports. This is not a measurement of 100 independent public table APIs.

Keep the application interface fixed when comparing schema counts. Measure
additional distinct public methods and varied request/response types as a
separate axis. Report method counts, DTO counts and lifecycle exports alongside
each image; do not attribute all application or protocol bytes to Ashroot.

## Expanded fixture capacity

The maintained fixture adds a bounded `indexes` query, bringing the common
interface to seven methods and eight declared Rust DTOs. It checks all indexes
against an independent host model. These prepared images use factory
`4db1546b6416f0808c0d790b11c8747833bf6660`, SDK
`d1db2f1b2e2e3a6d98bb0f248a5022d1e1c62567`, 100 distinct table records,
four ordinary indexes and one reverse relationship index per table:

| Engine | Uncompressed module | Code | Data |
| --- | ---: | ---: | ---: |
| Nyxus | 4,601,918 | 4,316,141 | 260,573 |
| Hylix | 7,439,703 | 7,150,908 | 250,022 |
| Minima | 5,071,350 | 4,720,277 | 305,453 |

All have no installed function-name section. These are successful canonical
builds; build capacity alone does not qualify installation or migration at
every schema size. The expanded query and different protocol generation mean
these cannot be subtracted directly from the original six-method measurements.
The Hylix variant with eight ordinary indexes and one reverse index per table
is 8,376,740 bytes, including 8,037,222 Code and 300,174 Data bytes.

Public API growth is measured independently on ten tables. Under this same
SDK, seven methods/eight DTOs occupy 1,012,135 bytes, while 107 methods/208
declared Rust DTOs occupy 1,868,368 bytes. Reducing JSON whitespace and sharing
exactly equal build-time Wire definitions are separate trials; neither changes
stored records or adds encoding to Ashroot operations.

## Selected-source builds and application gates

The final candidate is factory
`51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK
`481bafd811cc34abb6536f446e7f21c49e73026c`. It retains the ordinary compiler
profile, compact/shared Wire metadata and logical diagnostic source paths.
All 14 capacity rows, the complete three-engine instruction corpus and final
RRT guest-cost/correctness gates pass. Host-wall latency equivalence is not
established; the observations below are retained explicitly.

| Final 100-table image | Ordinary / reverse indexes | Methods | Rust DTOs / Wire defs | Uncompressed module | Code | Data |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Nyxus, varied rows | 400 / 100 | 7 | 8 / 8 | 4,592,602 | 4,316,141 | 257,485 |
| Hylix, varied rows | 400 / 100 | 7 | 8 / 8 | 7,429,859 | 7,150,908 | 246,406 |
| Minima, varied rows | 400 / 100 | 7 | 8 / 8 | 5,061,930 | 4,720,277 | 302,261 |
| Hylix, eight ordinary indexes | 800 / 100 | 7 | 8 / 8 | 8,366,896 | 8,037,222 | 296,558 |
| Hylix joint stress | 800 / 100 | 107 | 208 / 20 | 9,004,132 | 8,637,127 | 296,558 |

These images are canonically published and fully hash-verified, with no
installed names. The Nyxus SHA-256 is
`d766f00e76ed1b08d2fbbf57df9b48a5dbddfe8901db5f66b3b1b517d3a4a49c`.
These rows establish build capacity; actual full-100 installation/migration
evidence from older cohorts retains its separate source and coverage labels.

The joint stress point is an actual combined build with 900 total indexes and
107 public methods, not a sum of separate axes. It leaves 1,481,628 bytes under
the 10 MiB application planning budget. Its SHA-256 is
`6320ace7b244005edc809c8602992b04cf14cc5ed35626f7a885bedca08f0e32`.
Adding four ordinary indexes to every Hylix table adds 937,037 bytes across
100 tables with the common interface fixed. Adding 100 methods/200 declared
DTOs to that exact eight-index schema adds 637,236 bytes. Both are measured
feature bundles, including their declarations and callable operations.

| Ten-table Nyxus interface | Rust DTOs | Wire definitions | Uncompressed module | Code | Data |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 common methods | 8 | 8 | 1,002,827 | 854,539 | 132,213 |
| 107 methods | 208 | 20 | 1,651,049 | 1,465,437 | 132,213 |

Additional matched Nyxus common-interface points are 229,060 bytes at zero
tables, 338,815 at one, 1,604,021 at 25 and 2,608,300 at 50. From 10 to 100,
successive measured intervals add approximately 39.7–40.2 KB per table,
including added ordinary/reverse indexes and the fixture's dispatch/read/digest
code. This is an interval measurement, not a linear capacity guarantee. The
100-table primary-only variant
is 2,283,329 bytes (Code 2,126,132; Data 139,277), with zero ordinary or
relationship indexes. Its difference from the indexed 100-table image is an
index/relationship feature bundle, not a fixed wrapper tax or a claim about
one isolated B-tree Set.
The ten-table/four-index variant with relationships disabled is 852,200 bytes
(Code 719,477; Data 116,741), versus 1,002,827 with relationships enabled.
The 150,627-byte difference includes reverse indexes, relationship metadata
and integrity operations in the fixture; it is not the isolated cost of one
foreign-key check.

The API100 image passes all 100 actual public calls, all request/response codecs
and oversized-input rejections: 211 measured IC calls with independent state
and index checks. Its matching common-interface V1/V2 pair passes one KEEP
upgrade preserving 1,000 actual records and all 50 indexes, stored-field
digests and the changed relationship policy. Management compilation charges
remain separate from guest execution. Both runs capture private Node/package,
helper and artifact inputs before and after and close their owned servers.

The candidate RRT artifact is 2,386,863 uncompressed bytes, versus the exact
SDK 8038 control's 3,706,537 bytes. Code is 1,949,896 versus 2,011,066; Data is
343,933 versus 720,277; installed function names are zero versus 809,709.
Its final Heavy16 run completes 19,200 workflows and 594,000 steps in the same
49 rounds as current main. Complete replicated instructions fall from
91,990,893,178 to 91,511,933,178 (−0.52066%); cycles fall from 357,908,298,356
to 356,950,378,356. Exactly 5,987 fewer included 80,000-instruction access-region
charges explain the entire saving. Instructions excluding those recorded fees,
all named API/callback aggregates, work, delivery, fairness and simulated
latencies match. Logical heap increases 14 MiB per canister; this reservation
cost is separate from module size and touched pages.

Host primary wall time was 229.774 versus 388.960 seconds, one observation each.
That timer includes the client, IC work and per-round trace flushing. Earlier
SDK 3606/D1 observations were 229.230/228.839 seconds, so the geometry pair was
near-neutral and the final observation is an unexplained outlier. No
contemporaneous host-load or earlier independently pinned Bun executable proof
establishes its cause. **Do not claim unchanged host/CPU latency or a CPU speedup.**
The strict guest-cost and simulated-latency results do not erase this slower
host-wall observation.

Wire publication has 13 unchanged RRT methods. A native proof applies the
existing SDK exact-definition deduplication pass to the preserved 8038
descriptor: five anonymous definitions equal Type102, five references change,
and the derived old descriptor equals the candidate exactly. Constructor,
all methods, modes, limits and shapes match; changed bounds and missing refs
reject. The original descriptor/control are unchanged. The existing strict
wrapper comparator uses the separately receipted derived reference.

The final three-engine corpus passes 2,388 supported IC cases plus 33 N/A,
112 all-feature tests, 2,211 native oracle cells and 270 counters. Against the
current-main SDK 8038 control, all 796 Ashroot comparison points have no
positive whole-call, API, frame or heap-page instruction delta. Requests,
completed work and complete logical state match. The final nine sessions capture
exact private runtime/helper inputs before and after; earlier controls lack that
full installed-JavaScript startup-byte proof. Against the intermediate D1 build,
one Minima root-handle getter
adds one 80,000-instruction access-region charge with unchanged heap-excluded
guest total; that tradeoff is retained explicitly. The same final point is
80,097 instructions cheaper than current main.

The main checkout selects factory
`ba5bab8b4a4cfa0464498295edf4fdad5e5455cc`, SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. The successor changes only two
whitespace-only native-test hunks after the measured 51b339/481b source freeze;
the production interface prefix and all SDK files outside the two test changes
are byte-identical.
Tooling fingerprints deliberately include tests, so the successor has a new
identity. Fresh main metadata/import/native/canonical-build checks are separate
from the exact frozen performance measurements, which are not relabeled as
new main artifacts.
Those fresh checks pass: 112 Ashroot tests, eight focused SDK tests, locked
metadata/import checks and canonical artifact verification. A representative
main-checkout Hylix image is 1,336,188 bytes; this is a relocation check, not a
new performance measurement. See the [main receipt](main-relocation.json).

## Optimization and qualification

The first Data section retains approximately 3.4 MB of printable diagnostic
type names. Repeated nested child-list names grow quadratically. Physical layout
digests do not use these names, but stored diagnostic vtables keep them live.
The selected implementation separates production physical facts from explicit
diagnostics while preserving layout, semantic interpretation and upgrade
admission checks.

The experiment measures metadata, function names and executable code
independently with isolated worktrees and owned targets. First-build sources,
failed/slower trials and exact controls remain preserved. The accepted code
retains the measured instruction, logical-state and error guarantees on
Nyxus, Hylix and Minima; host-wall limits remain explicit. Migrations remain
one synchronous upgrade call under DTS.

The [evidence packet](evidence/README.md) preserves source bundles/snapshots,
canonical artifacts, raw traces, failed trials, dependency/compiler receipts and
independent verification. Original absolute paths remain historical receipt
identities; extraction or source relocation does not turn them into fresh builds.
