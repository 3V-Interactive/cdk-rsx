# Retained direct-layout collections: IC implementation review

This is the independent IC research/review track for the implemented
`retained::Map` / `stable::Map` split under one Store and actor root. It records
requirements, source findings and the qualification protocol. Source-review
findings are resolved, and the corrected diagnostic actual-IC lifecycle run
passes. The fresh final-source actual-IC gate also passes: 45 cohorts and 1,215
samples, with near-heap cost for warmed same-algorithm loops and material public
operation overhead. This reviewer changed only this research note and ran no
builds; the final receipts and claims were independently audited below.
The later unchanged-artifact follow-up also passes 8,640 consecutive client
calls, with host-side cycle-balance observations covering the complete updates.

## Source boundary and platform facts

The initial reviewed source is `8d99e4a31e601bddf0915f938ec31192e20d8ee8`,
before the direct-layout working changes. It has one paired retained/stable Store. The retained arena
starts at `16 MiB + 64`; `[0,2 MiB)` contains stack/statics, and `[2 MiB,16 MiB)`
is the runtime allocator. Runtime allocations survive ordinary messages and
asynchronous suspension, but the final-artifact startup wrapper clears
`[0,16 MiB)` and restores the new binary's static initializers before installation
or post-upgrade code runs. The durable arena is not cleared. See
[`cdk-rsx-platform`](../../../ver1/crates/cdk-rsx-platform/src/lib.rs),
[`RuntimeAllocator`](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs), and
[`cdk-rsx-wasm` startup rewrite](../../../ver1/crates/cdk-rsx-wasm/src/lib.rs).

`RetainedMemory::with_bytes` already lends a checked range without copying it.
The current collection representation still uses explicit persistent byte
layouts and admission/ownership machinery. A backend rename alone therefore
does not establish a direct-layout performance gain.

The IC preserves linear-memory bytes only when the upgrade uses
`wasm_memory_persistence = keep`. Other Wasm instance state is fresh. Stable
memory is preserved, but its public API copies ranges between stable and linear
memory; it provides no application-dereferenceable stable pointer.
[IC upgrade contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades),
[stable memory contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory).

The current SDK requires drained callbacks/tasks before upgrade. Its Store lease
also rejects an inter-canister call while storage is borrowed. These boundaries
remain applicable to direct-layout views; native objects do not require another
executor. See [`cdk-rsx::wasm`](../../../ver1/crates/cdk-rsx/src/wasm.rs).

## Implementation invariants

1. **One lifecycle graph.** Retained direct-layout resources and stable encoded
   resources use the same Store namespace, root publication, owner checks,
   retaining edges, cycle policy and bounded reclamation. A cross-representation
   edge is a normal typed handle. It is never a raw pointer into stable memory.
   Separate public collection types need no second root, GC or ownership ledger.
2. **Persistent allocation.** Objects, allocator headers, free lists and every
   address needed to reopen them must reside in durable storage or be safely
   reconstructible from bounded durable anchors. Current `GlobalAlloc` objects
   cannot become durable merely by saving their `Vec`, `String`, `Box` or
   `BTreeMap` headers. The runtime zone is cleared on binary startup. Reusing
   Store allocation for typed nodes is possible; a new allocator is not an
   inherent requirement.
3. **Explicit layout.** Direct-layout types must have a defined persistent ABI:
   widths, alignment, offsets, discriminants, initialized extent, field validity
   and nested reference representation. Reject references, function pointers,
   vtables, closures and runtime-allocator containers. Do not infer durable
   compatibility from a Rust type name, revision number or the outer
   `repr(C)` alone; a C-layout outer record does not constrain an inner
   Rust-layout field. Compile exact recursive representation identities and
   frozen source/target readers/converters.
   [Rust representation rules](https://doc.rust-lang.org/reference/type-layout.html#the-rust-representation).
4. **Borrow admission.** Establish actual bounds, alignment, initialized extent,
   object kind/layout, allocation generation, owner and liveness before creating
   typed references. Cache facts in a scoped capability only while mutations
   cannot invalidate them. Deriving a static schema does not prove that saved
   handles remain live. If the backing can move on growth, no pointer may remain
   usable across that growth; the Wasm fixed-address backend and native test
   backends may need different scoped implementations.
5. **No view escape.** A borrowed object, guard or pointer does not escape the
   synchronous Store/root scope or cross `await`. Shared views exclude mutation
   of their bytes. Mutable views exclude conflicting aliases. Persistent
   handles may be copied out; borrowed views may not. Raw author infrastructure
   must not turn a borrow into an unrestricted long-lived pointer.
6. **Tracked references.** Direct `&mut` access is simple for reference-free
   fields. Mutating a field that owns resource handles must still account for
   old/new reference occurrences, owner restrictions and cycles. Use tracked
   operations or frame-owned reconciliation; an unrestricted `&mut T` must not
   bypass those steps. Forgetting an application guard must not silently skip
   required ownership publication.
7. **No hidden schema work on hot access.** Layout/profile/field eligibility and
   unsupported-placement checks belong at compile/build time and construction.
   Runtime reopen checks compare actual saved format/revision with compiled
   expectations. Dynamic bounds, stale handles, owner/liveness and changed
   relationships still require checks. Remove repeated checks only after their
   scoped validity is established.
8. **Atomic execution and startup.** Persistent failures trap. IC rollback covers
   the complete message, including earlier successful Store scopes, and the
   complete upgrade. No Store undo journal is needed. Missing KEEP, wrong
   anchors, unsupported layouts and failed conversions trap; they never trigger
   fresh initialization. Retained-native allocator state must reopen after the
   runtime reset, without a whole-heap scan.

## Independent qualification gate

Qualification must use newly built final Wasms passed through the normal
transformer/validator and an identified PocketIC executable. Native tests are
necessary for borrow/alignment contracts but cannot substitute for this gate.
The following is the original acceptance protocol. The selected final evidence
section below states the cases that actually ran; this table alone is not a
claim that every proposed negative case was executed.

| Gate | Independent oracle |
| --- | --- |
| Scoped borrowing | Compile-fail programs reject returned/retained views, conflicting mutable aliases and a view crossing `await`; a valid scoped control builds. Read-only scopes cannot mutate native objects. |
| Separate-message persistence | Build a populated retained collection, return, read and mutate it in later messages, then verify every row and unaffected sibling state. |
| Growth | Preserve markers and several object/collection handles across enough allocations to force backing growth, including allocation reuse. Verify old and new objects in later messages. A targeted native moving-backing control must reject or avoid dangling views. |
| Retirement/reuse | Attach a retained child and aliases from retained/stable parents. Remove one edge, prove the remaining alias works; remove the last edge, run bounded cleanup, and prove a stale handle cannot access reused storage. Verify sibling ownership and allocation counters. |
| Query discard | Use a deliberately privileged test query to mutate representative direct-layout data and allocator state, including growth if allowed; the next update must observe the exact pre-query state. Ordinary public query authoring must still reject writes. |
| Late trap | In one update perform successful scopes, native writes, allocation/growth, mixed stable writes and retirement work, then trap. A later call verifies both images, all values, root/edge identities and counters against the saved baseline; retry then succeeds exactly once. |
| Same-layout KEEP | Upgrade a populated mixed graph to a fresh binary with the same representation. Verify all values, allocation state, aliases and later allocation/free operations. This catches accidentally reset allocator controls. |
| Changed-layout KEEP | Compile frozen V1/V2 layouts and an explicit conversion. Verify changed fields, adopted unchanged siblings, aliases, stable descendants, cleanup and later writes. A late conversion trap must preserve the old executable and all old data. |
| Wrong startup/contract | Attempt an upgrade without KEEP, with mismatched root/layout, or with a missing/corrupt retained anchor. Reject atomically and verify the prior canister remains usable. |

The query/trap/growth checks must include the direct-layout access path itself;
running only pre-existing encoded collection tests would not establish that
typed writes, pointers or native allocator controls participate correctly.
Every actual gate must record exact source/artifact hashes and distinguish
passed assertions, unavailable observations and omitted cases.

## Performance protocol and interpretation

The decisive attribution baseline uses the **same collection algorithm**, node
shape, key/value representations and operation sequence in ordinary heap memory.
Compare that with direct retained access and the encoded collection. A standard
library heap collection is an additional useful product reference, but comparing
different tree/hash algorithms alone cannot isolate persistence overhead.

For each of the selected 2–3 retained families, measure population, hit/miss,
new/update insertion, present/absent removal, range/iteration and allocation churn
where the API supports them. Use at least small, intermediate and large state.
Keep one operation per committed message separate from a batch in one scope.
Restore the same populated snapshot before each independent operation. Do not
include same-call construction as a purported cold read baseline. Verify exact
results with a host oracle; fold returned values into an observable checksum
inside the measured interval so unused work cannot disappear.

Record complete endpoint-body and inner-operation counters, the measurement
scope, committed retained/stable capacity and allocation counters, artifact size
and exact repeated samples. Existing runner conventions already restore
snapshots and separate body/inner intervals. If Candid decode/reply are excluded,
say so; body counters are not automatically total ingress cycles or latency.
Net committed bytes are not allocator traffic or intra-call peak memory.

The qualified PocketIC 16.0.0 replica uses deterministic memory tracking.
Access/write footprint can dominate scalar decoding costs. Retained heap reads
still incur tracking charges; stable first reads have an implementation-specific
path that can avoid source mapping. Keep 64-KiB growth/tracking regions, 4-KiB
OS/PageMap units, requested copied bytes and actual measured counters distinct.
See [pinned execution research](../../archive/background/ic-execution.md) and
[the pinned replica tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs).

Near-heap performance is a target until those actual IC comparisons pass. Report
ratios per workload and separate the operation slope from fixed root/scope cost;
do not promise one universal ratio or explain away a measured regression by
subtracting modeled page charges.

## Architectural interpretation and next measurement

The selected design removes per-element wire decoding and Store dispatch from
admitted native loops. Its same-algorithm heap controls execute the same node,
probe and slot routines. The final actual-IC gate supports near-heap **core loop
cost**, while full public operations retain additional work: actor/root access,
module-field access, current resource/block admission, shape checks, revision
publication for mutation, finalization and the tracking footprint of that work.
Small public calls cannot amortize this work. The diagnostic cold-call
differences remain part of the result, even when a warmed batch is close to its
heap control. This implementation does not make every public call heap-priced.

The counter split distinguishes the admitted algorithm from complete body work;
it does not assign exact fault counts or isolate every metadata cost. Input and
runtime allocations can touch heap tracking regions before the measured body,
and native collection data can touch different regions after admission. Source
mechanisms and an approximately 80,000-instruction delta motivate a hypothesis;
they are not replacement fault telemetry.

Native revision publication and repeated metadata admission are **candidate
follow-ups**, not selected optimizations or measured savings. A useful next
experiment isolates one of them on the frozen final source, inspects the final
Wasm, then repeats matched restored-message single operations and admitted
batches with complete-body and inner counters. It must preserve revision
invalidation, stale-handle rejection, owner/liveness checks, trap/query rollback
and KEEP. Reuse facts within a capability's proven lifetime rather than cache
changing ownership or liveness across unrelated calls. Fewer metadata reads
alone do not establish fewer tracked regions, and shifting a first access into
the inner interval does not establish a complete-call saving. The actual IC
whole-body gate decides whether the next change is useful.

## Selected final IC evidence

The selected archive is
[`bench/retained-native/results/2026-10-18-093804/`](../../archive/benchmarks/retained-results/2026-10-18-093804).
The tracked [benchmark summary](../2026-10-18-retained-map-access/benchmark-2026-10-18.md)
provides the complete operation/memory comparison and reproduction commands.
Independent checks verified:

- **45 cohorts**, fifteen implementations at 100, 10,000 and 100,000 entries;
  nine operation cases with three trials each, **1,215 timed samples**. Every
  repeated sample has identical counters and outcomes.
- The **289 recorded inputs** match before build, after build, after run and the
  current recorded input files. All four final Wasm sizes and SHA-256 hashes
  match the result receipts. PocketIC is 16.0.0, SHA-256
  `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
  Independent hashing also matches the actual PocketIC and native runner
  executables to their receipts. Source-manifest SHA-256 is
  `b2eeebc1f278c91ff2ac6d212b8203e98bb4e346f8b1e6b7be96c3ed8b863a2d`.
- Actual IC checks pass mixed retained/stable aliases, final detach and disposal,
  stale transient-handle rejection, growth followed by late trap, privileged
  query mutation discard, same-layout KEEP, incompatible ABI rejection with
  `SchemaMismatch` and old-state recovery, and conversion of 256 native Entity
  values into a changed physical representation. All six heap controls reset
  on KEEP; native collections retain their data and accept new writes.

At 100,000 entries the warmed 16,384-lookup **hot** ratios against the same native
core on heap are Map **0.9919**, HashMap **0.9948**, Vec **0.9798**. The matching
complete-body ratios, which retain admission and the first lookup pass, are
**1.0936**, **1.1272**, **1.2321**. Near parity of the hot algorithm does not make
the complete warmed message identical in cost.

Public middle-key lookup body instructions at the same size are:

| Family | Native retained | Encoded stable | Same native core on heap | Rust std heap |
| --- | ---: | ---: | ---: | ---: |
| Map | 256,398 | 111,077 | 162,254 | 81,988 |
| HashMap | 335,985 | 103,129 | 321,872 | 161,195 |
| Vec / Deque | 175,664 | 175,732 | 161,583 | 81,101 |

The std structures are a separate product reference with different algorithms,
layout and, for HashMap, a different hash function. Native/std warmed hot ratios
at this size are **1.117 / 2.554 / 1.366** for Map/HashMap/Vec. Same-core parity
therefore does not establish std HashMap parity. Scans, population, allocation
capacity, cold operations and warmed batches retain separate rows in the
benchmark report; no modeled page charge is subtracted from an observed cost.

One raw result metadata sentence describes all native hot intervals as admitted
loops. The source has explicit public `Get` and single-insert branches that
include ordinary collection admission/growth in their hot interval; batch/scan
branches use admitted native readers/writers. The tracked benchmark summary and
README clarify this per-case distinction. Frozen raw receipts are preserved.

## Review log

- Initial review: baseline clean; platform/startup, current Store lending, SDK
  lease/quiescence and existing benchmark protocols inspected read-only. The
  direct-layout implementation has not yet been reviewed or executed.
- Selected value contract: `Retained: Copy`, a separate ABI identity,
  fieldwise pointer reads/writes and no escaping typed references. Initial
  direct-layout values are reference-free; module-owned memory and mixed graph
  composition still use ordinary opaque resource handles. This avoids exposing
  unrestricted native mutation of owning graph edges. It is an explicit initial
  value restriction, not general support for every `Persistent` record.
  Element records do not require a wire `Codec`; the collection handle's
  ordinary Codec embeds the native ABI in the installed root contract.
- Reviewed the first `Memory::{with_retained_bytes,with_retained_bytes_mut}`
  implementation: immutable and exclusive mutable byte lending, stable-address
  rejection in `HybridMemory`, and checked slice access in `VecMemory`. The
  `&mut` borrow excludes Vec backing growth while the callback runs, so no moving
  native backing pointer survives this API. No aliasing blocker found at this
  boundary. The API promises only byte alignment; typed access must remain
  unaligned-safe and must not cast a byte slice to `&T`/`&mut T`.
- Primitive read review requirement sent to the implementation owners:
  `read_unaligned` handles alignment, not invalid booleans, Unicode scalar
  values, enum tags or uninitialized storage. Unsupported representations must
  fail compilation, or fieldwise reads must validate integer encodings before
  creating restricted-validity values. Fieldwise writes avoid reading/copying
  uninitialized native padding. No native test or IC result is implied by this
  source review.
- Reviewed Store's direct single/pair block methods and migration forwarding.
  The implementation admits the owner/live block, rejects stable placement and
  allocator-control flags, lends through exclusive mutable backing, and checks
  pair disjointness in both Vec and Wasm adapters. Callbacks cannot allocate,
  retire or grow through the same borrowed Store. Mutable callback failures pass
  through the existing host-aborting mutation boundary; successful calls publish
  one revision. `BirthWrite` still requires a born resource before native
  mutation. No source-review blocker found. Requested focused checks cover pair
  overlap, stale/foreign/control/stable blocks, callback failure/retry and
  frozen-source denial; those results are not yet reviewed.
- Reviewed the selected Retained trait and derive. Implemented integers/unit
  have no invalid value bit patterns; arrays and plain C-layout records require
  each nested field to implement Retained. Booleans, enums, pointers and owning
  handles have no implementation. The ABI includes field names, offsets, type
  size/alignment and child ABIs. Fieldwise writes preserve initialized backing
  padding. No primitive-validity or padding blocker found in the reviewed code.
- Reviewed Vec/HashMap access and growth source. Their writer reads copy values
  before fresh mutable-pointer writes; no pointer crosses allocation, root
  publication or old-block free. Hash probe indexes are masked to admitted
  power-of-two capacity, and Vec element indexes are bounded by admitted length.
  Source review found no alias/lifetime blocker. Hash shape checks do not scan
  saved occupancy/probe chains; inconsistent corrupted occupancy can consume the
  execution budget rather than produce a specific corruption error. No stronger
  corruption-detection claim is made.
- Initial Map source review found two issues and sent them to the implementation
  owner: writable Node pointers were derived by casting a shared slice pointer;
  mutable structural assumptions reached unchecked slot arithmetic behind
  debug-only bounds. Both findings are resolved in the re-reviewed segmented
  implementation. The writer stores raw pointers derived from exclusive
  `as_mut_ptr`, with a borrow lifetime marker and no retained shared backing
  slice. Header publication creates its mutable slice only after node work ends.
  Runtime entry/child bounds, nonempty-subtree and merge-occupancy assertions
  prevent the reported unchecked structural accesses.
- Benchmark review requested exact untimed per-key value verification, explicit
  growth during late trap, privileged query-write discard, bad-native-layout
  KEEP rejection with old-state recovery, and same-algorithm heap controls. The
  benchmark owner reports these are being added. Actual results are pending.
- The allocator's per-allocation limit motivated segmented collections rather
  than an allocator format change. Reviewed the new **unsafe** whole-retained-
  arena lender: it admits the live resource/owner/placement, keeps the unique
  borrow through the callback, aborts mutable errors and publishes one revision
  on success. It deliberately does not re-admit every private block. The
  collection author must prove all selected ranges are initialized, owned live
  payloads and bound arithmetic before pointer access; the physical slice also
  covers forbidden Store/control/other-resource bytes. Segment directory links
  must come only from collection construction/growth, never caller offsets.
  Root-directory admission and per-selected-segment range/lifetime proofs are
  required without an O(segment count) lookup scan or per-scalar bounds checks.
  The re-reviewed segmented Map admits its root with `block_len`, validates the
  directory extent, uses `id < used <= capacity` to bound directory entries,
  and checks selected node address/extent before pointer arithmetic. No
  remaining Map source memory-safety blocker was found. Segmented Vec/HashMap
  source review is completed below; actual IC results are still pending review.
- Selected segment extent checks remain necessary before unsafe dereference:
  safe native hosts can reopen altered byte images, so a persisted base address
  cannot alone prove `base + segment extent <= arena length`. This is a local
  bound, not an ownership rescan or whole-collection validation. Inner scalar
  access can reuse an established selected-segment proof. The matching heap
  algorithm can retain the same check.
- Reviewed the native Map upgrade adapter. Its private `NativeValue` Codec is
  used only for engine continuation/cursor/result bytes; ordinary collection
  access never invokes it. Encoding zero-initializes the buffer before fieldwise
  writes, and decoding checks exact extent before an all-bit-valid native read.
  Its schema/contract include the ABI. The adapter buffers bounded owned values
  and releases native writer borrows before engine progress publication, using
  the existing shared conversion/alias/cutover machinery. No new source-review
  blocker found; actual native value-conversion results remain pending.
- Caught a benchmark query-discard oracle issue: the original hook called
  `root::with` from a query, so SDK query protection would reject before mutation.
  The benchmark owner replaced it with an explicitly isolated trusted raw-Store
  probe, returns the actual mutated length, then checks the old committed state
  and a subsequent normal update. Also requested clearing inherited
  `CARGO_ENCODED_RUSTFLAGS` before canonical builds, which the owner reports is
  now done. These are source/protocol corrections, not executed results.
- Segmented Vec/HashMap review requested O(1) admission of the actual root block
  extent, not only `root + computed directory size <= whole arena length`.
  Otherwise altered capacity bytes could make directory indexing cross the root
  allocation. No per-segment scan is required. Also reviewed the corrected Vec
  growth copy, which now derives source/destination pointers from one mutable
  base, and Hash growth, which copies each source K/V into owned values before
  borrowing/mutating the target. Final Vec growth uses the checked old/new block
  pair lender and safe slice copying, which also validates extent and
  disjointness for a malformed cached source address. Vec/HashMap now check the
  actual root-directory allocation length and selected segment extent before
  unsafe slot access. The reviewed safe-Store corruption-pointer regression
  traps before typed dereference and recovers Vec growth using admitted BlockIds.
  All source-review findings in these paths are closed; no remaining
  memory-safety blocker was found. This is independent source review, not a
  claim that I ran the native tests or actual IC artifacts.
- Reviewed the added native lifetime fixture: an opaque child owns Map/HashMap/
  Vec seeded with 2,048 values before attachment. A retained optional field and a
  stable Cell retain the child. Removing the primary edge preserves reads
  through the stable alias; removing the final edge drains cleanup, rejects the
  saved transient handle and checks baseline live-resource count, zero retired
  resources and over 64 KiB of released allocation. The fixture is fixed-size;
  cleanup invokes bounded steps in one message. It does not explicitly force
  allocator reuse after retirement. No source/protocol blocker found; actual
  execution remains pending. Generic Store tests alone would not establish that
  this native segmented path ran on the IC.
- Independently compared the first build archive
  `bench/retained-native/results/2026-10-18-092412`: all four candidate Wasms were
  present, but the 284-input before/after-build manifests differed on sixteen
  paths edited during implementation. The build guard correctly rejected this
  preflight before PocketIC execution. It supplies no runtime or performance
  evidence for the selected source. A fresh frozen smoke build is proceeding in
  `bench/retained-native/results/2026-10-18-092836`.
- Independently verified the 092836 build boundary: all four final Wasms exist
  and its 287-input before/after-build manifests match. Its first actual IC
  lifecycle attempt stopped at the lifetime oracle: live resources returned to
  baseline, but `retired_resources` was three rather than the asserted zero.
  Source inspection confirms expected deferred-queue behavior. `reclaim_units`
  removes the child object's outgoing edges and requests disposal of its three
  native collections; those requests stay in `pending_disposals` until
  `Store::write` finalization, after the in-scope reclaim loop returns. The
  documented `Bound::reclaim_step` result excludes descendants queued by that
  finalization. The corrected driver must inspect post-message status and repeat
  bounded maintenance messages, preserving each checkpoint, with a finite cap
  for this fixed-size fixture. This failure is an incorrect fixture completion
  assumption, not evidence of an SDK cleanup failure. The failed attempt remains
  separate from a later successful qualification; it establishes no performance
  result.
- The next 093427 lifecycle attempt reached growth but its raw Candid call
  encoded an inferred `Vec<i32>` for an endpoint requiring `Vec<u64>`. The actual
  error was `invalid or excessive Candid arguments`, before the method body or
  storage mutation. The driver now declares `Vec<u64>` explicitly. This is a
  second fixture failure, not a native collection growth or IC capacity failure;
  preserve its receipt separately from selected qualification.
- Independently audited the corrected diagnostic
  `093427/qualification.json`: actual IC lifecycle gates passed. Lifetime
  maintenance checkpoints show three retired resources, then zero on the second
  message; allocation returns from 392,704 to the exact 29,184-byte baseline and
  live resources from eighteen to the exact fourteen-resource baseline. All
  three native collection lengths remain 100 across KEEP; all six ordinary-heap
  controls reset to zero. The rejected incompatible-layout upgrade reports
  `SchemaMismatch`, and the driver checks the old module/state afterward.
  Native value conversion and mixed native/stable state also pass the corrected
  diagnostic. Its copied artifact hashes match the 092836 build exactly; source
  differences are confined to `reuse.py`, `run.sh` and the native driver. This
  is valid diagnostic IC evidence on those artifacts, **not** final selected-
  source qualification or a performance result. A fresh full run after the
  stable-facade source freeze is still required.
- Audited the preliminary one-size diagnostic counters at 100 entries. For the
  16,384-lookup warmed batch, native/exact-heap body ratios are Map **1.0127**,
  HashMap **1.0091**, Vec **1.0347**; hot ratios are **0.9923**, **0.9946**,
  **0.9798**. Public middle-get bodies are **176,022 / 95,937 / 95,667** native
  instructions against **1,877 / 1,821 / 1,583** exact heap instructions. These
  are real measured differences; the warmed direct algorithm approaches its
  same-layout control, while public cold access carries substantial scoped and
  tracking costs at this size. Small heap buffers may share regions already
  touched by argument/runtime work before the body counter. "Cold" here means
  restored state and no explicit lookup warmup, not that every participating
  region is untouched before timing. A Map scan hot delta near 80,000 is
  consistent with a tracker access difference, not independent fault telemetry.
  Do not subtract it. This diagnostic has one size and is not the final repeated
  gate or a claim of universal near-heap public-operation performance.

## Consecutive client-call follow-up

The selected follow-up is
[`2026-10-18-101324/report.md`](../../archive/benchmarks/retained-results/2026-10-18-101324/report.md),
with exact per-call evidence in
[`results.json`](../../archive/benchmarks/retained-results/2026-10-18-101324/results.json).
It reuses all four 093804 Wasms byte-for-byte: the lineage guard verifies every
compiled SDK/canister input, permitting only native-runner and orchestration
changes. The 289-input before/build/run manifests match each other and current
inputs at that audit. This reviewer independently checked the artifact hashes, source guards,
cycle-balance chains and debit arithmetic. No SDK change or build was performed
by this reviewer.

For each of 45 independently populated cohorts, three trials each run a
same-key sequence and a spread-key sequence. Each sequence restores once, then
performs 32 separate updates: **270 sequences / 8,640 calls**. The repeated-key
request is Candid-encoded once on the client; spread requests are pre-encoded.
Every reply is freshly decoded and checked. There is no query, management
status call, snapshot or canister lifecycle operation between updates.

`PocketIc::cycle_balance` calls the host `read/get_cycles` endpoint. Its server
operation only reads the latest canister balance; it executes neither Wasm nor
an IC round. Each update submission receives a fresh ingress nonce despite
identical argument bytes. Automatic progress is disabled. All sequences advance
virtual time by exactly **32 ns**, matching one automatic 1 ns round per update;
all 8,640 observed debits are positive. The first smoke run, 101223, incorrectly
asserted zero elapsed virtual time. Its 32 ns assertion failure was a fixture
error, retained separately from this passed run.
[Host balance read](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/pocket_ic_server/src/pocket_ic.rs#L5526-L5546),
[fresh ingress nonce](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/state_machine_tests/src/lib.rs#L4392-L4419),
[automatic round time](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/state_machine_tests/src/lib.rs#L2991-L3033).

At **100,000 entries**, all 15 same-key cohorts have identical body instruction
counts and cycle debits from call 1 through call 32, across all three trials.
For native Map / HashMap / Vec, respectively, each call records body counts
**256,398 / 335,985 / 175,664** and cycle debits
**9,140,554 / 9,292,980 / 8,979,512**. The warmed inner-loop result from the
original benchmark therefore does not transfer to separate client messages.
Small cohorts do show minor first/later differences; the conclusion is not
that every instruction count is universally invariant across calls.

Cycle observations are complete-update **canister balance debits**, including
charged work outside the endpoint body, such as Candid decoding/reply work and
ingress charges. They are not whole-update instruction counters, elapsed-time
measurements or a cycle-to-instruction conversion. In particular, the 100,000-row
standard BTreeMap control consistently records **81,988 body instructions** but
**22,160,412 cycles**, versus stable Map **111,077 / 8,847,180** and native Map
**256,398 / 9,140,554**. No intervening canister execution explains this outlier;
its additional full-call cost remains unprofiled. These measurements do not
establish that allocator fragmentation, a particular page-fault count or Candid
alone causes it. Preserve the body and cycle results as distinct evidence.

The final exact-32 packet,
[`2026-10-18-101731`](../../archive/benchmarks/retained-results/2026-10-18-101731/report.md),
passes three controls at 100,000 entries with three identical trials each. Its
289-input guards match current inputs, all four artifacts still match 093804,
and the actual IC lifecycle gate passes again. The ordinary-loop case sends
`Operation::Get` with 32 copies of the same middle key and `repeat = 1`, using
the unchanged endpoint. Each native lookup therefore keeps its public `get`
admission; the enclosing root read scope is shared. There is no explicit lookup
warmup. The first-touch cost is included in each total below, then divided by
32 for the one-update column.

| Map, 100,000 entries | First update, one get | 32 separate updates, per get | 32 ordinary gets in one update, per get |
|---|---:|---:|---:|
| Native retained | 256,398 | 256,398 | 10,791.09 |
| Stable | 111,077 | 111,077 | 25,927.91 |
| Standard heap BTreeMap | 81,988 | 81,988 | 3,484.38 |

These are endpoint **body instructions per lookup**, excluding Candid decoding
and reply encoding. Exact one-update totals are **345,315 / 829,693 / 111,500**.
The retained gain combines amortized per-message memory tracking and one root
scope while retaining per-get checks; no exact fault-count attribution is made.
The distinct admitted-reader `GetBatch` control is also preserved: its retained
total is **284,552**. It is not substituted into the ordinary-get table. The
standard heap collection uses a different layout/algorithm, so these three rows
are application comparisons, not the same-algorithm near-heap gate. See the
[consecutive-call report](../2026-10-18-retained-map-access/consecutive-2026-10-18.md) for
the broader sequence and cycle evidence.

## First-touch probe and key-distance follow-up

The selected
[`102809 key-distance report`](../2026-10-18-retained-map-access/key-distance-2026-10-18.md)
adds same/near/far traces and explicit warm controls using the same original
Wasms. Four controls at 100,000 entries pass three trials: **192 isolated
samples and 1,536 consecutive updates**. This reviewer independently verified
all 289 source guards, current inputs, four original artifact hashes, positive
cycle-debit arithmetic and identical isolated samples across trials. Isolated
updates advance virtual time by 1 ns and 32-call sequences by 32 ns; there is no
intervening canister diagnostic. Actual IC lifecycle qualification passes again.

For standard heap BTreeMap, ordinary middle-key `get` costs **81,230 hot
instructions**. The existing `WarmGetBatch` endpoint, with just that one key and
`repeat = 1`, performs one untimed lookup then the same timed lookup: the second
hot interval is **1,230**, an exact **80,000-instruction reduction**. The same
lookup path and IC's pinned region tariff make this direct evidence of the
first-touch metering effect. It does not identify a faulting address, physical
RAM residency or disk I/O. The whole two-lookup body is **82,950**, including its
first pass, versus **81,988** for the ordinary one-lookup body; do not substitute
the warmed hot count for the full operation cost.

The populated map and runtime heap already exist before measurement. Ordinary
messages do not clear/rebuild them; the SDK resets the runtime allocation zone
only during binary startup/upgrade. Each new IC execution nevertheless starts
fresh access/dirty tracking. The IC has internal cumulative
[`InstanceStats`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/interfaces/src/execution_environment.rs#L31-L84),
but the inspected PocketIC 16 API does not expose page events around the
endpoint's body timer. Thus the measured differential is stronger evidence than
subtracting a guessed fault count from unrelated rows.

The near trace uses 32 contiguous ranks around the middle. The far trace selects
32 evenly spaced ranks over the full range and alternates low/high selected
ranks, including both endpoints (keys 0 and 199,998). Insertion order was
deterministically shuffled. These are distances in key space; actual node
addresses and physical proximity are unmeasured.

| Map | Near 32 in one call, body/get | Far 32 in one call, body/get | Far 32 separate calls, average body/get |
|---|---:|---:|---:|
| Native retained | 18,542.75 | 131,107.53 | 444,214.44 |
| Stable | 30,881.94 | 28,376.78 | 113,525.88 |
| Standard heap BTreeMap | 3,497.69 | 8,596.50 | 14,600.12 |
| Same native algorithm on heap | 13,715.03 | 101,279.69 | 345,073.94 |

All main-table one-call rows use ordinary public `Get`, preserving per-get
admission; first-touch cost and shared root scope remain in the divided body.
The native retained layout is substantially more sensitive to this far-key
trace than the stable encoding. Its same-algorithm heap control also incurs
large far-key costs, so that footprint is not unique to durable retention.

Body-only comparisons still omit material work. The far-32 complete-update
debits are **17,523,780 / 10,946,280 / 22,892,806 cycles** for native retained /
stable / standard heap, respectively. Standard BTreeMap's small measured body
therefore does not establish the lowest complete-update cost. One plausible
source of pre-touching is runtime allocator boundary metadata: temporary Candid
allocations/frees can read/write headers beside live tree nodes before the body
timer. The allocator uses bitmap-selected bins and constant neighbor coalescing;
there is no ordinary-call heap scan. This is a source-supported possibility,
not a profile identifying the cause of the outstanding full-call debit.

Explicit warm controls also preserve an encoded-stable anomaly: its one-key
first-pass interval is **21,083**, followed by **333,162** timed instructions.
The stable API's first-read helper and later native-memory-copy path differ, so
"second read is always cheaper" is not a valid general rule. These counters do
not independently establish an exact fault attribution. No SDK changes or
further profiling are required for the reported key-distance comparison.
