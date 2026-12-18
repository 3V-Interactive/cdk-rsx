# Histories on a Hylix map with three keys

For a fixed set of three accounts, a successful transfer should update
the two selected balances, leave the third untouched and preserve the
total. A refusal should change nothing. Checking a few sequences can miss
a corrupt key or header that only breaks a later read.

The [Rust harnesses](../../proofs/hylix-induction/cases.rs) instead check
the bytes that the next operation will receive. Kani checks a bounded call
for every input in the specified domain. Induction on the number of calls
then gives a result for **any finite sequence** of the operations below,
subject to the same storage and scope conditions at every boundary.

## Representation and steps

Let `R(rows)` be the following pair of byte strings.

- The 24-byte Map descriptor holds block offset 1024, generation 1 and
  length 3, each encoded as little-endian `u64`.
- The 56-byte initialized node prefix holds an eight-byte leaf header,
  three strictly increasing `u64` keys and three `u64` values in matching
  order. The keys, values and updates range over the full unsigned domain.
  A stored zero occupies a slot.

The harness defines `R` independently of the SDK codec and offset
functions. It compares all the bytes of both strings after the call.
A fresh scope starts with that representation and a fresh write counter.

| Case | Checked contract |
| --- | --- |
| `base` | Given a live root block and three sorted logical entries, the SDK's `write_node` and descriptor encoding establish `R(rows)`. |
| `observe` | Decode the descriptor and call `get` with an arbitrary key. The result is the corresponding value or absence. The root and count reopen correctly. There are no writes and `R(rows)` still holds. |
| `replace` | An application supplies a permission bit. Refusal skips the edit. On admission, `get_mut` returns the old slot if present and its guard writes the replacement on drop. A hit makes one write, a miss makes none. The complete result is `R` of the logical point edit, including every other key. |
| `transfer` | Choose any two different existing rows and an arbitrary amount. The [partial transfer caller](../../proofs/hylix-map-laws/leaf.rs) reads the balances and uses two guard edits. It accepts exactly a positive amount strictly below the debit balance whose credit fits in `u64`. Acceptance performs two writes and refusal performs none. The complete result is `R` of the exact debit and credit or of the unchanged rows. The three-value sum in `u128` stays constant. |

**Induction argument.** The base case establishes the representation for
the empty history. Suppose a prefix ends in `R(rows)`. Each of the three
steps starts by decoding that same representation. Its output is exactly
`R(next)`. The logical operation preserves the keys and their order, and
every next value fits in `u64`. Thus the next state belongs to the domain
of the very same step checks. Applying this argument once per call gives
the stated result, including for decisions based on earlier observations.
Total conservation holds across queries and transfers. An explicit
replacement can change the total.

## Relation to the shared model

The [Z3 projection](../../proofs/hylix-induction/projection.smt2) places
the three slots into an otherwise empty mathematical map. It checks the
logical point update and reply against
[`ocApply` and `ocReply`](../../proofs/owner-collections/OwnerCollections.smt2),
including permission refusal, miss and written zero. For transfers it
checks the entire map, admission, value bounds and sum against a restriction
of [`ocTransfer`](../../proofs/owner-collections/Ledger.smt2). That
restriction rejects a debit equal to the full balance. The general ledger
can delete a spent row. A required witness shows the two policies diverge
on depletion. The other witnesses require a real edit to zero and a
successful transfer reaching maximum credit.

This projection covers the map only. An application maintaining a funded
Set must also establish its index invariant. The Rust and SMT postconditions
are separately authored and pinned. Their correspondence and the induction
argument require review. The solver does not translate arbitrary Rust
reducers into ledger semantics.

## How to run and reuse

From a clean checkout with the [isolated Kani installation](kani-provenance.md)
and the [pinned Z3 producer](owner-collections.md#compare-both-storage-engines)
on PATH, run the complete proof task.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B tools/test.py run --task proof:hylix-induction
```

The [runner](../../tools/hylix_induction.py) uses the
[existing selection of SDK search, codec and guard bodies](hylix-map-laws.md)
and adds the complete [node writer](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs).
It runs the projection and four Kani harnesses. Each fault must fail at
one designated assertion while retaining the required witnesses. The
faults overwrite a key while initializing a value, read the first value
for every hit, redirect a middle-slot edit and credit the sender. Source
audit and [tooling tests](../../../tests/verification/test_hylix_induction.py)
run without invoking either solver.

To apply the argument, show that the actual owner reaches this representation,
uses only the checked operations and supplies a fresh healthy frame at each
step. The supplied provider must keep the block live, expose its initialized
prefix on a 1,016-byte node request and preserve writes exactly between calls.
Other actors must leave those bytes untouched. The proof uses native64,
single-threaded execution, normal guard drops, loop unwind 6 and
`memcmp` unwind 57. It excludes allocation, arbitrary root locations,
changes in shape, other codecs, storage failures, interrupted calls,
publication to the physical Arena, installed Wasm and IC rollback.
