# Implementation fit review

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed `memorywhitepaper.md` and `trace-spec.md` against current source at
`31e72b6d`. This is a source/design review, with no builds or IC execution.

**Assessment:** the proposal fits the current module/ownership model if physical
placement remains below resource identity. Reuse the existing typed collection
loans and ownership machinery. Shared cross-resource region allocation is new
work; current allocation groups are not already that mechanism. Simulation can
proceed, with the accounting and lifetime assumptions below explicit.

## Implemented versus proposed

| Area | Current implementation | Proposed extension / limit |
| --- | --- | --- |
| Allocation locality | Resource-qualified groups, separate free fragments, demand refills of 1/4/16/64KiB. [placement.rs](../../../../ver1/crates/cdk-rsx-store/src/storage/placement.rs#L131) | A domain spanning independently owned resources; absolutely aligned regions. A current group is explicitly not an IC region. |
| Native collections | Packed B-tree nodes in three height pools; growing segments capped using `(65536-64)/stride`; indirect values in private slots under the same collection resource. [map.rs](../../../../ver1/crates/cdk-rsx-collections/src/retained/map.rs#L25), [indirect.rs](../../../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs#L1) | Reuse algorithms/direct links; do not assume a segment or its separate value slots fit one charged region together. |
| Small allocation reuse | Resource-owned 4KiB slabs, size-class controls, reused slots initialized before publication. [pool.rs](../../../../ver1/crates/cdk-rsx-store/src/storage/pool.rs#L229) | Shared physical backing with separate ownership and mixed lifetimes. |
| Read-hot metadata | Packed authority bands and descriptor caches; separate persisted resource descriptors. [storage.rs](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L814) | Decide which controls stay central versus local, counting both paths. |
| Direct access | One typed root/arena admission followed by private collection offsets; growth occurs outside loans. [map.rs](../../../../ver1/crates/cdk-rsx-collections/src/retained/map.rs#L1630) | Keep this path. A new region directory need not become a lookup on every node/field. |
| Ownership/reclaim | Exact reference multiplicities, additions before releases, touched-resource finalization and bounded retired-resource cleanup. [retained.rs](../../../../ver1/crates/cdk-rsx-store/src/retained.rs#L210), [storage.rs](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L3850) | Placement alone neither replaces this graph nor supplies a new collector. |
| Module/root upgrades | Compiled contracts, saved generations, replayable bounded conversions and alias preservation. [module.rs](../../../../ver1/crates/cdk-rsx-store/src/module.rs#L106), [upgrade.rs](../../../../ver1/crates/cdk-rsx-store/src/module/upgrade.rs#L25) | Region geometry and allocator continuation state need equivalent admission/restart rules; this is not yet implemented. |

## Alignment and physical cost

Current alignment guarantees are narrower than the proposed 64KiB alignment:

- Ordinary block **offsets** are 256B-aligned; their payload starts after a 64B
  header. This is not an arbitrary typed-pointer alignment guarantee.
  [storage.rs](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L31)
- Buddy/slab alignment is relative to arena data, not absolute Wasm zero.
  [pool.rs](../../../../ver1/crates/cdk-rsx-store/src/storage/pool.rs#L337)
  The Store prefix and authority/buddy bands participate in the final address.
  A nominal 64KiB allocation can cross a charged boundary.
- A new region policy must calculate payload alignment after its header, include
  padding in capacity, and check `payload_offset + initialized_extent` against
  the region boundary. Do not round every stride to a hardware cache-line size;
  use the compiled required alignment. Large objects may span regions.
- Heap addresses and stable offsets have separate origins. Stable memory cannot
  inherit retained Rust slice loans merely because its offsets are aligned.

Useful current-style accounting parameters are below. They describe current
geometry, not requirements for the proposed allocator:

| Physical item | Current cost |
| --- | --- |
| Ordinary allocation | 64B header; total rounded to a power-of-two class with a 256B minimum; maximum payload `1MiB - 64B`. [storage.rs](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L974) |
| Private pool | 4096B backing = 64B allocation header + 64B slab metadata + 3968B slot area. Slot stride rounds to 8B, minimum 64B; final tail slack remains. A size-class control has 64B payload in a minimum 256B allocation. [pool.rs](../../../../ver1/crates/cdk-rsx-store/src/storage/pool.rs#L14) |
| Resource descriptors | 64 rows × 240B = 15,360B payload, plus header/class slack: a 16KiB backing allocation. [storage.rs](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L3474) |
| Allocation group control | 144B payload, fitting a 256B allocation including header. [placement.rs](../../../../ver1/crates/cdk-rsx-store/src/storage/placement.rs#L51) |
| Store authority/buddy band | Per 32 × 1MiB arenas: 16KiB live-start bits + 256KiB buddy tables. The Store also has a 512B prefix; these are separate from payload. [storage.rs](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L799) |

Initialization, reuse clearing, descriptor/occupancy updates and trimming touch
memory too. Central controls are not free because they are small. Conversely,
reserved capacity is not all accessed: charge the actual ranges touched by the
declared allocation algorithm. Returning free extents does not shrink Wasm
memory or erase its high-water allocation.

## Cross-resource safety and upgrades

1. Current block lists, group membership and reclamation associate allocations
   with one resource. A shared region must remain allocator-owned backing with
   independently admitted occupant ranges. It cannot simply become one module's
   block while sibling modules acquire its authority. Keep stale incarnation,
   bounds, owner and revision rules; proximity conveys none of them.
2. Release a dead occupant without resetting a live neighbour. Preserve exact
   alias/reference accounting and initialize reused bytes. Existing edge-first
   retirement is reusable; freeing a whole backing region requires separate
   occupancy proof. Domain lifetime is not object lifetime.
3. Private collection offsets remain valid only along the current admitted
   resource/path. Keep backing nonmoving and end all byte loans before growth,
   callbacks, lowering or ownership reconciliation. Do not repair this with a
   universal per-load directory or a reachability scan.
4. Module converters remain typed and local to their own schemas. The kernel may
   update shared allocator metadata; a child converter must not inspect sibling
   business state. During conversion source and target allocations can coexist,
   and aliases can keep source storage alive. Model that peak separately.
5. Persist occupancy/free-list and conversion progress needed across restart;
   validate interpreting geometry before casting. Existing module conversion is
   deterministic bounded replay, not a saved Rust stack. A performance-only hint
   need not change business schema, but a changed saved allocation interpretation
   must change its compiled format contract. No old-kernel reader is required
   for this unreleased redesign.

## Changes the draft/model should make explicit

- **Fix the minimal policy surface before comparing results:** how an allocation
  selects an available region, which control/directory bytes it reads/writes,
  and how a full/empty region changes those structures. Count fallback and
  metadata growth, not an ideal constant-cost global table.
- **Specify initialization semantics in the trace contract.** `alloc` currently
  says size/lifetime but does not say whether payload bytes are initialized. The
  placement model should charge mandatory allocator/header work; the generator
  should emit semantic payload initialization/copies. State whether a
  current-style proxy additionally zeroes full reusable capacity, avoiding a
  second charge for the same initialization.
- **Make alignment a property of the actual payload address.** Add cases with
  nonzero heap prefixes, awkward headers, over-aligned slots, near-64KiB objects
  and partial reads crossing a boundary. Equal sizes do not imply equal touched
  sets.
- **Do not double-count ownership controls.** Workload logical resource/index/
  queue objects and allocator physical directory/occupancy objects must have
  distinct identities. Retain in-flight aliases, saved results/history and
  delayed ACK lifetimes. A logical `free` means no remaining owning alias.
- **Scope conclusions:** the current-style policy is a proxy, heap simulation
  does not prove stable/lifecycle support, and fixed-trace savings do not predict
  throughput once budget-driven execution packing changes.

## Developer experience

Keep ordinary constructors and typed views usable without hints. Offer optional
opaque constructor/composition affinity, propagated through generated bindings;
avoid public numeric region IDs, explicit allocator plumbing on business calls,
or field annotations for facts a collection already knows. Bound open domains
and use a dense shared fallback without evicting live work. A wrong hint changes
performance only. Transient service placement must not require knowing its root
path or expose a sibling's memory.

**Recommended first simulation:** existing nonmoving identities and ownership,
new-allocation placement only, explicit physical metadata and mixed-lifetime
occupancy. Compare against a dense shared allocator with the same logical work.
Defer relocation and coarser lifetime changes to separate proposals.

## Workload generator follow-up

Reviewed `sim/workloads.py` SHA256
`345025a8d5c4fdbb9aaa6abd4f69ec011c769bb23e98d86636e926995632ab9d`.
An independent streaming check passed all 18 scenarios at seed 17 (655,506
events): execution boundaries/time ordering, local identities, access bounds,
single frees, delayed consumption, sender retention until ACK, exact step/frame/
commit totals, and only intended root/history/result survivors. No placement
policy is consulted by the generator; affinity hints are available at creation,
and wrong/tiny/shared/hint-deterioration cases counter the favorable shard case.

Three findings were corrected by the workload owner before this check:
receive now publishes delayed-ready entries in the receive execution, rather
than inventing an extra accepted message; public ingress defaults to one root
per execution, with batched ingress a separate sensitivity; and packet packing
obeys both item and 1.9MB byte caps. The prior 2,622,496-byte reproducer now emits
at most 1,835,824 bytes. The simulation owner was notified to regenerate results
because these changes alter trace boundaries and hashes.

**Verdict:** suitable for labeled fixed-trace placement comparisons, not exact
RRT reproduction. Remaining abstractions include lossless/full ACKs without
retry/partial-prefix cases, a synthetic due-index and business B-tree, flat
workflow lookup, coalesced retained results, and omitted Publisher/history-read
work. The explicit shared read-only and mutable cases are useful; do not infer
complete ownership, financial replay, scheduler-budget or upgrade qualification
from their semantic counters. No new unresolved lifetime/bounds defect was found
in this bounded review.

## Final packed-allocation integration check

Frozen `model.py` SHA256 `e2792728fe9ed0e895f456f41406a93620e8da7409f08fc19a5c5302e160bcdc`
and `policies.py` `66accb52f45e41ea0dfe1653da1866d9d3ef42dfd49094fc281f63f7c7e7a642`
passed an independent six-policy/three-seed check: 16,608 mixed-size allocation/
free operations and 16,644 invariant checks. It covered full-slot containment,
live-range disjointness, exact packed-unit masks, pinned neighbour addresses,
descriptor/backing reuse, occupancy counters, full drain and explicit group,
capacity-bin and directory exhaustion. Sizes ranged from zero to 130,000 bytes.
No unresolved default-geometry allocation/free defect was found. Packed backing
has a 64B header, fifteen 4KiB units and a real 4032B tail; free unit totals do not
promise a sufficiently large contiguous run for every size class.

These are bounded model results: table exhaustion rejects instead of providing
shared overflow, and the packed pair changes cold-role segregation as well as
hot-cohort affinity. Attribute that combined policy. The model also puts scratch
and retained-like objects in one abstract allocator. Production must preserve
separate reset/lifecycle arenas or supply a new proof: current startup clears
static/BSS, replays statics and reconstructs transient allocator roots; it does
not bulk-zero the whole runtime heap. Thus useful same-model comparisons do not
establish safe cross-lifecycle co-location beneath today's Store. A zero-width
descriptor-parameter validation edge was reported to the author; defaults and
the exposed CLI do not use it.
