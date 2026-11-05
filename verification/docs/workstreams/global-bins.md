# Global page-bin representation

Source baseline factory `6b1320a87b0725a5a6da78ebdf2cc8c483aa18b4`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. This work
connects checked local bin effects with a separately checked canonical global
representation. It does not assume a whole allocator implementation.

## Native source producers

Three shared generic contract bodies execute the actual `link_page`,
`unlink_page` and `rebin_page` through six separately registered harnesses: the
production one-band `Heap` and two-band `HintedHeap`. Both retain arbitrary valid
band/order, symbolic header payloads and valid distinct local neighbors. Their
exact head/neighbor effects and metadata frames are checked. Compile-time
function-type bindings tie the literal generic instantiations to both actual
product aliases. Each policy has a separately qualified predecessor negative
using the same shared failure body; only its designated assertion may fail.
Other bins may be arbitrary pointer values; they are framed, not dereferenced.

The new [source checks](../../proofs/allocator/kani/buddy_live_count.rs) add:

- An exact, contiguous copy of the two release-prefix statements that capture
  the previous largest order and decrement `live_spans`. For every nonzero u16
  count it proves one decrement, the independently calculated previous bin,
  and all other header fields unchanged. It excludes page-base recovery,
  the later branches, physical page return, coalescing and rebinning.
- A shared real three-page native history, separately instantiated from ordinary
  and hinted heap `empty` constructors: insert three pages, change one page's actual free bitmap and move it to another
  bin, exhaust/unlink another page, and observe the unchanged remaining lists.
  The removed page's inactive `next` field deliberately remains stale.
  Its final source-prefix decrement reaches zero; no page return is claimed.

The [counter negative](../../proofs/allocator/kani/buddy_live_count_negative.rs)
claims a double decrement. Its reachable witness precedes the false assertion;
placing the witness after a failing assertion correctly made the first attempt
unacceptable, and was repaired. No failed attempt is counted as qualification.
The [extractor/runner](../../tools/bin_live_count.py) retains the full original
SDK file verbatim and copies the entire selected prefix, including any added
interior instructions. Changed/ambiguous anchors fail closed.

## Global representation and source handoff

The [Verus proof](../../proofs/allocator/verus/global_bins.rs) uses one finite
sequence per active bin. Distinct positive IDs represent distinct non-null
page pointers. A global uniqueness predicate prevents duplicate entries within
or across bins. A separate placement predicate assigns every active page to
its current target bin. The native target is `band * 8 + largest_order`, with
`-1` for source order eight. The arithmetic encoding covers both actual bands
and explicitly proves the ordinary band-zero key stays below eight; pure
sequence results allow arbitrary finite bin/page populations.

The representation's head/previous/next functions encode each active sequence.
The proof checks exactly the native local effects:

| Native operation | Checked representation effect |
| --- | --- |
| Link | New head, null predecessor, old head successor, old head's updated predecessor; other links remain |
| Unlink | Head changes only for a removed head, previous successor and next predecessor bypass the node; other active links remain |
| Rebin | Same-bin calls preserve position; otherwise conditional removal and prepend match the two order-eight sentinels |
| Release count prefix | Removing one logical live entry changes cardinality by exactly one, if the old count agrees and the entry exists |

Removed pages have no active representation requirements; their stale fields
are not asserted null. Reciprocal neighbors and increasing sequence rank give
acyclic active lists. Rebinning preserves uniqueness and correct placement when
only the changed page's target metadata changes. Induction applies to arbitrary
finite histories satisfying that exact transition relation. The transition
does not require its post-state invariant. Concrete nonempty transitions and a
same-bin middle-page example establish reachable, useful premises.

This is a **reviewed cross-verifier correspondence**, not a shared proof kernel.
The native producer establishes field effects. The deductive producer proves
that those field effects realize the sequence edits and preserve the global
representation. The caller must establish that its actual heap initially
encodes these sequences, that each pointer names a live exclusive header, that
the stored band and largest-order metadata supply the stated target map, and
that actual calls satisfy the native neighbor hypotheses. The model does not
silently import a Kani result as an axiom or assume an allocator history.
The native contract source has its own reviewed SHA gate, so changing its
postconditions requires revisiting this representation bridge.

The live-sequence cardinality lemmas are an arithmetic handoff, not a proof of
unique span capabilities or the reserved/live/free partition. General physical
PageSource effects, page generations, full acquire/release composition, source
admission of arbitrary heaps remain outside this native checkpoint. Active membership soundness does not alone prove that
every physically live page with free space is represented; search/completeness
needs that additional caller/world invariant.

## Qualification

```sh
python3 verification/tools/global_bins.py
python3 -m unittest discover -s verification/tools -p test_global_bins.py
```

Each invocation freshly checks six source bin harnesses, both policies' source
bin negatives, the counter-prefix check and both native histories, and the exact
double-decrement negative. The nine positive native harnesses require all 28
covers. Kani's installed
closure, source/helper assertion inventory and complete report plus diagnostic
log are admitted before and after execution and again at model consumption.
The model proof passes all 23 local obligations with `--no-cheating`. Its duplicate
membership and wrong-bin negatives each fail only their exact named assertion;
all 23 positive obligations remain proved in each negative crate.

All local theorem identities are required even if a summary remains green.
Inputs, staged files, source-producer reports/logs and SDK identity are rechecked.
The nine runner regressions require both policies to retain every shared source
contract/history clause, and reject omitted theorems, partial/bool/changed
summaries, unknown proof notes, unchecked assumptions, source-contract drift,
rewritten source boundaries and unrelated negative failures. Development parser,
trigger and extensional-equality errors were corrected before acceptance, with
no solver budget increase. No product instruction or Wasm-size claim is made.
Generated outputs stay ignored and are removed after this authored summary.

The final post-commit invocation at code commit `296e73b7` passed the complete
combined pipeline again: five native positives, seventeen covers, both native
negatives, all 23 model obligations and both exact model negatives. All 208
verification-tool unit tests pass at this component checkpoint; documentation
links and research indexes are current. This final run preserves the original
90-second model/per-harness budgets. No active owned verifier or lease remains.

The ordinary-Heap follow-up shares proof bodies rather than copying bin
algorithms. The original two-band checkpoint above retains its historical source
identity. The follow-up changes only verification instantiations, complete
source/helper inventories and their reviewed contract hash; no SDK semantics,
layout, instruction path or solver budget changes.

The final post-commit follow-up at code commit `3ac21257` passes nine native
harnesses, all 28 covers, three exact native negatives, 23 model obligations and
both model negatives. All 209 component runner tests pass. Both policies retain
the same shared assertion/cover bodies; the policy-inventory regression rejects
missing ordinary instantiations or a history without its shared clauses.

## Producer artifact admission

A follow-up at factory baseline `c492eb2543bf1033fdfd3034dcf9fb1c6e445f09`
found a runner gap, with the SDK still unchanged. A solver-free reproduction
used complete source-derived Kani reports and the real report validator; only
installed-tool authentication was mocked. The old consumer accepted null
expected report/log hashes, an empty producer source map, and altered staged
`main.rs` and `transient.rs`. Thus its report/log binding alone did not preserve
the claimed source provenance at later model consumption. This was a
verification acceptance bug, not an observed allocator defect.

Each freshly returned source producer is now sealed immediately with the
metadata digest and both staged-file digests, alongside the existing report/log
digests. Every model consumption requires typed lowercase 64-hex hashes,
regular nonsymlink files directly under this invocation's run root, unchanged
metadata/staging, and the complete independently enumerated suite-specific
source inventory. It checks the captured clean SDK and factory revisions and
the authenticated Kani installation. It also reconstructs both compiled files
from the current admitted SDK bytes, exact harness include and, for the counter,
the exact release-prefix extractor. Resealing changed metadata or staging
cannot bypass those content checks. Metadata decoding rejects duplicate keys.
The standalone counter runner additionally seals and rechecks its metadata and
requires regular staged files before returning; the global consumer applies
the same record gate to all five native producers.

Mutation regressions retain real source staging, hashes and complete Kani
report/assertion/cover validation. They reject absent, null, boolean and malformed
digests; drift, deletion and equal-content symlinks for metadata, both staged
files, reports and logs; resealed incomplete or changed source/configuration
metadata; resealed changed compilation inputs; duplicate metadata keys; altered
exit/status/path shapes; and substituted checkout identities. These checks
change no SDK source, theorem, harness assertion, tool pin or solver budget.
The reviewed native/model correspondence and physical/caller premises above
remain explicit trust boundaries.

The fresh private pipeline passed nine native positive harnesses and all 28
required covers, three exact native negatives, all 23 global-bin obligations,
and both exact model negatives. All 219 verification-runner tests passed,
including the nine new producer-provenance regressions. Documentation and
research-index gates passed. The canonical sorted JSON digest of that run's
source inventory is
`3a81bad2d9886ddf3fb6432095aed686be6339784de6a1980f982c319086854e`;
the native contract SHA remains the reviewed value above. No solver budget was
increased. Generated outputs are removed at handoff; owned verifier processes
and runner locks are released.

The integration checkout repeated that complete sealed pipeline at factory
`110fc7d6d8dc49d1d7eb2f17a100fb4a2c151637`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`: nine native positives, all 28 covers,
three native negatives, 23 model obligations and both model negatives passed.
All eighteen focused runner regressions also passed. This preserves the
component's native/model and caller-premise scope; it is not a whole-allocator
ownership theorem. The completed follow-up worktree was audited and removed.
