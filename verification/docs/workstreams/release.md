# Exact-run release composition

SDK source: `757bf506bb84c6487d6b367d56bb7f7bed96aea3`. The implementation in
`cdk-rsx-platform/src/memory/page_pool.rs` is unchanged.

The release proof composes the independently qualified exact-run lookup from
`d04ad4b5`, the existing owner/boundary update contracts, and the explicit
[cross-verifier equality boundary](equality.md). It imports no allocator
algorithm as an unchecked assumption. Two existing checked update lemmas are
exposed to siblings with `pub(super)` so their proofs are reused.

The source-gated probes establish strict unchanged-body erasure and all
verification conditions for the pure release-partition and table-frame lemmas,
actual `Pool::release`, exact-run identity uniqueness and an ordinary acceptance
client.

For any admitted control image, release succeeds **if and only if** the supplied
run is an exact, live, non-Control run. Its successful interval lies entirely
within committed pages. It clears exactly that interval's owner fields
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
reuse. The owners proof supplies a decreasing loop variant; this result does not
upgrade the published termination scope of every transitive helper.

The checked `release_exact_client` consumes the published release contract and
proves that an admitted exact non-Control run returns Ok and preserves the
partition. The qualified lookup module's concrete full-image and adjacent-run
witnesses establish satisfiable image preconditions for Runtime releases. No
new concrete physical provider is assumed by this ordinary generic client.
A pure uniqueness lemma derives candidate identity from endpoint bits and the
absence of interior boundaries, independently of allocator algorithms.

Useful diagnostics: keeping the whole caller in bitvector mode left a difficult
word-frame goal. Factoring the frame through a small checked arithmetic lemma
proved it without changing runtime code, weakening preconditions/postconditions,
or increasing solver budgets. `matches!` is unavailable inside Pearlite specs;
the already checked variant oracle expresses that postcondition directly.

## Complete branch qualification

The exact combined suite passed with strict erasure: **82 proof files, 281
verification goals and 916 discharged solver leaves**, covering 18 original
source methods plus pure lemmas and checked clients. All 83 verification-tool
unit tests passed. This combines the independently qualified lookup with the
six comparison imports and the complete release/acceptance proof. The SDK
source pin and production code remain unchanged.

All four staged controls rejected their designated fault: altered executable
body, false allocator postcondition, false Run/model mapping, and false
Option/model mapping. Every consumer reran all three actual equality harnesses
and the expected false-count producer; no stored success authorized a new run.
