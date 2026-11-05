# Buddy ownership induction

Factory baseline `a4548fc13f84ffecc8c75446d3dd89b211802659`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Production code is unchanged.

## Actual source-step checkpoint

The [runner](../../tools/buddy_induction.py) retains the complete production
`transient.rs` prefix and appends an iteration wrapper plus proof child. It
selects the exact contiguous body of the coalescing loop in `release_span`:
buddy address/index, packed-bit read/test, its `break`, `clear_free`, minimum
offset and order increment are copied byte for byte. A proof-only loop runs
that body once and returns the updated locals when it merges; its `break`
returns `None`. This deliberately differs from the enclosing method: the
caller must establish `order + 1 < 8`, and no final free insertion, live-count
decrement, bin update, page recovery or provider return is included.

Four [native Kani harnesses](../../proofs/allocator/kani/buddy_iteration.rs)
pass with all 15 specifically named covers:

- Exact one-step effects for all eight symbolic u64 words, all admitted
  orders 0–6 and aligned offsets, initially correct summaries, and arbitrary
  named header payloads. Missing buddies cause no mutation. Present buddies
  remove exactly their bit, preserve other bits and header fields, maintain
  both summaries, and return the exact aligned parent offset/order.
- Free-plus-pending conservation at any queried cell. Assuming at most one
  free/pending owner at that cell, the actual iteration preserves that count:
  a free buddy transfers to the parent pending range, while other cells frame.
- Actual `INITIAL_FREE` covers every nonreserved cell exactly once, excludes
  the first two reserved cells and has no padding bits. This is the actual
  constant geometry, not proof of an entire provider-backed initialization.
- Actual `set_free` consumes a pending-range projection into free coverage,
  with exact bitmap/summary and header frames for all orders 0–7. It requires
  no conflicting free owner at each pending cell; no logical owner is invented.

The arbitrary-cell implications quantify every admitted header/query pair.
If a caller establishes the hypotheses for all 256 cells, it obtains the
corresponding global free/pending conservation statement. A single queried
cell's assumptions do not establish the complete reserved/live/free partition.

The [negative](../../proofs/allocator/kani/buddy_iteration_negative.rs) actually
merges a pending minimum block with its free buddy, then deliberately asserts
that the buddy remains free. Only
`NEGATIVE_CONTROL_COALESCE_BUDDY_REMAINS_FREE` fails; its merge cover is reachable.
Missing cover identities, duplicates and renamed witnesses are rejected even
if all remaining covers and the summary pass. Source extraction rejects changed
guards/accounting boundaries and duplicate anchors, preserves interior added
instructions, and checks product/proof/runner/staged hashes before and after.

The four-harness source run passed in 17.294 seconds; its named negative in
0.416 seconds. All 132 verification-runner unit checks pass. These are solver
times, not product instruction measurements. No new trusted callee or Kani
function/loop contract is used. The target is pinned native x86_64 Kani0.68.0,
Rust1.100.0-nightly and CBMC6.11.0, not an actual Wasm/IC execution proof.

```sh
python3 verification/tools/buddy_induction.py --timeout 90
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

## Remaining composition

This exports local source-step facts, not a complete `release_span` or allocator
ownership theorem. A caller still needs a live exclusive header permission,
the global reserved/live/free state, valid pending-span ownership, agreement
between packed words and the model, control-flow/loop composition, actual live
counter cardinality, global list/bin membership and provider release identity.
Native raw-pointer model checks do not establish Rust alias/provenance semantics,
physical page pinning, payload permissions or target compilation refinement.
All proof code stays outside normal SDK builds; no runtime checks or metadata
are added.

A separate deductive partition model is being developed to make those logical
transition and induction premises explicit. It is not yet qualified and is not
imported as an actual whole-method theorem.
