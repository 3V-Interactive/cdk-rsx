# Motoko tracing mechanisms transferable to RSX

Source-only review; no collector implementation or new build. Origin remains
unselected, and its further qualification stopped when the user requested a
heap-only HRRT experiment. The recommendation below concerns SDK design, not a
claim that an existing workload has already been qualified with tracing.

## Source identity

Primary local source is read-only
`/srv/shared/code/motoko_experiments/motoko_sha`, commit
`9f6ebeedc547e389a0529b4c91442e46b88fcbe0`. The saved Motoko callback-coverage
receipt reports this compiler revision. The older `/srv/shared/code/mot_comp`
checkout at `b93f048c8b261e374daab0bb0d4e7f9f2d4b725a` was only structural
evidence when the exact revision was unavailable; it must not be described as
the measured compiler. Compiler revision reporting plus this source review is
not a reproduction of the compiler binary. Source paths below refer to 9f6e.

The [official EOP description](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/orthogonal-persistence/enhanced/)
confirms retained main memory, compatibility admission and incremental GC as
separate mechanisms. Local source supplies the detailed findings below.

## Concrete costs and representations

* `src/codegen/compile.ml`, `Tagged` (~1890–2140), `Object`, `Arr`: objects
  carry a tag and forwarding word (16 bytes). Arrays and blobs add a length
  word (24-byte header). The partition allocator bumps its current pointer;
  slow paths grow memory or choose another partition. Ordinary array access
  resolves a forwarding word, checks dynamic bounds, then loads a field. It
  does not resolve an RSX owner/serial/resource descriptor or count an alias.
* `Tagged.write_with_barrier` (~2115) tests the generated `__running_gc`
  global. While paused it directly stores. During collection the RTS
  pre-write barrier marks the **old overwritten target**, then stores the
  forwarded new value. This is snapshot-at-the-beginning (SATB), not a
  remembered-card generational barrier. Scalar fields proven unable to hold
  pointers omit that barrier. Initialization stores do not remove old edges;
  a post-allocation barrier publishes the fully initialized object.
* `gc/incremental/barriers.rs` and `incremental.rs` (~353–460): active-cycle
  allocations are conservatively marked. During pointer update, a new
  allocation can require visiting all its pointer fields. Thus allocation
  and active barriers are not universally free or constant in payload size.
* `visitor/enhanced.rs`: a generic tag dispatch scans tagged `Value` words
  for records, arrays, closures and variants. There is no per-record pointer
  bitmap. Blob/text/principal payloads contain no pointers and are skipped.
  Assigning an immutable blob/array reference shares it; it does not clone
  its bytes. New serialization, array construction or blob copying still
  costs allocation and copying.
* `gc.rs` selects incremental GC in this revision. `remembered_set.rs`
  existing in the tree does not make this collector generational. The older
  b93 source had separate feature-selected collectors; do not mix them.

## Roots, incremental progress and KEEP

`gc/incremental/roots/enhanced.rs` enumerates six root locations: static
variables, continuation table, saved stable actor, stable type-data blob,
type-offset blob, and Region0. Dedup and migration-list roots are additionally
visited. Compiler-generated static roots and continuation-table globals are
reinitialized on upgrade; they are not arbitrary preserved Rust globals.
Suspended language computations are rooted heap closures in the continuation
table. Shared update/callback cleanup and timer/heartbeat cleanup schedule GC;
ordinary query cleanup does not commit collector progress.

`persistence.rs` (~40–78) persists the saved actor and type descriptor, plus
`incremental_gc_state`. Its `State` (`gc/incremental.rs:146`) includes phase,
partition heap, allocation counter, mark stack state, partition/object iterator
and scheduling statistics. Mark-stack tables are collector-private heap blobs,
not ordinary strongly scanned arrays. Resuming a KEEP does not restart a
whole-heap mark: `initialize_incremental_gc` restores the generated running-GC
flag from the saved phase before ordinary barriers execute. Changing these
runtime layouts requires admission by their persistence format version.

GC knows the persistent generic object layouts from tags. Upgrade compatibility
is a separate check: `persistence/compatibility.rs` stores Candid type data and
relative offsets in two relocatable blobs. Absolute-address tables are rebuilt
temporarily and are valid only until a GC increment. These are not persisted
machine-code visitor addresses. The compiler reconstructs the actor wrapper
from stable fields after compatibility admission; code changes do not require
persisted function indices to describe old records to the collector.

`array_slicing.rs` visits arrays in 128-element slices, saving progress in the
array tag and worklist. Mark/evacuate/update phases have persisted cursors.
The five-million increment limit is **synthetic work units, not IC instructions**.
Whole record/closure scans, whole-object evacuation copies, weak-reference
completion and phase-planning loops prevent treating it as a hard bound on
every individual operation. Objects above the 64-MiB partition size are not
moved; smaller large objects can still incur a whole-object copy. A new RSX
collector needs explicit budgets for every unbounded collection/page traversal.

Region objects trace only their heap mapping vector (`TAG_REGION` visitor).
Raw stable-memory bytes are not a 500-GiB managed object heap. RSX encoded
stable collections that contain ResourceIds need their own bounded typed
visitor; raw page capacity is not a reason to scan all stable memory per call.

## Minimum useful transfer

Prototype **nonmoving resource tracing**, retaining opaque full ResourceIds,
domain admission and statically selected layouts. Generate precise reference
visitors for native slots and resumable collection cursors; skip pointer-free
bytes. Persist mark epoch, gray worklist, collection cursors and sweep position.
Use one specified barrier protocol: SATB must shade overwritten references
before mutation. Merely dirtying a source after deleting its old references is
not a SATB proof. A pointer replacement need not sort a multiset, update incoming
counts, allocate outgoing trie edges or maintain reverse lists. Sweep reclaims
unreachable resources in bounded slices instead of recursively releasing edges.

This targets concrete current work in `Retained::ReferenceChanges::apply`
(visit/sort/net changes then retain positives before release negatives),
`storage/graph.rs::retain_resource` (descriptor checks, multiplicity, trie and
optional reverse links), and scope disposal/reclaim. It is not a promise to
remove allocation, tracing or dynamic admission costs. Retain the existing
compact unboxed native layouts rather than copying Motoko's tagged words or
moving raw Rust pointers. Its `allocator.rs::EphemeralAllocator` explicitly
requires all temporary Rust pointers to be discarded before a moving increment.

The root contract must be explicit. Today transient services do not pin data,
and scope finalization logically retires the last detached disposable resource
before bounded physical reclaim. Pure tracing delays that decision. User
authorization permits replacing the SDK model: a scoped root/field-path access
capability with newborn construction loans is a clean candidate, rather than
silently treating every owned Rust handle/future as a strong Motoko root.
Admission, domain/serial checks and RRT-visible alias/recovery behavior still
need proof under that new contract. No old weak-handle test should be hidden or
claimed unchanged without defining the replacement semantics.

First proof should compare constant-sized pointer replacement, aliased
populated collections, cycles, large pointer-free blobs, detached construction,
bounded page/object cleanup, native rollback and KEEP during every collector
phase. Measure total work through final collection and memory high-water, not
only the cheaper mutator. Moving compaction, generational nursery policy and
cross-language heap-root discovery are unnecessary for that initial decision.

## Origin checkpoint when this lane stopped

Frozen candidate `639843aa` remains separate from selected `623f8d6b`.
Chat exact work passed (79,920 commits, 9,037 evictions, empty tails): whole
instructions −4.863511%, ordinary cycles −2.810969%, same 129 feed-plus-drain /
9 drain rounds; ordinary all-load mean increased 0.3125 ms. Logical Wasm-memory
growth fell 82 MiB; that is not a measured live/resident-heap reduction.

Four short exact work also passed (1,920 workflows, 59,400 visits, 18,000
deliveries, 2,760 blocks, 36,000 frames, empty tails): whole instructions
65,729,539,381 → 65,368,524,014 (−0.549244%); ordinary cycles −0.679232%;
20 → 18 feed-plus-drain rounds, 421 → 401 physical batches. Both arms matched
ordinary/observer placement. Canonical build took 122.706 s. Current output
reservation/CLI guards changed only the host packaging pins; the failed old-pin
preflight and reviewed adaptation are preserved. No origin lifecycle or further
heavy qualification was launched. Main raw evidence remains under
`rrt/tmp/perf-round4/origin-{chat*,fourcans*,short-candidate-*}`.
