# Allocation proof

Factory starting point: `ae1719f7`; SDK starting point:
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. The SDK contract repair is
`ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209`; allocation instructions are unchanged.
The qualified source uses SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4`,
which also contains the separately repaired native retained-image alignment guard.

The [initialization handoff](initialization-handoff.md) extends this checkpoint
with exact zero-request history, a conditional just-returned Store initialization
guarantee, conservative Runtime/handoff invalidation and a separately checked
native zero wrapper. The original checkpoint below retains its qualification
identity; its missing exported initialization contract is superseded by that
extension, not silently inferred from its former call-site checks.

## Physical contract repair

The former unsafe `Backing::grow_to` documentation allowed both successful
overgrowth and partial growth followed by `false`. Actual `Pool::claim` saves
the requested end after success and leaves its saved count unchanged on failure.
Either permitted behavior could therefore disagree with the physical page count
and make `validate` reject a previously valid pool.

The authored [negative fixture](../../proofs/page-pool/growth_contract_counterexamples.rs)
executes the production source with two deliberately unsupported providers. From
one page, a one-page Runtime allocation requests two pages. Successful growth to
three leaves a saved count of two; failed growth to three leaves a saved count
of one. Both produce `Corrupt` on validation. These providers intentionally
violate the repaired unsafe contract and are not supported examples.

The repaired contract requires successful growth to exactly `max(old, request)`
and failed growth to preserve the page count, with unchanged pre-existing bytes
in either case. Existing Vec and Wasm providers already meet this behavior.
The existing platform failure-preservation test now checks exact saved/physical
count agreement and validates the pool after both successful and failed claims.
All ten existing page-pool native tests pass against the actual platform crate.

Production source before `#[cfg(test)]`, after removing full-line comments, is
byte-identical before and after the repair. No runtime benchmark or measured
speed claim follows from that source comparison. The product change adds only
contract documentation and assertions inside an existing test.

## Conditional scope

The allocation proof uses the unique control-page permission and physical count
from `provider::PhysicalState`. `grow_pages` retains its existing narrow raw
primitive and now states the documented exact/failure-atomic count contract.
It does not assume a valid saved header or partition. The physical implementation
of that contract remains TCB.

`zero_payload` names the actual unsafe `Backing::zero` call. Its preconditions
bound the requested payload range within physical pages and exclude the control
page. Its postconditions preserve the control words, count and backing identity.
The erased body and local precondition checks retain and bound the actual range
expression. At this original checkpoint the exported `claim_proof` postcondition
did not record that request or prove initialized Store bytes; a consumer could
not reuse the call site as an initialization theorem. The linked extension now
exports that handoff, including fresh-growth cleanliness, while retaining the
physical implementation and payload-resource binding as explicit dependencies.

The native proof target is 64-bit, little-endian, with a live aligned pinned
control page already in the provider's exposed prefix (`page_count >= 1`),
no live payload loans, exclusive mutation and no provider reentry.
Relocating native permissions, resource provisioning, Wasm execution and
byte-level payload-zero refinement remain separate obligations. Existing
partial-correctness limits of downstream checked methods remain in force.

## Checked allocation behavior

The entire production `Pool::claim` body has passed strict source erasure and
all generated verification conditions. The shadow names existing intermediate
`Option` values so checked arithmetic lemmas can consume actual query/add/subtract
results. Calls, closure captures, evaluation order and mutations match the
production body under the pinned ANF erasure checker. No allocator algorithm is
replaced by a model or trusted high-level routine.

Given a valid configured saved image and the exclusive physical resource:

- A successful claim returns the requested positive count, with a non-Control
  owner, an unoccupied original interval, configured bounds and power-of-two
  alignment of `start + alignment_origin`.
- Ownership changes exactly within that interval. Head/end bits change exactly
  at its endpoints; unrelated allocation boundaries remain unchanged. The new
  interval is an exact run, including when adjacent runs share its owner.
- The concrete partition, free summaries, boundary summaries and full saved
  header/Control coverage remain valid. Words outside the two count-header words
  and allocation metadata retain their original values.
- Physical count becomes exactly `max(original_count, run.end)`. Both errors
  preserve physical count and every control word. Invalid inputs are classified
  exactly; `Exhausted` requires otherwise valid owner/count/alignment arguments.
- The checked search-loop variant `MAX_PAGES - cursor` decreases on each retry.
  The inherited partial-correctness boundary of callees remains explicit; this
  is not a new whole-function termination claim.

The ordinary `claim_without_growth` client proves success when the reserved
prefix starts a fitting free interval already within committed memory, with
alignment one and representable configured origin. A checked concrete full-size
format witness establishes satisfiable client hypotheses: two committed pages,
capacity eight, one Control page and a free second page. The invalid-input client
proves rejection of Control ownership with unchanged count/control words.

General earliest-fit optimality and complete exhaustion characterization are
not proved by this checkpoint. In particular, `Exhausted` does not establish an
iff theorem about all admissible intervals or a provider's remaining capacity.
Payload bytes and physical backend execution retain the conditional scope above.

## Qualification

The focused allocation component closed **17 proof files / 67 reported goals /
332 SMT leaves**, including the complete method and all new helpers/clients,
using the ordinary tracked five-second median/depth-six proof budget, four
workers and `--erasure-check=error`. Creusot uses the independently qualified
loop-coercion fix from factory `a1a45b22` and immutable tool
`/nix/store/vh7k7r6hq1mxnba9hi589ajg1ciliw3c-creusot-wrapped`.

Every consumer had fresh actual Kani Owner/Run and Option-Run comparison proofs,
the expected wrong-count rejection, and the existing three-compiler comparison
body checks. Source hashes were checked before/after each consumer. All reports
in the exact 17-file focused set were checked complete with the ordinary strict
report parser. The full private baseline-plus-allocation manifest now has 118
files / 21 methods; fresh combined qualification in the integration checkout is
pending and is not claimed by the focused result.

`python3 verification/tools/creusot.py controls` passes all three designated
controls: altered owner-query erasure, altered claim count erasure, and the false
owner-chunk semantic postcondition. The claim control changes the constructed
count to `count + 1` and requires rejection at that actual method. All 86 tool
unit tests and the documentation/research checks pass. Generated output remains
ignored and uncommitted.

Development exposed a verifier loop-label/coercion gap, repaired and qualified
in the separate toolchain change. Shallow solver runs were incomplete, and one
ordinary-budget exploratory run was canceled to add missing future-borrow
invariants. None was counted as qualified. The final focused run closed without
weakening its guarantees, enlarging the ordinary budget or adding assumptions.
