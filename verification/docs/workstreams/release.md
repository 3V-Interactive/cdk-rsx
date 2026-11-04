# Exact-run release composition

SDK source: `757bf506bb84c6487d6b367d56bb7f7bed96aea3`. The implementation in
`cdk-rsx-platform/src/memory/page_pool.rs` is unchanged.

The release proof composes the independently qualified exact-run lookup from
`d04ad4b5`, the existing owner/boundary update contracts, and the explicit
[cross-verifier equality boundary](equality.md). It imports no allocator
algorithm as an unchecked assumption. Two existing checked update lemmas are
exposed to siblings with `pub(super)` so their proofs are reused.

The initial source-gated probe establishes strict unchanged-body erasure and
all verification conditions for three proof files: the pure release-partition
lemma, the table-frame lemma, and actual `Pool::release`.

For any admitted control image, success implies that the supplied run was an
exact, live, non-Control run. It clears exactly that interval's owner fields
and its head/end bits; all other owner fields and boundaries retain their
values. Every returned error is Invalid and leaves the control words unchanged.
Both outcomes preserve the global run partition, boundary summaries, and
previously valid free summaries. Words outside allocator tables—including
roots and the header—are unchanged. The proof therefore rejects partial runs,
wrong-owner runs, double releases and Control releases without a metadata write.

Preconditions are a nonforgeable bound permission to the control words, a valid
initial partition, both boundary summaries, a committed-page bound, and free
ownership outside committed pages. The proof retains the two raw-memory
provider assumptions and six explicitly qualified comparison leaves. It is
native 64-bit partial correctness; it does not prove physical payload behavior,
Wasm/IC execution, unsafe pointer provenance or stale-pointer validity after
reuse. The owners loop already has a checked decreasing variant; this result
does not upgrade the published termination scope of every transitive helper.

The safety checkpoint does not yet state that every valid exact run is accepted.
A separate bounded attempt at an exact acceptance iff may strengthen that scope;
it must not be inferred from the one-way success theorem above.

Useful diagnostics: keeping the whole caller in bitvector mode left a difficult
word-frame goal. Factoring the frame through a small checked arithmetic lemma
proved it without changing runtime code, weakening preconditions/postconditions,
or increasing solver budgets. `matches!` is unavailable inside Pearlite specs;
the already checked variant oracle expresses that postcondition directly.
