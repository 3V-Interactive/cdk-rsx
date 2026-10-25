# Independent IC review

The source, binary and result audit passes. This experiment uses the exact
historical wasm32 application artifacts; it changes no SDK codec and restores
no current wasm32 build support.

The decode/encode intervals run from the Candid constructor through the selected
successful internal destructor. Caller configuration, argument-buffer acquisition
and destruction, reply syscalls, output-buffer destruction and business work
remain outside those intervals. Input acquisition includes allocation and IC
copy; the reply interval covers append/reply, excluding final buffer destruction.
The successful/error cleanup branches were reviewed separately.

All 74 planned insertion points match the frozen artifacts. Each control modifies
five original bodies; stripping the inserted neutral-stack calls exactly recovers
every original operator byte. Original indices and import/data/memory/table/custom
sections are preserved. This is not a claim that the instrumented bodies are
byte-identical. Global-only probes are gated to the three business exports;
no-op/population calls are excluded, and each phase must start/stop exactly once.

Independent raw verification passed:

- All 44 frozen experiment inputs and 325 historical source hashes match, as do
  the original, outer-observed and phase-observed artifact hashes. The copied
  transport/model helper prefix exactly matches frozen `2f1a09e`.
- All 36 trace intervals / 1,152 business updates preserve actions, outcomes,
  inspections and before/after memory across the three modes. Each canister
  previously receives 210,000 records in committed updates.
- Every phase has exactly 32 calls; all counter differences and twelve reported
  percentages recompute correctly. The denominator is the phase-instrumented
  whole-counter sum for those same 32 calls, without no-op subtraction.
- All twelve outer-only totals reproduce every corresponding historical trial
  exactly: 36 baseline comparisons. The phase whole-counter increase is 1,914
  per call in every row. This is an observed marker difference, not an exact
  intrinsic probe price: later state-validation/bookkeeping lies after the read,
  with some static block work prepaid. Process cleanup is recorded.

Core Candid accounts for 74.65–84.77% of the heap fixture's metered endpoint work,
versus 4.56–5.34% for retained, 3.10–11.09% for stable and 4.30–5.85% for upstream
stable. These are allocation- and memory-tracking-inclusive execution costs,
not CPU-only codec costs or an intrinsic price for those payloads. Client encoding
and decoding are outside the canister counters. The unclassified remainder must
not be labelled pure business work.

The application heap maps are accessed directly; they are not serialized through
Candid. The frozen RSX controls share a runtime allocator, while only the heap
control keeps its three application BTreeMaps in that allocator. Candid itself
allocates temporary buffers and type structures there. Allocation/free can touch
block headers and neighboring/free-list links at addresses affected by the live
maps; IC tracking charges incurred in those calls count inside these intervals.
That is a concrete possible mechanism, not an isolated explanation of the large
gap. The allocator uses bounded bitmap selection and neighbor coalescing, not a
linear scan of the heap. These measurements do not separate allocator CPU work
from tracking charges, count faults, or establish physical RAM residency.

One trial of the fixed traces establishes this attribution for the historical
population state. It does not establish current wasm64 performance, per-call
phase percentiles, different payloads or a general serialization-cost rule.
