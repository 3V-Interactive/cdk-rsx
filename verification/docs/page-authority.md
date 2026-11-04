# Page-authority verification

Qualified on 4 November 2026. The initial metadata proofs used factory base
`a822cdcf8292a394c5fa70d50993652dbb68e0e0`; the ownership-query and run-marking
continuation starts from `43a1b3cda55e833c600c4519877ffe476658a889`, with its
proof source introduced in this change. This work targets the shared page
authority in SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`, without changing SDK source or
application builds. It follows the [Kani pilot](allocator-pilot.md), whose larger
page-pool checks exhausted solver resources. Verus and Creusot serve different
roles; their results must not be combined into an unsupported whole-allocator
claim.

## Mathematical results

The [Verus proofs](../proofs/page-pool/verus/README.md) pass with `--no-cheating`:
32 word obligations and 12 run-authority obligations. These are deductive
theorems, rather than bounded operation traces.

The word proofs establish two-bit owner encoding, masked updates and framing,
free and matching-owner predicates, summary-bit updates, chunk progress and
mathematical population counts. Rust's `count_ones` intrinsic is a separate
implementation boundary.

The authority proofs establish nonoverlapping exact runs, owner-map framing
when a disjoint run is added or an exact run is removed, and Runtime-only
reclamation. Reclamation preserves every original Store and Control run's
start, count and owner, including adjacent runs with the same owner. Additional
theorems establish reserved/protected Control coverage and its preservation
under these abstract operations.

These files are mathematical specifications. They do not verify the production
allocation search, checked alignment arithmetic, growth, validation or recovery
cursor. In particular, abstract claim assumes a suitable free interval, and
abstract reclamation chooses a Runtime run rather than executing the production
cursor loop. Protected-run initialization currently models a nonempty optional
protected run; the no-protected case is not an additional completed theorem.

## Production connection

The [Creusot harness](../proofs/page-pool/creusot/README.md) passes 52 proof files,
173 reported goals and 545 SMT proof leaves. It uses annotated shadow methods
with the same executable bodies as the production methods.
`--erasure-check=error` must accept every verified
shadow. The runner stages the production file, adds proof-only attributes and
checks that removing those attributes recovers the original bytes. This check
identifies the original body; Creusot's erasure comparison checks the shadow's
connection to it. A source hash alone would not establish that connection.

The original methods are unverified erasure targets with no proof contracts.
Verified shadows must call only checked shadows, ghost lemmas or the explicitly
trusted raw-memory bridge. Marking an original method trusted does not prove it
and does not permit using it as an assumed high-level algorithm.

Creusot has proved the following production-method contracts. Each result is
conditional on the raw-memory assumptions below, rather than a proof of the
complete `Pool` implementation.

| Methods | Checked guarantee |
| --- | --- |
| `word`, `set`, `header` | Valid address arithmetic, exact word access/update and preservation of other words |
| `committed_pages` | Exact projection of the saved header; this alone does not validate its value |
| `installed`, `install_store` | Flag/complement checking, successful installation and unchanged metadata on rejection |
| `owner`, `bit` | Exact bounded extraction from packed tables |
| `boundary` | Exact selected-word changes, the corresponding summary bit and preservation of unrelated bits/words |
| `free_summary` | Exact free-word predicate and selected summary-bit update with framing |
| `owners` | Multiword owner replacement for every page in the run, unchanged owners elsewhere, unchanged metadata outside the owner/free-summary tables and preservation of initially correct free summaries |
| `contains` | True exactly for an admitted range wholly owned by the requested owner; admitted empty ranges are true and invalid ranges are false |
| `first_occupied` | The earliest occupied page in the admitted run, or `None` exactly when its entire interval is free |
| `mark` | Exact owner and head/end-bit updates, unchanged unrelated metadata, and preservation of initially correct free and boundary summaries |
| `next_free` | Exact first free page in the full bitmap after the initial configured-limit check, with checked progress and whole-function termination |

A checked `install_client` uses `install_store`'s proved contract and preserves
the ownership tables. Ghost lemmas isolate bit arithmetic, sequence updates and
framing; they do not replace the executable loop. The free-summary guarantee is
conditional on initial consistency, preserving the original admitted input
domain. A separate checked lemma constructs an image satisfying that logical
condition; it does not construct the provider's physical permission. The complete
run-partition establishment by initialization and validation remains open.
Run marking now preserves both boundary-summary invariants as well.
`contains` proves owner coverage across
adjacent runs; it does not assert that its interval is one exact allocation.
The owner loop has an explicit decreasing variant. Whole-function termination
of `owners` and `install_store` remains unchecked because the pinned standard
library contracts do not provide termination guarantees for `Ord::min` and
`Result`'s `?` plumbing. Their results establish partial correctness; no trusted
termination waiver was added to get a pass.
The new range queries also have checked decreasing loop variants, with the
same whole-function termination limitation from the standard `min` contract.
`next_free` has a checked whole-function termination guarantee. Its first guard
returns `None` when `from >= config.max_pages`; otherwise its search covers the
entire bitmap capacity. A successful result can therefore exceed the configured
limit or committed backing size. `claim` must check its candidate bounds before
using it; proving `claim` remains open.

The concrete `partition` predicate describes the packed owner/head/end tables
using per-page and adjacent-page rules. A checked `mark_preserves_partition`
client calls production-linked `mark` on an initially free interval and proves
that valid, disjoint, positive, uniform-owner run records remain valid. Adjacent
same-owner runs remain distinct. Checked logical examples cover empty, partial
and full-capacity images and reject malformed boundary images. This client
inherits `mark`/`owners`' partial-correctness boundary; it does not prove provider
construction, initialization, configured Control coverage or recovery.

The main proof-engineering fixes were nonduplicable memory permissions, an
explicit invariant connecting reborrowed permissions to their final value, and
checked sequence-update/frame lemmas. Separating bit arithmetic from sequence
framing let the contracts compose without changing the production loops.

Both runners check negative controls as well: Verus rejects two false claims;
Creusot rejects an altered executable body and a false postcondition. Positive
proof reports must be complete, while negative controls must identify the
designated failure. The shared test command passes 67 regression tests across
the Kani, Verus and Creusot runners, covering incomplete reports, missing results
and unrelated failures.

Raw reads and writes need a memory permission tied to the actual backing page.
An arbitrary well-sized ghost sequence is insufficient: otherwise two sequences
could describe conflicting contents of the same page. The harness instead uses
Creusot's nonduplicable `Perm<*const [u64]>` and a pointer-identity binding. The
bridge requires that binding and preserves it after writes, alongside an exact
memory frame. Establishing the binding to `Backing::control_ptr`, provider
ownership, pointer validity and the bridge implementation remain trusted
assumptions until separately verified. The u64 permission narrows this proof to
aligned control pages on native x86-64 little-endian memory; production uses
unaligned reads and writes, whose broader domain is not established here.
The queries additionally use the pinned standard library's existing trusted
`trailing_zeros` contract. Their bit and range lemmas are checked from that
contract; no assumed search algorithm was introduced.

The production enum casts required a small pinned verifier frontend extension.
The [toolchain qualification](creusot-toolchain.md) records its exact scope,
independent literal fixtures, rejected bad cases and trusted-frontend boundary.
Production source and erasure targets were not normalized or rewritten.

The [Kani equality suite](../proofs/page-pool/kani/README.md) separately passes
two actual-source proofs of `Owner`/`Run` equality and inequality, with full native
word values and aliased/distinct read-only references. Its false count-dropping
identity control fails as intended. No equality contract is imported into
Creusot: cross-verifier transfer still needs matching derive expansions,
compiler/target and model correspondence, and a producer recheck gate.

## Remaining boundary

Completing the page authority requires nearest-boundary/exact-run lookup,
initialization, claim/release, saved-image validation and the production
recovery loop. The new search and marking contracts are building blocks, not
proofs of those callers. Validation must
establish the complete invariant before recovery mutates anything; recovery
must preserve exact Store/Control runs and leave no Runtime run below its
cursor. The backing provider must additionally establish zeroing, growth,
pinning and payload preservation.

The slab/buddy allocator, intrusive bins, arbitrary resize histories, native
synchronization, Wasm compiler lowering and IC upgrade execution are further
obligations. Neither tool's result silently supplies these guarantees. Higher
layers may reuse only the contracts actually checked for the implementation and
target they use; see [composition](composition.md).

No proof dependency or annotation enters normal SDK builds. There is no runtime
proof cost or new stored metadata from this work. No instruction or Wasm-size
comparison is claimed: production inputs remain unchanged.
