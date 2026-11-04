# Page-authority verification

Qualified on 4 November 2026 from factory base
`a822cdcf8292a394c5fa70d50993652dbb68e0e0`, with the proof source introduced in
this change. This work targets the shared page authority in SDK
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

The [Creusot harness](../proofs/page-pool/creusot/README.md) passes 21 proof files,
72 reported goals and 235 SMT proof leaves. It uses annotated shadow methods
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

A checked `install_client` uses `install_store`'s proved contract and preserves
the ownership tables. Ghost lemmas isolate bit arithmetic, sequence updates and
framing; they do not replace the executable loop. The free-summary guarantee is
conditional on initial consistency, preserving the original admitted input
domain. A separate checked lemma constructs an image satisfying that logical
condition; it does not construct the provider's physical permission. The complete
run partition and global boundary-summary invariants remain composition
obligations.
The owner loop has an explicit decreasing variant. Whole-function termination
of `owners` and `install_store` remains unchecked because the pinned standard
library contracts do not provide termination guarantees for `Ord::min` and
`Result`'s `?` plumbing. Their results establish partial correctness; no trusted
termination waiver was added to get a pass.

The main proof-engineering fixes were nonduplicable memory permissions, an
explicit invariant connecting reborrowed permissions to their final value, and
checked sequence-update/frame lemmas. Separating bit arithmetic from sequence
framing let the contracts compose without changing the production loops.

Both runners check negative controls as well: Verus rejects two false claims;
Creusot rejects an altered executable body and a false postcondition. Positive
proof reports must be complete, while negative controls must identify the
designated failure. The shared test command passes 65 regression tests across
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

## Remaining boundary

Completing the page authority requires exact search and progress properties,
the packed-table/run-partition refinement, initialization, claim/release,
saved-image validation and the production recovery loop. Validation must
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
