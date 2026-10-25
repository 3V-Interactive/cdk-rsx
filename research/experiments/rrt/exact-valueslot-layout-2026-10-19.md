# Exact ValueSlot storage: layout and next step

Source review only, 19 October 2026. Exact selected storage could remove substantial
copy/initialization slack, especially for scalar and Cell-fallback payloads. It is
not currently a transparent SDK implementation: the existing pinned-compiler
experiment requires an unstable feature in consumer crates. Prefer measuring the
smaller private join-result NativeMap change before revisiting that authoring and
compiler tradeoff. No Rust compilation, runtime change or performance run was
performed for this review.

The [layout model](experiments/compact-value-feasibility/layout-model.py) and
[output](experiments/compact-value-feasibility/layout-model-2026-10-19.json) pin the
reviewed main source and use explicit `repr(C)` arithmetic. They reproduce all
three recorded [baseline layouts](qualification/takt-embedded-payloads/head-layout.csv):
Task 1032, Node 1632, Execution 968, StoredOutcome 392 bytes, with Error u32.
Predictions below are not compiled candidate layouts. Relevant implementation
files are unchanged from the qualified SHA/NativeMap/Takt base `c44a48cb`.

## Actual slack and access paths

`retained/inline.rs` uses a union of `[u8; INLINE]` and the 32-byte Cell handle.
Thus Data ValueSlot is 384 bytes/alignment 8 even for an 8-byte inline value or a
large value represented by one Cell; Error ValueSlot is 64 bytes/alignment 8.
Task embeds Data and an optional StoredOutcome; Node embeds Data and an optional
Task; Execution embeds input and terminal status. Native enum/Option slots reserve
their largest payload even while inactive. This is more than one unused buffer
per head.

NativeMap get admits its current index and reads the complete private slot;
default Retained read is unaligned. Native::lift reconstructs Node/Execution, but
their ValueSlot fields use the blanket identity lift. **Metadata get does not lift
application Data or allocate its BoundedVec.** Calling ValueSlot::get does that
later. Exact storage would reduce head extent/copy pressure, not remove an
application lift that already does not happen.

Native derive writers zero the complete record/enum before writing each field.
Option writers zero their complete slot; ValueSlot::write also zeros its entire
384/64-byte extent before copying only the selected native bytes or Cell handle.
These source-level zero spans overlap. New private slots are additionally cleared
to their pool stride. Replacement does not allocate a new private slot, but still
writes the complete generated head. Compiler dead-store elimination, actual Wasm
copy instructions and dirty-region costs have **not** been measured here; adding
all source zero spans would overstate machine memory traffic.

## Predicted head sizes and physical pool thresholds

The hypothetical representation is a byte buffer of exactly `T::Slot` size when
it fits the existing threshold, otherwise 32 bytes, with alignment 1. Error slot
is four bytes in these cases, including the Four unit-case error enum. The
current Four Progress sizes 264/304/320 come from the independently recorded
[source shape calculation](experiments/tiny-vectors/evidence/transition-shapes.json);
TinyVec's held implementation is not required for those same-width slots.

| Data native slot | Task | Node | Execution | Outcome | Node/Execution slots per slab |
|---|---:|---:|---:|---:|---:|
| Current fixed storage, all cases | 1032 | 1632 | 968 | 392 | 2 / 4 |
| u64, 8 bytes | 272 | 496 | 216 | 12 | 8 / 18 |
| 304 bytes | 864 | 1384 | 808 | 308 | 2 / 4 |
| 1024 bytes, Cell fallback | 320 | 568 | 264 | 36 | 6 / 15 |
| Four simple, 264 bytes | 784 | 1264 | 728 | 268 | 3 / 5 |
| Four parallel/relay, 304 bytes | 864 | 1384 | 808 | 308 | 2 / 4 |
| Four fanout, 320 bytes | 896 | 1432 | 840 | 324 | 2 / 4 |

Pool stride is `max(64, align_up(size, 8))`, not a power-of-two size class. A
4096-byte slab has 3968 usable bytes after its two 64-byte headers. Each resource
and stride has a separate control and slab population. A first value needs a
whole slab; one warm empty slab is retained per class until its owner retires.
Smaller widths therefore do not imply proportional physical allocation savings.
The dominant heavy Fanout retains the same Node/Execution capacities. Even the
568-byte fallback Node misses seven per slab by eight bytes. These are exact
threshold effects, not allocator tuning recommendations.

Alignment is part of the proposed contract. Keeping alignment 8 instead yields
u64 Node/Execution 512/224 and capacities 7/17; the 304-byte Node becomes 1392.
The model includes this alternative to avoid treating payload bytes alone as the
whole layout. Outcome's hypothetical private capacity is not a claim that current
outcomes already use private slots: current joins store separate Cells.

## Compiler and safety boundary

Reuse the [existing compiler feasibility result](compact-value-feasibility-2026-10-19.md).
On pinned nightly `7df81381`, the specialized associated byte-buffer approach
works in one crate. An ordinary cross-crate consumer ICEs; selecting the older
solver alone gives a normalization overflow. Enabling `generic_const_exprs` in
the consumer succeeds but changes its solver/feature requirements. No new probe
here establishes another route, lower build time or acceptable derive ergonomics.
Propagating array well-formedness bounds through public memory/service types, or
injecting the feature centrally, is a product tradeoff rather than a hidden
library-only fix. A different associated-storage/derive design remains unproved.

A future real implementation should preserve the static inline/fallback choice,
full existing Cell allocation bound and support for over-aligned native slots.
Embedding literal `T::Slot` in a union would inherit its size/alignment even on
fallback and defeats that requirement. Raw selected bytes can instead use
Retained's unaligned read/write contract, initialized padding, exact child
validation/reference graph/visitors and same_references behavior. Changed size,
alignment, offsets and selected graphs require explicit physical contracts and
old-layout rejection. No runtime tag, alias-count relaxation or migration adapter
is justified by these estimates. Actual owning multiplicity, pending disposal,
bounded reclaim, maximum fallback allocation, generic derives and IC KEEP/trap
qualification would still be required after compiler selection.

## Smaller mechanism to measure first

Current Engine::complete_saved creates one Cell<StoredOutcome> per joining child,
then stores the Cell in a private parent result Map; Phase::Joining reads that
map and opens each Cell. Their identities stay inside Takt. Takt's independently
owned NativeMap prototype can remove those per-result resources, graph edges and
object admissions using the already qualified collection adapter. It does not
require changing public workflow memory/service bounds or compiler features.

This is a testable mechanism, not yet a win claim. Current 392-byte outcomes fit
ten per private slab, so a two-branch join pays the minimum slab while a fanout
can amortize it. Measure actual work plus final cleanup, peak/live/reserved bytes,
singleton/two-branch/twelve-branch populations, and retained results before
expiry. Preserve sorted branch order, duplicate rejection, exact owning aliases,
failure propagation and the parent's independently detachable cleanup ownership.
Takt owns that isolated experiment; no ValueSlot or pool source is changed here.

At this review checkpoint, Takt reports a native result at `4cf66eba`: its
Medium304B four-branch/three-round/64-execution case uses 0.815864 times the work
and 0.818680 times work plus cleanup; serial cases are approximately flat. These
are author-reported measurements, not independently replayed here. Reported
terminal allocated bytes fall 339,968 to 333,056 and final cleanup matches, but
terminal counters miss peak join occupancy. The planned populated two/twelve
outcome and owning/fallback checks address that remaining limit. This supports
continuing the narrow experiment; it is not an IC or real-Takt throughput claim.
