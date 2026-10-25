# Tree-owned stable pages experiment — 2026-10-21

Base: `9be1a6b3`; branch: `experiment/db-layout-innodb-20261021`.
This is an isolated allocator experiment, pending matched Heavy16/IC lifecycle
qualification. Workload, business state, root composition and budgets are unchanged.

Primary research read before implementation:

- [MySQL 8.4 file space management](https://dev.mysql.com/doc/refman/8.4/en/innodb-file-space.html): InnoDB groups pages into segments/extents and allocates the first small-segment pages individually rather than reserving a whole extent.
- [MySQL engineering: tablespace space management](https://dev.mysql.com/blog-archive/innodb-tablespace-space-management/): per-index leaf and nonleaf segments, fragment-page tracking, linked partial/full extent lists and returning empty extents to the tablespace.

Hypothesis: tree ownership at the IC's 4-KiB logical tracking granularity can
prevent unrelated collection reads from using node-page first-read eligibility,
while denser small slots reduce cache fills. The initial prototype keeps one
group per tree; leaf/navigation separation is deferred to avoid confounding the
allocation screen with the other lane's node layout. A cache hit already avoids
stable I/O; isolation only helps bypass eligibility when a later miss would
otherwise reread an earlier touched logical page. It can hurt tiny-tree density,
64-KiB native-region locality and the shared cache. Full execution measurement
is decisive.

Implementation:

- `Storage::allocate_grouped(&mut AllocationGroup, len)` lazily installs a unique stable side record; `release_group` rejects live slots. The group is fixed to one rounded slot span. Ordinary deallocation recognizes grouped headers and updates its owning group.
- This Storage interface is collection-independent: future fixed-record collections can use their own opaque group without making Arena depend on Map or Store. The allocation-page benefit belongs to the provider; each collection still owns its complete interpretation and actual value retirement.
- Map/Set carriers grow from 24 to 40 encoded bytes. Their group handle moves/encodes with the owner. Clear, final removal, recursive retirement and sorted conversion retire metadata after the actual node/value ownership is transferred or freed.
- Each chunk is a normal 4,080-byte payload allocation: exactly 4,096 total bytes, aligned to 4 KiB. Its 64-byte prefix contains the ordinary parent header, owner identity, partial-list links and slot bitmap. Group metadata is 24 bytes: partial head, span and live count. No owner table or full scan is needed.
- Fragment slots round `payload + 16` to 64 bytes. A 1,016-byte node therefore uses 1,088 bytes, three/page, versus the control's 2,048-byte ordinary class, two/page. Payloads above 4,016 bytes fall back to ordinary allocations, which already cover exclusive complete pages. No group reserves 64 KiB for a tiny tree.
- Reserved live-header classes 64–126 encode slot spans 64–4,032; unused classes reject. Ordinary read/read_with still validate live generation, capacity and logical bounds together with the payload, without reading group/chunk side metadata. Empty chunks return immediately to the ordinary 4-KiB free list; empty groups release their own side record.
- `RSXGRP01` replaces the prototype format; stable/collection source policy digests include the changed interpretation. No deployment migration, journal or compatibility adapter is added.

IC review: `/root/explain_ic` checked the design and early source. The logical
eligibility unit is 4 KiB; stable source mapping access/write fees remain once per
64-KiB native region per execution. Mapping an adjacent page does not itself mark
the page's logical touched bit. API/copy costs and destination-heap page charges
remain. Prefix metadata can consume eligibility on a node page during allocation
or retirement; ordinary read paths do not access it separately.

Focused native validation and raw read-trace results follow. Logs stay outside the worktree under
`rrt/tmp/db-layout-20261021/innodb/`. The screen uses 16 groups × 9 nodes,
interleaved ordinary allocations, a 64-segment cache, then unrelated reads followed
by node reads in one frame. It measures actual provider ranges and reports a
logical first-read proxy; it is not an IC instruction or Heavy16 measurement.

| Controlled read-trace metric | Ordinary allocation | Tree-owned fragments |
| --- | ---: | ---: |
| Provider reads | 288 | 120 |
| Provider copied read bytes | 1,179,648 | 491,520 |
| Wholly novel logical-page reads | 144 | 120 |
| Reads overlapping earlier logical reads | 144 | 0 |
| Unique logical 4-KiB pages read | 144 | 120 |
| Unique 64-KiB address regions read | 10 | 8 |
| Arena frontier after population | 593,920 B | 499,712 B |

The 64-KiB region row is an address-footprint proxy, **not** actual native
mapping/charging counts. The query trace starts after open and observes provider
reads only. It neither counts earlier open reads nor models writes, argument
decoding, destination-heap tracking, generated wrappers or scheduler work.
The cache in this diagnostic is deliberately 64 entries; the application default
remains 256. Read/copy reductions are 58.33% in this trace, and frontier falls
15.86%. Tiny-tree isolation can have the opposite footprint effect.

Validation passed with the pinned compiler from `ver1/tools/env.sh`,
`CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true`, `CARGO_BUILD_FINGERPRINT=content`,
absolute target `rrt/tmp/perf-round12/ownership-native` and exclusive
`flock rrt/tmp/db-layout-20261021/native-a.lock`:

```sh
cargo metadata --manifest-path ver1/Cargo.toml --locked --offline
cargo metadata --manifest-path rrts/Cargo.toml --locked --offline
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-stable -p cdk-rsx-collections -p cdk-rsx-store --tests -- --nocapture
cargo test --manifest-path rrts/Cargo.toml --locked --offline --workspace --lib --tests
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-stable --test allocation_groups -- --nocapture
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-collections --lib
cargo test --manifest-path rrts/Cargo.toml --locked --offline -p cdk-rsx-rrts-common --features stable-page-reuse --lib
```

Both metadata commands resolved complete dependency graphs offline. The core
batch passed **159 tests**, RRts passed **182**, and the profile-feature batch
passed **23**. Final focused reruns passed the five allocation-group tests and
13 collection unit tests. New tests cover density/isolation, full/partial list
transitions, immediate empty-page return with frontier reuse, stale slot/group
identities after reuse, carrier move/reopen, failed early release, class mismatch,
one-slot pages, 4,017-byte fallback, 512/65,536-byte cache-segment extremes,
resize, and partial mutation trapping with exact test-host image restoration.
Existing suites cover recursive ownership, loan enforcement, module moves,
conversion, event/replay behavior and recovery. No Wasm, KEEP, Heavy16 or metered
instruction measurement was run in this lane; those remain centralized gates.

Integration constraints: the allocator-metadata lane replaces the stable word
generation authority with a decoded cache. If selected together, group generations
must use that exact authority. A node-layout candidate with different leaf and
navigation spans requires two lazy groups rather than this fixed-span group.

Current-consumer follow-up: the stable-probe canister's intentional Map-size
assertion is now 40 bytes, and its compaction test derives the unchanged suffix
offset from `Map::SIZE`. The active stable-ownership lifecycle harness uses one
explicit 40-byte Map-format constant for its compaction/conversion suffix checks.
Current Rust app, crate and test sources have no remaining 24-byte Map-carrier
assumptions. No actual canister defines an additional Storage wrapper; the common
profiling wrapper forwards the grouped operations and was feature-tested above.
Follow-up checks passed under the same pinned native target/lock:

```sh
cargo check --manifest-path ver1/Cargo.toml --locked --offline -p stable-probe-canister -p cdk-rsx --all-targets
cargo check --manifest-path ver1/Cargo.toml --locked --offline -p stable-probe-canister --all-targets --features bulk-upgrade
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p stable-probe-canister --lib
node --check rrt/tools/stable-ownership.mjs
```

The two probe tests pass, including compaction and actual scoped module records.
These checks compile the current default and bulk-upgrade canister consumers;
they do not replace centralized Wasm lifecycle qualification.
