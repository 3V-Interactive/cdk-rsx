# Allocator source-refinement frontier

Factory baseline `430ec47887efde032f48b5e6735d3697017f0758`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. These proof
artifacts do not add runtime code, stored metadata or allocation-path checks.
The checked source/resource results are native64 little-endian. They do not
claim an unproved transfer of raw-pointer provenance or header ABI to Wasm32.

The sixth-batch [release composition](buddy-release-batch6.md) supersedes the
pointwise coalescing interface described at the historical checkpoints below.
It proves universal same-execution cell conservation, checks the actual counter
prefix and composes both on one owned header for a nonfinal release. Complete
physical span ownership, provider return and global bin dispatch remain open.
Its qualification record is separate from the earlier fourteen-report results.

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
At that historical checkpoint the older negative gate refused the wrong-rounding
control because it had an independently closed imported stdlib goal. The shared
gate now accepts that exact shape only when the independently inventoried imports
all close and precisely the designated main property remains open.

## Explicit numeric bridge

Creusot's installed stdlib has no usable `usize::div_ceil` contract for this call.
The [buddy-specific declaration](../../proofs/allocator/creusot/numeric.rs)
therefore states an explicit numeric stdlib leaf for divisor64. The coalescing
loop additionally imports the exact native `usize::min` branch/termination fact
because that installed stdlib contract lacks termination qualification. Neither
leaf assumes an allocator algorithm. Before each consumer, the
[bridge](../../tools/buddy_numeric.py) refreshes actual Kani checks of the shared
wrapper on every native `usize` input against independent widened-u128 rounding,
plus a designated false floor-rounding control. The latter's first draft cover
was after an always-false assertion and correctly failed reachability; moving it
before that assertion made the required witness reachable. No gate was weakened.

The producer and consumer bind exact source/model text, native64 target, all
three compiler identities, authenticated Kani installation/model inputs, complete
assertion/cover inventories, result, diagnostic log, producer metadata and full
staged-source hashes. Required digests cannot be null or malformed. These are
rechecked at consumption. The ordinary stdlib API's functional meaning across
the recorded compiler versions and both verifier/compiler stacks remains an
explicit cross-verifier trust boundary; they share no proof kernel. Ten bridge
regressions reject model/source/log/tool drift, missing or malformed identities,
metadata/proof-tail tampering, alternate compiler binaries or a missing negative
producer.

## Whole-operation boundary

These scalar facts do **not** close `acquire_span`/`release_span`, global bins,
physical payload ownership or arbitrary allocator histories. The existing
logical partition model is still separate. A single constant maximal-order
actual acquire/release probe reached its90-second cap with no accepted result;
no selective retry was made. The output was not counted as a proof.

## Permission-aware source handoff

Builtin indexing, RHS-first primitive assignments and narrowly scoped immediate
permission-intrinsic reborrows now have qualified frontend rules; see
[index frontend](index-frontend.md) and
[permission-place frontend](perm-place-frontend.md). Mutable/computed pointer
operands and arbitrary let-bound or escaping references remain unsupported.
The SDK source is unchanged.

The actual `set_free` body is checked with a real `Perm<PageHeader>` resource.
Its contract gives all eight words, both summary updates and every named header
frame. Its client allocates an ordinary owned header, calls the checked body and
consumes the resource. `largest_order` is likewise source-erased and checked for
all availability bytes. The shared ordinary eight-level free-cell counter has
one executable body used by Kani and the source-erased Creusot proof; its theorem
is partial correctness because the library iterator lacks a termination contract.
Native fixed-loop bounds independently check its complete executions.

`clear_free` keeps a genuinely live projected word loan while accessing summary
fields. Rather than weaken erasure or invent a whole-header resource split,
[the explicit primitive import](../../proofs/allocator/creusot/clear.rs) retains
its byte-identical source body and exports exactly the freshly checked native
all-word, summary and header-frame contract. It is a cross-verifier trust leaf,
**not a Creusot body proof**. A real owning client checks a shared-word removal
that preserves another order's free bit and consumes the resource.

[Four step imports](../../proofs/allocator/creusot/steps.rs) connect exact native
merge geometry, per-cell merge conservation, final insertion conservation and
summary consistency. Each precondition is the corresponding native caller
premise: aligned valid coordinates, eight-word effects and the per-cell
free-plus-pending bound. Fresh actual-source bitmap and iteration producers,
including the designated wrong-buddy negative, qualify these imports before
any consumer proof is searched or accepted. The added geometry harness covers
every aligned coordinate and both edge witnesses; the iteration suite now has
five harnesses and seventeen required reachable covers.

The checked coalescing wrapper retains the contiguous actual SDK `while`,
`break`, buddy test/removal, minimum/order update and final insertion. It carries
Ward ownership, summary, geometry, envelope, frame and per-cell conservation
invariants through that actual control flow. It excludes live-counter decrement,
provider return, pointer recovery and global rebinning. The fifth-batch arbitrary
query-cell contract exported one ghost-chosen cell per call. The later
[universal replacement](buddy-release-batch6.md) resolves that particular handoff
gap with checked ghost induction over fixed before/after snapshots; it does not
manufacture a global partition or physical resource. The original owning
clients include an empty-bitmap maximal-order case and a real merge
followed by a missing-buddy break. The latter starts with the free node at 768
bytes and pending node at 512 bytes, checks result `(512, 1)`, exact resulting
words/summaries and named frames, then consumes the owned header. A general
single-free-buddy case is proved from explicit loop invariants; no loop
postcondition is assumed to justify that witness.

## Qualified inventories

The expanded source fragment checkpoint closes fourteen complete reports,
seventy-three freshly enumerated goals and 187 proof leaves: five SDK geometry
helpers, the numeric wrapper, actual `set_free`, actual `largest_order`, the
shared free-count oracle, four owning clients and the actual coalescing loop.
Each consumer independently qualifies eleven positive native harnesses across
four suites and four designated counterexamples; all required covers and
assertions must be present. The two bitmap producers are reused by the footprint
bridge only within the same frozen consumer and are revalidated at consumption.

The final runner also checks two exact source-erasure mutations (changed scalar
shift and changed loop order increment), the scalar false-value postcondition,
the actual loop's false live-counter frame and a wrong-rounding imported model.
Only the designated target may fail. Value/frame controls require all fourteen
reports and every independently inventoried imported goal to close except that
one main leaf. The wrong-model control selects exactly the numeric-wrapper
report, requiring its exact main/import inventory and no other reports.
The frame negative closes 91/92
loop clauses and leaves exactly its injected counter postcondition open.

All six final runner actions pass under the qualified permission-place tool
(`ccff4947` integration pin). The verification runner suite has 211 passing tests;
local documentation links and research indexes pass. No SDK allocator defect
was found in this lane.

The unchanged conditional Verus partition/history model requalified its 17
obligations and exact reserved-alias negative with the updated five-harness
native iteration producer. This remains a separate model result. The first
integer-encoding loop attempt closed 75/83 obligations; a later bitwise attempt
was deliberately interrupted after identifying the missing final-reference
invariant. Neither attempt is counted as qualified. The final proof carries the
original borrowed permission's final identity explicitly through the loop.

The acceptance runner additionally inventories every original erasure target,
including `clear_free` and the shared counter, and rejects their references in
checked algorithms before translation. Only the individually pinned import
leaves may contain original calls. Five regressions cover direct calls, qualified
calls, function captures, same-line erasure attributes, multiline unchecked attributes
and appended bypasses before prospective reports exist.

## Remaining boundary

The full `acquire_span`/`release_span` methods still need a connected owning
proof, including global bin membership, live-cardinality handoff and PageSource
run/release permissions. The logical Verus partition theorem remains a separate
conditional model; it is not silently imported as production ownership. The
physical payload and final-page return are explicit caller/provider premises.
No complete allocator theorem is imported by fiat.

```sh
python3 verification/tools/allocator_refinement.py all
python3 verification/tools/buddy_partition.py
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

All output, translations and receipts stay in ignored `verification/tmp/` and
are removed once the final maintained summary records the qualified results.

The integration checkout at factory `3afeb128` and unchanged SDK `409a7176`
freshly passed the positive pipeline: fourteen complete reports, seventy-three
independently enumerated goals and 187 discharged leaves. It refreshed all eleven
positive native harnesses and four designated native counterexamples before the
consumer proof, with the original budgets and all source/tool/staging checks.
The five source/semantic/model controls retain their complete component
qualification at `d1bfb56e`; this positive integration run does not relabel them
as fresh controls in this checkout. The experiment worktree was audited and
removed after merging its source and preserving its notes.


The [sixth-batch release extension](buddy-release-batch6.md) strengthens the
current contracts with universal conservation over all cells of the same
coalesce/insertion execution, composes the actual nonfinal release counter
prefix on the same header, and adds owning clients. The current pipeline has
20 reports/101 goals/258 leaves and seven controls at its recorded source.
The [acquisition consumer](buddy-acquire-batch6.md) includes those producers in
its 25-report/137-goal/375-leaf pipeline; these overlapping totals must not be
added. Earlier checkpoint identities above retain their original scopes.
