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

## Checked deductive partition model

The separate [Verus model](../../proofs/allocator/verus/buddy_partition.rs)
checks 17 obligations with `--no-cheating`, without an assumed allocation or
coalescing implementation. The state records coordinate extents for logical
live spans, a free-owner count per cell, a pending span and the fixed two-cell
reserved prefix. Its invariant requires exactly one reserved/live/free/pending
owner at each of the 256 cells, with bounded nonempty live/pending spans.
The interval theorem applies to arbitrary valid intervals; source buddy spans
are the dyadic subset, whose packed encoding is a separate refinement.

The model proves:

- Initial empty-live partition; live-list append/remove cardinality per cell;
  unique live cover, disjoint live intervals and exclusion of reserved cells.
- Partition preservation when acquiring a span, beginning its release,
  transferring free coverage into a coalesced pending span and finally making
  the pending span free. Each transition states its exact footprint equation.
- Induction over arbitrary finite logical histories satisfying those transition
  relations. This is an unbounded-length mathematical induction, rather than a
  bounded native allocator-call trace.
- A sequence of merging orders that increments once per step reaches at most
  order seven. The source-step check independently verifies that increment.
- A concrete nonempty trace containing all four action kinds: acquire a four-cell
  live span, acquire a separate minimum span, release the latter, merge with its
  free buddy, and publish the merged free range while the first span stays live.
  This checks that the model's transition premises are jointly satisfiable.

The [model runner](../../tools/buddy_partition.py) refreshes the five actual
source-step checks and their negative, authenticates the existing Verus release,
requires all 17 obligations and every named proof, checks the entire-crate report
and input/staged hashes, and runs a reserved-alias negative. That negative adds
one live span on the first reserved cell and falsely asserts the partition;
only its exact named assertion may fail. Both positive and negative model gates
pass. The original four-check source refresh took 19.712 seconds plus its 0.456-second
negative; these remain solver costs. Unit checks reject missing history/witness
proofs despite green summaries, partial/noninteger reports, unrelated failures,
changed proof inventories and unchecked assumptions.

```sh
python3 verification/tools/buddy_partition.py --timeout 90
```

These are **two separate checked scopes**. No axiom silently imports a Kani
theorem into Verus. The model's footprint equations match the source-step
statements, but the packed-word/live-identity embedding and whole production
control-flow refinement are not yet mechanically proved. A downstream caller
must establish that representation relation, acquire/release preconditions,
actual live-counter agreement and the missing physical/list contracts. The
logical history theorem therefore is not an actual complete allocator-history
theorem. Coordinate extents do not supply nonduplicable payload capabilities,
allocation generations or authority to release through a stale pointer.
Final-page provider return is not modeled; nonfinal release needs a
remaining live span and corresponding actual counter premise. Canonical maximal
free blocks and search/exhaustion completeness are additional invariants still
needed for an end-to-end allocator contract.

Final integration uses the common [source-obligation inventory](../report-inventory.md)
for all assertions and all 15 covers, replacing the first checkpoint's separate
cover map. Kani's installed tool/model content is authenticated before and after
the source producer. The four harnesses and exact negative passed fresh in the
combined checkout, followed by all 17 separate model obligations and their
reserved-alias negative. No model/source embedding premise was removed.

The current source producer adds an all-coordinate parent-geometry harness: five
harnesses and 17 required covers, with the same exact wrong-buddy negative. The
separate 17-obligation model and reserved-alias negative requalified with that
producer. [Source refinement](allocator-refinement.md) additionally checks the
actual coalescing loop with explicit permission/frame and per-cell contracts;
its cross-verifier import and whole-allocator boundaries remain explicit.

## Tool observation

The first unqualified model probe used a prepared shared Rustup-home link and
printed a missing Verus Rust-toolchain message before ordinary model diagnostics.
It was not counted. Work stopped while the integration owner audited possible
implicit provisioning. The owner supplied a private home with read-only links to
both already-existing distributions. Subsequent model runs require that private
home and an existing pinned compiler before invoking Verus, with no installation
command. The qualified positive/negative runs emit no missing-toolchain warning.
Shared-installation audit and cleanup belong to the integration owner.


The [sixth-batch source release contracts](buddy-release-batch6.md) now lift the
actual loop's per-cell laws to universal same-execution conservation and compose
the actual nonfinal counter prefix. The abstract partition model here remains
a separate conditional theorem; universal metadata conservation still does not
construct physical span or payload ownership.
