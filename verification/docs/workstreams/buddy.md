# Buddy metadata transitions

Factory baseline `9386ed0117ed78188d05cfd4ce760c320bbe66d9`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Production source is unchanged.

## Checked selection and split fragment

The [split harnesses](../../proofs/allocator/kani/buddy_split.rs) execute the
unchanged contiguous production block beginning with `let mut found` in
`acquire_span` and ending after `live_spans += 1`. The
[extractor](../../tools/buddy_fragments.py) checks unique method/block anchors,
preserves every byte between them, and adds only a proof wrapper returning the
existing local `offset`. The original complete source remains the staged prefix.
The wrapper retains actual pointer accesses, selection/index arithmetic,
`clear_free`, the complete splitting loop and `set_free`; no function is stubbed.
The runner hashes product/proof/support/extractor inputs before and after each
run and records the fragment identity and exact scope in its local manifest.

Two harnesses pass on the pinned native64 Kani toolchain, with six reachable
covers. The exact-effect harness admits all eight arbitrary u64 words, including
padding and overlapping free nodes. It requires correct word/order summaries,
request order 0–7, some available order at least the request, an initialized
exclusively borrowed header, and `live_spans < u16::MAX`. It checks:

- Selection uses the least available admissible order and its first free node.
  An arbitrary earlier node checks the complete level without 256 loop copies.
- The selected extent is aligned to that order and lies within the page.
- Exactly the selected node is removed and the right siblings down to the
  requested order are set. Both summaries match the resulting complete bitmap.
- The live counter increases exactly once; links and band are unchanged.

A separate harness assumes at most one free ancestor at an arbitrary queried
cell and checks `free_after(cell) + acquired(cell) == free_before(cell)`, plus
`free_after(cell) <= 1`. This is pointwise free ownership conservation for every
admitted header/query pair, rather than a finite sequence of allocator calls.
Quantifying that implication over every cell preserves the free-forest condition.
It does **not** establish the complete reserved/live/free partition: the harness
does not supply or validate a live-span ownership set, exclude reserved bytes,
prove exact global live cardinality, or establish reachable histories.

The two-harness run completed in 91.4 seconds (56.4 and 35.1 seconds), each below
its 90-second cap. These are verification times, not allocator performance.
The [named negative](../../proofs/allocator/kani/buddy_split_negative.rs) starts
from actual `INITIAL_FREE`, acquires the first minimum block, and falsely claims
its cell stays free. Exactly `NEGATIVE_CONTROL_ACQUIRED_CELL_FREE` must fail;
timeouts, missing covers and unrelated failures are rejected.
The negative completed in 0.73 seconds with exactly that assertion failing.

The [failure harness](../../proofs/allocator/kani/buddy_step.rs) calls the complete
actual `HintedHeap::acquire_span` with an exhausted provider and an empty heap.
For arbitrary valid order/hint, it checks one exact `(1,1)` provider call, `None`,
and unchanged arbitrary queried page-bin and partial-slab slots. No backing
allocation or successful-provider behavior is assumed by this branch check.
This harness passed in 3.54 seconds. All 102 verification-runner unit checks
pass, including four source-extraction checks and complete split-producer and
designated-negative report checks.

```sh
python3 verification/tools/kani.py run buddy-split --timeout 90
python3 verification/tools/kani.py run buddy-split-negative --timeout 30
python3 verification/tools/kani.py run buddy-step --timeout 30
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

## Composition still required

This exports a **local metadata fragment theorem**, not the full `acquire_span`
contract. A caller must independently establish its header permission and
summary/nonempty/counter preconditions. Selecting a correctly binned owned page,
initializing a fresh provider allocation, reserved-byte exclusion, the global
live/free partition, exact live-span cardinality, rebin composition and returned
pointer validity are still separate obligations. Existing checked local bin and
bitmap contracts do not automatically establish these caller facts. The slab
stream has been told not to assume a complete owned-span producer.

Native pointer permissions, compiler correctness, Wasm layout/address semantics
and the physical provider remain explicit boundaries. No new runtime bookkeeping,
annotation, allocation, instruction or Wasm-size change is introduced.

A further constant initial-page acquire attempt used one complete aligned 64KiB
`MaybeUninit` object with only the header initialized. It still exceeded a
90-second cap without returning property results. The first exhausted-provider
draft separately hit a harness-only 77-slot unwind bound; using an arbitrary
queried slot removed that irrelevant scan. Neither outcome identified a product
bug. The timed-out full-page draft was replaced by this smaller checked fragment,
not accepted as a proof or retried with a larger budget.
