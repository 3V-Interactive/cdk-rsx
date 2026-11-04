# Allocated-page accounting

This follows the separately qualified [Runtime recovery checkpoint](recovery.md),
factory `7bcdc965`. Initial counting probes used SDK `ff9fdbd3`; the final
qualification uses SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4`. The latter
changes the native memory backing's partial-page admission, with identical
`page_pool.rs` source. No counting implementation is changed.

The [counting proof](../../proofs/page-pool/creusot/counting.rs) defines cardinality
by individual pages. It checks that each packed matching mask has one set even
bit per matching owner pair and no odd bits. An inductive lemma converts a word's
bit population into the sum of its 32 owner comparisons; another connects that
sum to the per-page definition. Free padding after the committed prefix
contributes zero for all three nonzero owner codes. This proves the actual
packed-word scan rather than assuming a counting algorithm.

Two narrow primitive imports are explicit:

- `u64::count_ones` equals mathematical bit cardinality for every u64.
- `usize::div_ceil(rhs)` with `rhs == 32` equals `(value + 31) / 32` in mathematical
  integers. Its qualifier uses wide arithmetic, including `usize::MAX` without
  an overflowing native addition.

The pinned Creusot standard library supplies neither contract. A direct checked
shadow of `usize::div_ceil` was rejected because core does not export its erasure
body. Both imports therefore require fresh actual-source Kani producers and
wrong-model controls before any consumer runs. Dropping bit zero and rounding
down are rejected separately. The shared ordinary Rust
[oracles](../../proofs/page-pool/shared/count_model.rs) are compiled by Kani and
used as Creusot erasure targets; independently checked Creusot shadows connect
the exact same bodies to the mathematical specifications. Source hashes, target,
compiler identities and complete producer reports are rechecked at consumption.
These remain cross-verifier trust leaves; the tools do not share a proof kernel.

The method's admission conditions are a uniquely bound, well-sized control-word
permission, committed count within capacity, and zero owner fields after the
committed pages. It requires no complete saved-format or run-partition premise.
The normal saved-valid and well-formed-configuration contracts establish
these conditions. Arbitrary corrupt
padding is excluded explicitly because the production scan counts all pairs in
its final word. The proof never fabricates a physical permission.

All results are native 64-bit source-level partial correctness. The cursor has a
checked decreasing variant; the pinned iterator contracts still prevent a
whole-function termination claim. Physical word-read permission/provenance, standard numeric semantics and
compiler correctness remain conditional assumptions. The common source gate also
refreshes the existing comparison producers. No Wasm/IC, payload-memory or runtime-performance
qualification is implied.


The final SDK `409a7176` focused run passed **16 proof files, 43 verification
goals and 73 discharged solver leaves**, with strict original-body erasure and
an exact selected manifest. It includes the actual `allocated_pages` method,
ordinary saved-valid/configuration client, both oracle-correspondence producers,
word/per-page summation, padding, representation/extent lemmas and logical
accepted/invalid-padding witnesses. The variant is checked over the complete
3,072-word capacity, without reduced populations or bounded allocation histories.
All **90 verification-tool unit tests**, documentation links, research-index and
whitespace checks pass. The checkpoint uses the pinned
`a4s6mdpmvv1xr9gmjgs7qfs7drm7m8r2-creusot-wrapped` tool; the integration branch
will separately qualify its newer frontend and combined scope.


All six staged proof controls rejected their designated fault: changed executable
body, false allocator postcondition, false Run/Option mappings, false bit-count
model and false ceil model. Each refreshed all seven Kani producer/control
suites. The final positive accounting qualification was repeated after adding
the fail-closed oracle-call audit, with unchanged **16/43/73** counts. That audit
permits only the two exact erasure attributes to reference the unchecked oracle
namespace, rejecting bare/qualified calls, import aliases, namespace aliases and
function-pointer references. Seven injected-source mutation cases exercise the
actual audit path. These oracle bodies carry `trusted` only for retaining
original erasure targets and cannot become proof callees.

An independent source review found no blocking integrity issue. No additional
production accounting bug was found; the SDK body remains unchanged. Generated
reports, binaries and transcripts stay in ignored local output.
