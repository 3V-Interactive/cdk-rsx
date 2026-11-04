# Boundary and exact-run lookup

This work verifies the production `adjacent_boundary` and `containing` bodies
without changing the SDK. It adds [boundary scalar proofs](../../proofs/page-pool/creusot/boundary_bits.rs)
and [lookup proofs](../../proofs/page-pool/creusot/lookup.rs), using the existing
concrete partition and boundary-summary invariants.

Factory input: `9d6587bf886e6223ada0abcfae68b2a9546f9336`.
SDK input: `757bf506bb84c6487d6b367d56bb7f7bed96aea3`, with a clean SDK checkout.
The pinned Creusot installation and its two existing frontend patches are
unchanged. Qualification uses its `x86_64-unknown-linux-gnu` target and the
production capacity of 98,304 pages, 1,536 boundary words and 24 summary words.

## Guarantees

- `adjacent_boundary` returns the nearest set boundary at or after the query
  page when searching forward, or at or before it when searching backward.
  `None` means exactly that the entire corresponding inclusive ray is clear.
  It searches the full production capacity, preserves memory, checks address
  and shift bounds and has checked whole-function termination.
- `containing` rejects an uncommitted page or another owner's page. For a live
  page belonging to the requested owner, it returns exactly the containing
  allocation: positive length, uniform ownership, a head and end, no interior
  head or premature end, and an end within committed backing.
- Adjacent allocations with the same owner remain separate. Logical witnesses
  cover empty metadata, a single full-capacity run and two adjacent one-page
  runs; the latter reject their combined interval as one exact allocation.

The boundary search follows the actual two-level word/summary scan, including
both directions, partial-word masks and zero-summary jumps. Scalar proofs use
the pinned standard library's existing ctz/clz contracts. Checked correspondence
lemmas connect those bits to page-level minimality. A decreasing variant proves
scan progress.

The exact-run proof does not assume a high-level lookup algorithm. Two erased
witness loops derive nearest head/end existence and uniform ownership directly
from the partition's local cells and adjacent-page edges. A checked uniqueness
lemma connects these witnesses to the actual boundary-search results.

## Reproduction

From this worktree, with the already qualified immutable tool installation:

```sh
python3 verification/tools/creusot.py run
python3 -m unittest discover -s verification/tools -p 'test_*.py'
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

The main runner checks exact report membership, source and tool hashes, body
erasure, and both the executable-body and false-postcondition negative controls.
Every run has fresh output under ignored `verification/tmp/`; Cargo, target,
XDG configuration and cache are private to this worktree. No installation or
shared compiler change is necessary.

The final full-scope run passed 68 proof files, 231 verification goals and 820
prover leaves, covering 17 actual methods. This adds 16 files, 58 goals and two
actual methods to the input baseline. Both negative controls rejected exactly
their designated fault. All 67 Python runner/report tests and the
documentation and research-index checks passed. Expected failed intermediate
attempts were proof-context issues: explicit bit/page correspondence assertions,
an admitted query-page bound in the nearest-boundary model, and separating the
adjacent-run image fixture to keep quantified array reasoning local. They did
not require an SDK fix, new assumption or frontend change.

## Trust and remaining limits

The only trusted application-level primitives remain the existing raw read and
write bridges bound to a nonforgeable control-page permission. No new trusted
search algorithm, allocator axiom, caller-normalization rule or SDK equality
contract is added. Ghost specifications and loops live outside production
source and add no executable instructions or Wasm size.

The lookup contracts require a bound physical permission and correct metadata:
partition, both boundary summaries, committed capacity at most `MAX_PAGES`,
and free ownership beyond committed backing. This work does not itself prove
initialization or provider establishment of those invariants. Image witnesses
demonstrate logical reachability without pretending to manufacture a physical
permission.

`containing` establishes partial correctness: the pinned standard library's
`Option` `?` plumbing lacks whole-function termination contracts. Both boundary
searches and both ghost witness loops have checked progress; no trusted
termination waiver is introduced. Compiler/prover correctness, the existing
standard contracts, provider contracts and Wasm/IC code generation remain
outside this proof. No production bug has been found in this lookup scope.
