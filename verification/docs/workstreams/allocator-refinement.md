# Allocator source-refinement frontier

Factory baseline `430ec47887efde032f48b5e6735d3697017f0758`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. These proof
artifacts do not add runtime code, stored metadata or allocation-path checks.

## Checked scalar producer

The [source contracts](../../proofs/allocator/creusot/buddy.rs) check actual
`tree_start`, `block_bytes`, `tree_index`, `order_word_mask` and `order_bit_mask`
by strict source erasure against verbatim SDK function items. Their contracts
export fixed eight-order geometry, bounded packed-word indices and exact masks.
No original trusted target is called by the proof; the runner audits this rule.
A sixth checked function binds the numeric model to the shared executable
[ceiling wrapper](../../proofs/allocator/shared/ceil64.rs).

The first four independent contracts passed four complete reports and seven
freshly enumerated goals on the original frontend. Adding the missing numeric
stdlib contract enabled all five SDK helpers and the numeric wrapper: six
complete reports, twelve fresh goals and twelve discharged leaves on the fully
qualified Index frontend. Strict erasure and false semantic controls pass.
At this checkpoint the wrong-rounding model report has its exact main open goal
and its imported stdlib VC closed, but the older negative gate refuses that
imported goal. It is not yet an accepted negative-control result.

## Explicit numeric bridge

Creusot's installed stdlib has no usable `usize::div_ceil` contract for this call.
The [buddy-specific declaration](../../proofs/allocator/creusot/numeric.rs)
therefore states a single explicit numeric stdlib leaf for divisor64. It is not
an assumed allocator helper. Before each consumer, the
[bridge](../../tools/buddy_numeric.py) refreshes actual Kani checks of the shared
wrapper on every native `usize` input against independent widened-u128 rounding,
plus a designated false floor-rounding control. The latter's first draft cover
was after an always-false assertion and correctly failed reachability; moving it
before that assertion made the required witness reachable. No gate was weakened.

The producer and consumer bind exact source/model text, native64 target, all
three compiler identities, authenticated Kani installation/model inputs, complete
assertion/cover inventories, result and diagnostic-log hashes. These are
rechecked at consumption. The ordinary stdlib API's functional meaning across
the recorded compiler versions and both verifier/compiler stacks remains an
explicit cross-verifier trust boundary; they share no proof kernel. Six bridge
regressions reject model/source/log/tool drift or a missing negative producer.

## Whole-operation boundary

These scalar facts do **not** close `acquire_span`/`release_span`, global bins,
physical payload ownership or arbitrary allocator histories. The existing
logical partition model is still separate. A single constant maximal-order
actual acquire/release probe reached its90-second cap with no accepted result;
no selective retry was made. The output was not counted as a proof.

The deductive attempt exposed concrete frontend obstacles. Builtin indexing
and RHS-first primitive assignment are now supported and qualified; see
[index frontend](index-frontend.md). Immediate permission accesses still need a
separately qualified [permission-place rule](perm-place-frontend.md). Broader
let-bound/escaping references are deliberately not normalized by that candidate.
`clear_free` also holds a projected free-word loan while touching other header
fields, so it needs a legitimate disjoint field-resource/view contract. A broad
whole-header reborrow cannot simply replace it without proving that lifetime
and source relationship.

After that producer exists, connect each actual packed-word update to the
reserved/live/free partition, establish live-counter cardinality and global
largest-order bin membership, then prove complete acquire/release control flow.
The physical PageSource run/release token and final-page return remain separate
caller/provider contracts. No complete allocator theorem is imported by fiat.

```sh
python3 verification/tools/allocator_refinement.py all
python3 -m unittest discover -s verification/tools -p test_buddy_numeric.py
```

All output, translations and receipts stay in ignored `verification/tmp/` and
are removed once the final maintained summary records the qualified results.
