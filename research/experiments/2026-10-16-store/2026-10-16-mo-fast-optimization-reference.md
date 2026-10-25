# mo:fast as a reference for RSX optimization

Research date: 16 October 2026. This document records the mechanisms worth
learning from, the experiments they suggest, and the conditions under which a
performance comparison is meaningful. The objective is **RSX matching or beating
mo:fast on comparable workloads**, while keeping a useful rooted, upgradable
Store and concise application code. This is a target, not a measured result.

The [fresh matched cohort](../next/matched-mofast/README.md) now compares
persistent Map and Queue workloads on the same PocketIC 16 binary. It changes
the earlier archived comparison: some larger Map point intervals already favor
RSX, while construction and sequence loops remain expensive. Method counters
exclude runtime work before and after their interval, so these are not whole-call
ratios. The [next architecture experiments](2026-10-16-next-store-experiments.md)
record typed access, dense allocation, stable fetch and host/session trials;
several incremental proposals below have now been tested and rejected as the
next performance focus. Consult that decision alongside this mechanism reference.

This reference concerns shared Store, platform and generated-access machinery.
Collection algorithms are a later, separate variable. The earlier
[source investigation and native traces](2026-10-16-store-vs-motoko-fast.md)
record the pre-implementation RSX baseline; the
[completed benchmark report](../../archive/benchmarks/reports/bench-2026-10-16-154217.md) contains that
iteration's IC measurements. Changes being implemented after that baseline do
not establish a speedup through source inspection alone; require a dated,
matched benchmark report. Consult the current
[whitepaper](../../archive/docs/ver1/design/kernel.md) for delivered behavior.

## What actually runs

The performance-critical operations in mo:fast Map, Set, Queue and HistoryRing
use compiler plugins implemented as **OCaml generators that emit Wasm**,
operating on Motoko's managed values. Their public modules also contain ordinary
Motoko helpers. They are not Rust collection libraries hidden behind an FFI.
Map and Queue register with `runtime = None; imports = []`:
[Map registration](../../motoko_experiments/plugins/plugins/mutable-map/compiler/register.ml),
[Queue registration](../../motoko_experiments/plugins/plugins/queue/compiler/register.ml).
See also the
[Set generator](../../motoko_experiments/plugins/plugins/mutable-set/compiler/generator.ml)
and [HistoryRing generator](../../motoko_experiments/plugins/plugins/history-ring/compiler/generator.ml).
The Motoko RTS uses Rust for heap management, persistence, GC and other runtime
services; separate Rust-backed plugins, such as crypto implementations, have a
different execution path.

```text
Motoko source types + plugin invocation
  → compile-time plugin SDK and generator
  → specialized Wasm instructions / shared helpers
  → ordinary managed words, objects and arrays
  → RTS slow paths and collector when required
```

The SDK knows field types, field mutability, element types and available
comparison semantics before execution. It validates generated operations at
compile time. It can evaluate an argument once into a Wasm local and reuse that
local; it does not require a runtime schema lookup or a temporary argument
tuple for every operation. Shared helpers can use Motoko's common word
representation. This is not equivalent to monomorphizing every collection for
every possible application payload.
[SDK interface](../../motoko_experiments/comparator-sdk/src/codegen/plugin_codegen.mli),
[SDK implementation](../../motoko_experiments/comparator-sdk/src/codegen/plugin_codegen.ml),
[compiler integration](../../motoko_experiments/comparator-sdk/src/codegen/compile.ml).

## Where the inexpensive access comes from

| Mechanism in the inspected Motoko implementation | Useful RSX consequence |
|---|---|
| A slot contains a tagged scalar or a managed reference. Large values can stay behind existing references while a node moves its entries. | Avoid encoding or copying a large value just to search or rearrange its structural handle. Support both inline scalars and referenced payloads. |
| Array slots have a known word layout; generated code uses ordinary Wasm loads/stores. | Generate typed byte-field access and keep already checked structural blocks accessible for a bounded operation. |
| Private collection code maintains its representation; full `assertValid` traversals are explicit diagnostics. | Put static layout checks in derives/build tools and keep full validators in tests or explicit diagnostics. Preserve dynamic bounds and identity checks where needed. |
| A traversal can resolve an array once and retain a local cursor under the SDK's no-GC-safepoint contract. | Give collection authors scoped validity proofs; avoid resolving the same resource and allocation for every field. |
| Pointer writes use phase-dependent GC barriers rather than a durable descriptor revision for each word. | Combine related Store writes and publish the required mutation metadata once per defined operation or batch. |
| Ordinary allocation bumps a pointer within a partition. | Make common allocation and temporary workspace cheap, with explicit slow paths. Reclamation still needs a design. |

These are access-model differences, not evidence that every Motoko access is a
single load. Records have hash-ordered layouts and field lookup can search from
a compiled lower-bound index. Mutable record fields add a `MutBox`. Objects
carry forwarding information; bounds, option presence, overflow and collector
barriers remain runtime concerns. The SDK does not simply delete all checks.
[Value representation](../../motoko_experiments/comparator-sdk/rts/motoko-rts/src/types.rs),
[compiler record/array access and barriers](../../motoko_experiments/motoko_sha/src/codegen/compile.ml).

The no-safepoint rule is explicit in the
[SDK contract](../../motoko_experiments/comparator-sdk/src/codegen/plugin_codegen.mli).
It permits compiler-owned array cursors during synchronous generated operations,
including allocations that obey that contract. It does not permit arbitrary
references across an asynchronous suspension. IC execution time slicing is not
a Motoko GC safepoint and is not an application-level commit boundary.

### Two operations, without algorithm details

For a Map lookup, generated code reads the root reference, selects an ordering
path, reads node metadata and key slots, follows a child reference, and returns
the selected value. It does not first serialize or copy each node into a fresh
byte vector. Comparator specialization preserves the declared ordering;
arbitrary comparators retain a callback path.
[Map generator](../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml).

For a Queue push into an existing nonfull chunk, code reads the back chunk,
stores one element word, and updates packed position/count and total size.
Allocation and chunk reuse are separate paths. The useful lesson is how little
shared machinery a tiny mutation needs, independently of which queue or tree
algorithm wins.
[Queue generator](../../motoko_experiments/plugins/plugins/queue/compiler/generator.ml),
[Queue contract and explicit validator](../../motoko_experiments/plugins/packages/fast/src/Queue.mo).

## What persistence and GC contribute

Enhanced orthogonal persistence retains Wasm64 main memory under a controlled
runtime layout. Persistent metadata identifies the stable actor root, stable
type descriptions and collector state. Startup restores the runtime's view of
that state. Generated IC lifecycle hooks perform restoration and compatibility
work even when application authors write no explicit pre/post-upgrade hooks.
[Persistence design](../../motoko_experiments/motoko_sha/design/OrthogonalPersistence.md),
[persistent metadata](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs),
[actor-body upgrade trace](../../archive/background/motoko-actor-upgrades.md).

The saved signature describes the stable root's **types** and their reachable
type definitions. It is not a hash of every live object or an object-graph scan
on each lookup. On upgrade, runtime code compares the saved source contract with
the new binary's expected contract before interpreting incompatible data.
The IC invokes its ordinary lifecycle exports; it does not understand Motoko
schemas or invoke a separate schema-aware service.
[Compatibility implementation](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs).

Normal allocation has a cheap partition-local bump path, with separate handling
for partition changes and large allocations. Unreachable objects are reclaimed
later by incremental GC. Dropping a Map root can therefore be cheap at the point
of detachment without making eventual collection free. Collector phase persists
across upgrades; transient fast flags must be synchronized with that durable
state at startup.
[Partitioned heap](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental/partitioned_heap.rs),
[incremental collector initialization](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental.rs).

RSX can adopt scoped access, generated layouts and cheap common allocation
without adding a general collector. It must continue to account for attachment
multiplicity, detachment, retirement and eventual reuse. A transient Rust `Rc`
does not make an otherwise detached durable module live. A borrowed byte view
must not outlive the allocation proof behind it. Copying only Motoko's bump
allocator would postpone this work indefinitely and leak reusable capacity.

Similarly, copying the retained heap layout does not make ordinary Rust
`Vec`, `String`, native references or function pointers upgrade-safe. A typed
retained representation is an option to investigate, but its allocation,
relocation, initialization and schema rules must be explicit. Motoko controls
all of these through its compiler and runtime.
[Linker initialization](../../motoko_experiments/motoko_sha/src/linking/linkModule.ml),
[transfer limits](../../archive/background/motoko-and-fast.md).

## The RSX comparison to keep in mind

The baseline RSX path is a checked byte store: resolve a resource, validate a
block allocation, fetch or lend bytes, decode selected data, then write payload
and publication metadata. The required checks protect real invariants. For
example, an old allocation header can remain inside a larger reused allocation;
matching its old generation alone does not prove that it is still a live block.

The opportunity is to establish a fact once for a valid scope and carry its
proof, or maintain cheaper authoritative metadata. It is not to turn a checked
handle into an unchecked offset. The
[baseline investigation](2026-10-16-store-vs-motoko-fast.md#shared-costs-underneath-collections)
traces repeated descriptor/block work, temporary allocation, full metadata
publication, stable-capacity calls and whole-module decode.

Several distinctions matter when deciding what to optimize:

- Scalar keys and values create no durable resource edges; root attachment and
  resource-lifetime machinery still apply. Their large baseline overhead cannot
  be assigned to payload-graph traversal or replacing GC.
- Services are bound at startup, but the SDK reopens HostedStore for each root
  access scope. Fixed anchor/root checks are separate from loop costs; there is
  no global resource scan on ordinary calls.
- A retained-memory backend can lend bytes. Stable memory exposes a copying
  system API, so its equivalent is bounded reads and reusable scratch, not a
  Rust reference directly into stable memory.
- Map lookup and mutation have different allocation paths. The baseline lookup
  copies structural nodes but decodes keys directly; per-key owned byte vectors
  occur in mutation loading. Do not attribute that mutation work to every lookup.
- A native allocation count identifies work. It does not measure the Wasm
  allocator's free-list search or its IC instruction cost.

## Experiment ladder

Each rung should expose a shared primitive usable by Cell, sequences, trees and
future structures such as an R-tree. Keep structure-specific work above that
primitive. The order is a way to isolate causes, not a requirement to preserve
an inferior prototype if a better representation becomes clear.

| Experiment | Evidence to collect | Acceptance beyond a lower counter |
|---|---|---|
| Cache stable capacity for an exclusive host lease; project only needed descriptor fields; remove irrelevant cache invalidations. | Stable API counts, descriptor reads, small-scope instructions. | Successful growth updates capacity; failed growth leaves it correct; reopening and query snapshots remain valid. |
| Make tiny access scopes cheap: inline common cache entries, bounded workspace, fixed-size encoding and reusable stable scratch. | Cell and existing-chunk sequence counts; allocation count/bytes; nested reads; peak scratch. | Bounds remain enforced; nested callbacks cannot overwrite borrowed scratch; large workloads do not regress from unbounded linear cache search. |
| Replace repeated allocator-topology validation with explicit live-allocation authority. | Metadata reads for cold/warm blocks; allocation/free cost; persistent metadata size. | Stale interior headers, same-offset reuse, wrong owners, group/control allocations and retirement all obey the new authority. |
| Batch payload changes and narrow descriptor publication under exclusive access. | Writes/bytes and revision increments for Cell, sequences, Blob and trees. | Revisions invalidate cursors at the promised boundary; no journal/undo layer; no essential write deferred to `Drop`. |
| Borrow retained structural bytes; fetch bounded stable windows; decode only needed fields/keys. | Index versus selected-value reads; temporary allocation; hit/miss/split/replace cases. | Variable-size and malformed values, alias restrictions, initialization and stable scratch lifetimes remain correct. |
| Generate module-field projections from the memory contract. | Ordinary app calls with multi-field records, scalar and collection selectors, handle replacement. | Same exact-version and owner boundaries; access observes the current selected field rather than a stale startup copy. |
| Improve the transient allocator and common persistent allocation paths. | Fragmented small-object churn, realloc copying, allocation/free steps, exhaustion. | Alignment, coalescing, reuse and surviving services/futures remain valid; no blanket arena reset per message. |
| Establish a richer resource/block operation capability if repeated lookup remains material. | One-resource and multi-resource operations, nested module workloads, invalidation counts. | Internal allocation/graph mutation cannot invalidate cached mutable metadata silently; incompatible reentry is prevented. |
| Inspect optimized Wasm and try additional code generation only for a demonstrated remaining cost. | Loads/stores, copies, indirect calls, helper boundaries and metered IC results. | A derive, typed accessor or compiler/Wasm transform proves its layout assumptions; no persisting arbitrary Rust ABI layouts. |

An implementation may combine several rungs. A combined speedup
does not establish each component's contribution. A whole Map mutation can also
contain multiple batches: one revision per batch must not be reported as one
revision for every complete insertion, split or deletion unless verified.

Use the existing
[codec capabilities](../../../ver1/crates/cdk-rsx-store/src/codec.rs) before inventing
an alternate codec: fixed-size encoding, encoded comparison and static leaf
knowledge already express useful specialization. Compile-time knowledge cannot
prove a saved allocation's current generation or the current number of aliases.

## IC locality must be measured at the right layer

A Wasm/stable growth page is 64 KiB. It is not a promise that every small read
copies 64 KiB into the application. Stable range copies, OS pages, tracked mapped
regions, dirty regions and collection node sizes are different units. The
inspected replica also has a first-access stable-read path whose cost can differ
from rereading an already accessed range. See the pinned
[IC memory investigation](../../archive/background/ic-execution.md) for the implementation and caveats.

This makes two opposite hypotheses worth testing: coalescing small structural
reads can avoid repeated call/check work; reading an entire node can copy bytes
that no search needs. Compare both on retained and stable backing. Also measure
scratch destinations and allocator/descriptor pages: perfect value placement can
still have expensive metadata traffic. An optimization that spreads tiny
metadata updates over more tracked regions may lose despite fewer byte writes.

Use separate fresh messages for independent-query measurements. Repeated calls
inside one scope deliberately measure a warmer state. Queries do not commit
application cache fills for future independent requests. Native range counters
are useful logical-access diagnostics, not observed page faults or disk I/O.

### Phase-one finding: request counts and region footprint can diverge

The first implementation pass reduced logical requests substantially without
reducing the source-region footprint in the existing native locality fixture.
That fixture alternately grows three maps to 10,000 entries each, then performs
32 separate read scopes over an already-open Store. These are matched native
fixture results, not the single-map IC benchmark:

| Hit workload | Read requests, before → phase one | Distinct requested 64-KiB source regions across all probes | Sum of per-probe distinct 64-KiB source regions |
|---|---:|---:|---:|
| Shared placement, 16-byte values | 2,432 → 512 | 40 → 40 | 175 → 175 |
| Affinity placement, 16-byte values | 2,432 → 512 | 39 → 39 | 190 → 190 |
| Shared placement, 1,024-byte values | 2,240 → 562 | 113 → 115 | 261 → 264 |
| Affinity placement, 1,024-byte values | 2,240 → 584 | 87 → 89 | 244 → 249 |

Sources: [before locality CSV](../../archive/artifacts/2026-10-16-store-fast/locality/summary.csv),
[phase-one locality CSV](../../archive/artifacts/2026-10-16-store-implementation/locality/summary.csv),
[diagnostic source](../../../ver1/crates/cdk-rsx-bench/src/bin/locality.rs).
Role counts overlap: allocation headers are metadata in the same regions as
index/value payloads. Do not add metadata, index and value region counts or
interpret all metadata regions as separate bitmap pages. These counters also
omit transient scratch, stacks, compiler/runtime metadata and actual replica
tracking. A region union is not an observed charge.

The archived IC cohort motivates investigating this distinction. A retained
Map's 32-hit loop changed from 75,697.4 to 56,417.2 instructions/operation at
10,000 entries, and from 204,044.1 to 173,943.2 at 100,000 entries. Phase-one
retained Deque indexed reads also grow from 31,833.3 to 137,850.3 between those
sizes. This is evidence of a remaining size-dependent cost, not attribution of
that cost to page tracking or one extra tree level.
[Frozen Map results](../../archive/benchmarks/results/2026-10-16-163407/map-after.json),
[frozen collection results](../../archive/benchmarks/results/2026-10-16-163407/collections-after.json).

In phase one's format 6, each 1-MiB data arena has a 12-KiB metadata prefix.
The new 512-byte live-start bitmap occupies the existing prefix at offset 8,256;
the arena stride remains 1 MiB + 12 KiB. A read can therefore consult authority
metadata far from its block, even after replacing many buddy-tree reads with
one bitmap read. The bitmap did not add another 12 KiB to every arena.
[Frozen source archive](../../archive/artifacts/2026-10-16-store-implementation/phase1-source.tar.gz),
[source manifest](../../archive/artifacts/2026-10-16-store-implementation/phase1-manifest.json).

Candidate shared-layout experiments include packing read-hot liveness metadata
separately from allocator-only buddy metadata, or grouping it with descriptors
that a call already touches. At this geometry, 128 packed 512-byte bitmaps fit
one 64-KiB region and describe 128 MiB of payload arenas, before directory and
alignment overhead. This is a packing calculation, not a predicted speedup.
Measure the additional indirection, destination writes, capacity reservation and
failure handling. Do not introduce two independently authoritative bitmap copies.
Any cache must remain coherent across allocation/free/reuse and rollback.

Other candidates are a compact hot/cold split of allocation metadata, denser
control/slab placement and a scoped validated access capability. A cold header
already beside the selected payload may have little marginal region cost;
moving it elsewhere can lose. Conversely, central metadata for stable arenas
can consume retained capacity and add a retained-region dependency. Evaluate
these as Store-wide policies with both backings and nested modules, before
changing individual collection algorithms.

### Same-binary probe: first and repeated access behave differently

A standalone wasm64 probe subsequently qualified the region-cost hypothesis on
the exact phase-one PocketIC 16 executable, hash
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
It makes volatile retained accesses and eight-byte stable calls, using committed
nonzero values, an already-touched scratch word, independent update messages and
paired counter-0 intervals. All 378 calls verified their values; all 126 cases
had identical counters/checksums across three trials.
[Probe source, protocol, results and limitations](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md).

Matched first-versus-repeat differences measured **80,000 instructions per
distinct 64-KiB retained read region** and **160,000 per initially untouched
write region**. Writing after reading a retained region incurred another
80,000 relative to the warm-write control. These are observed differences for
this binary and setup, consistent with the inspected October IC source model;
the binary's exact source revision/configuration remains unestablished.

Stable reads have a crucial asymmetry. Reading eight bytes once from each of
64 distinct source regions cost **4,909 instructions total**; repeating those
reads in the same execution cost **5,124,909**. With 4-KiB stride, the first
pass still cost 4,909 and the repeat cost 324,909 for four regions. A single
stable read was 310, followed by 80,310 for the repeat. This agrees with the
inspected first-access helper that can read a requested PageMap slice without
mapping the native stable source region. It is not a general stable-read tariff.
The same-address multi-read case mixes both paths within its first interval.

This establishes a mechanism worth testing in Store, not an attribution of its
current benchmark gap. Cold `raw_block` reads an allocation header, while
`with_read_bytes`/`with_bounded_block_bytes` subsequently fetch the payload.
Arena magic and liveness reads add other source ranges. Header and payload can
overlap the same source OS page, turning a later read into the more expensive
path. Cached proofs, earlier accesses and other blocks may already have paid
that region cost. The existing logical-range CSV lacks the complete ordered
execution trace needed to distinguish these cases.
[Store access implementation](../../../ver1/crates/cdk-rsx-store/src/storage.rs),
[IC stable-read paths](../../archive/background/ic-execution.md#native-stable-memory-still-has-copying-semantics).
More precisely, an offset-zero payload starts 96 bytes after a 256-byte-aligned
header, so their initial bytes share a 4-KiB page. Arena magic and live bits
occupy different 4-KiB pages: their first separate reads do not establish a
repeat-source access merely because they lie in the same 64-KiB region.
Repeated bitmap reads and other prior accesses require their own trace.

The next controlled experiments should therefore:

1. Compare a bounded combined header/payload fetch with separate fetches on
   fixed-capacity blocks, preserving all liveness, owner, generation and range
   validation before exposing decoded data. Test first, repeated and already
   mapped source ranges, not only one fresh block.
2. Compare narrow metadata reads, a coalesced metadata window and dense authority
   placement. Record source OS-page overlap and order as well as 64-KiB unions;
   a smaller call count alone cannot predict the stable path taken.
3. Compare single and repeated collection operations in one scope, fresh scopes
   in one execution and separate messages. Separate Store-cache reuse from IC
   source mapping; measure preparatory work outside the loop in the body total.
4. Sweep bounded scratch/window sizes with destination tracking, copy bytes,
   peak workspace and invalidation costs included. A full 64-KiB cache is a
   candidate, not a free win. Keep retained lending separate from stable copies.

Run these beneath multiple structures. The probe does not justify changing a
Map algorithm, skipping a handle check or imposing a new layout without a
matched Store experiment.

## Semantic equivalence and measurement gates

Before calling an optimization equivalent, require:

1. The same key ordering and compare-equal replacement rules, return-old versus
   discard-old semantics, sequence identities and overflow behavior. For example,
   mo:fast Map replaces both key and value on compare-equal insertion. A
   `contains` probe is not a value-fetch benchmark.
2. The same observable ownership behavior: nested modules, repeated aliases,
   move/detach/reattach in one outer scope, and eventual disposal after losing
   the last durable attachment. Include handles in values, not only scalars.
3. No access through stale/reused/retired/wrong-owner handles; no view across
   incompatible mutation, await or upgrade; correct cursor invalidation after
   each promised mutation boundary, including generation/revision exhaustion.
   Preserve invalidation before each public mutation returns; batching internal
   writes must not postpone it across calls.
   Exercise two field replacements in one message as well as restoration after
   upgrade. A stronger rule may be changed deliberately, but report the changed
   contract rather than hiding it in a fast path.
4. Root schema checks and explicit conversions still reject an incorrect source
   contract before interpreting it. Upgrade and trap recovery must pass on the
   actual newly built wasm64 artifact, not only native tests. Inject traps
   between payload, liveness and metadata publication. A trap relies on IC
   rollback; a returned error does not. Reject business errors before writes and
   preserve the Store contract that persistent mutation failures trap.
5. Every published readable byte is initialized. Allocation failure and low
   memory leave a defined outcome. Detached cleanup is charged somewhere, with
   bounded progress and adequate temporary capacity.

For performance claims, retain three distinct views:

| Measurement | What it can establish |
|---|---|
| Native structural trace | Requested logical ranges, bytes, allocation events and publication counts under a stated fixture. |
| Metered IC operation loop and surrounding body | Wasm execution costs for a stated scope/batch, including or excluding Store opening as explicitly recorded. |
| Sustained whole-message workload with cleanup/growth | Whether savings survive endpoint work, memory pressure, GC or explicit reclamation, and the chosen execution environment's end-of-message charges. |

Pin source and dirty-source hashes, compiler/toolchain, final Wasm artifact,
PocketIC server, subnet settings, workload seeds, batch sizes and counter
boundaries. Run the same key/value representations and operation counts where
the systems permit it. Record setup, output materialization, first/repeated
access, successful/missing lookups and random/sequential orders separately.
Sample multiple runs and report variation alongside medians; do not claim a
small win from one noisy result.

Track live allocation, cumulative allocation, reserved/high-water memory,
temporary peak and deferred cleanup separately. Compare steady state after
equivalent cleanup as well as the foreground operation. A growing cleanup
backlog is not a sustained throughput win. Include single calls and batches,
small structures and 100,000-entry structures, interleaved modules, large values,
handle-bearing values and upgrade/reuse cycles.

Historical mo:fast results are useful targets, not a controlled head-to-head.
The imported Map cohort used a recorded compiler source `92b1bde`, a dirty
checkout, PocketIC 10, method-local maps and a counter-1 interval that includes
RTS-stat reads. The current RSX cohort uses PocketIC 16, actor-root-attached
storage and counter-0 intervals. Point setup, Set distributions and Ring batch
sizes also differ. The compiler version banner alone does not identify its
actual source. Do not relabel those ratios as a newly matched run.
[Harness boundaries](../../../bench/README.md#archived-mofast-reference),
[Imported Map provenance](../../../bench/reference/mo-fast/import.json),
[verified source/archive hashes](../../archive/artifacts/2026-10-16-store-fast/external-source-provenance.json).

## Source scope and design freedom

Source observations use plugin checkout
`d635e59a6dcb23f0ca7a89ddc12b6ec93845e1b3`, main Motoko checkout
`9f6ebeedc547e389a0529b4c91442e46b88fcbe0`, and the comparator SDK source identified
in the linked provenance. The imported Map generator matches the inspected
generator byte-for-byte; the archived SDK hashes were checked separately.
This does not imply that every archived collection cohort used all current
generator details. Neighbor repositories remain read-only.

The useful goal is a better Rust Store informed by these mechanisms, not a
line-by-line imitation of Motoko or a fixed collection layout. Typed retained
layouts, shared slab allocation, richer derives or a compiler/Wasm pass remain
valid experiments if simpler Rust primitives cannot reach the target. A changed
ownership or iterator contract can also be evaluated explicitly. Keep the root,
opaque-module and upgrade experience coherent, and judge each alternative on
the semantics and measurements above.

RSX is an unreleased prototype. Replace superseded APIs, layouts and runtime
paths directly; do not retain adapters or duplicate implementations to support
an abandoned iteration. Frozen benchmark inputs are evidence, not a requirement
for production compatibility.
