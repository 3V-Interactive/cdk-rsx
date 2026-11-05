# Universal buddy release composition

Starting factory `ef99b514b9996040c0e8be4c17d4dd86c8bf31a0`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The product is unchanged. This
work supersedes the former single-query coalescing contract in place, following
the [universal acquisition checkpoint](buddy-acquire-batch6.md).

The pinned tools are Creusot 0.14.0 with immutable frontend
`6jsb7a72jzazhdgzpil4sh0w75lk8a70`, Kani 0.68.0 and the exact compiler/model
identities admitted by the existing numeric/bitmap/footprint bridges. The checked
target remains native64 little-endian. No tool installation, source frontend
patch, primitive import, algorithm or solver budget changes in this workstream.

## One transition, every cell

The [existing coalescing shadow](../../proofs/allocator/creusot/coalesce.rs)
retains strict erasure against the exact contiguous SDK `while`, buddy test,
removal, minimum/order updates and final insertion. Its former ghost-selected
cell argument is removed. The caller now supplies a full free-plus-pending
nonoverlap projection and the result exports conservation for **all 256 cells
of the same execution**:

```text
free_after(cell) = free_before(cell) + released_interval(cell)
free_after(cell) <= 1
```

The existing geometry, enclosing-interval, summary and named-field guarantees
are retained. This is metadata conservation under explicit caller premises;
it is not construction of physical payload ownership or a whole allocation
history from a counter value.

Two new checked ghost helpers lift the existing pointwise merge and insertion
primitives. Each receives fixed before/after snapshots and performs a finite
ghost induction over cell indices. Its loop never mutates a header or replays
release. The actual coalescing loop snapshots the real owned header around each
mutation and carries the universal invariant through that one control flow.
Both original owning clients now assert the universal result before consuming
their genuine `Perm<PageHeader>` resources.

## Actual counter prefix and nonfinal consumer

The runner reuses the [existing exact prefix extractor](../../tools/bin_live_count.py)
for the two production statements that compute the previous largest free bin
and decrement `live_spans`. A new strictly erased checked shadow proves that
observation, the exact decrement for every positive incoming counter, unchanged
pointer identity, all eight free words, both summaries, links and band. It uses
the already checked `largest_order` producer; it does not assume a replacement
counter or release algorithm.

`release_nonfinal_client` is a new checked composition client, not a shadow of
the enclosing `release_span`. It requires `live_spans > 1`, genuine header
permission, valid summary/geometry and the universal free/pending projection.
On that **same** resource it calls the actual-prefix shadow followed by the
actual-coalescing shadow. Its contract exports the previous-bin observation,
the exact still-positive counter, summary and other-header frames, and universal
conservation. A real owning header witness with count two executes this
composition. A separate header witness with count one checks the counter reaches
zero while all other header fields remain framed; it performs no provider return.
These are reachable inputs of the checked fragments, not witnesses of a complete
physical allocator history or proof that the counter equals live payload owners.

The production branches between/after these fragments remain separate
obligations: deriving the header/offset from the actual live allocation, proving
that zero count means the last physical owner, unlinking/rebinning the actual
global lists, and returning exactly one owned page through `PageSource`.
Numeric metadata and correct local bin operations alone do not establish those
physical/list authorities. No root or application-payload permission is granted.

## Acceptance gates

The [allocator runner](../../tools/allocator_refinement.py) requires both new
universal-helper reports, the actual counter report and three composition/owning
client reports. The [acquisition runner](../../tools/buddy_acquire.py) inherits
the producer inventory rather than retaining an obsolete copy. Both pipelines
derive every main/imported goal independently before proof search and refresh
the existing eleven native producers and four designated counterexamples.

Exact logical-rejection diagnostics are shared by the two runners: exit one,
only the caller-designated main-goal failure, the expected root error summaries,
all other required reports/imports closed and exactly one open main leaf.
The universal negative adds a false `+1` conservation postcondition while
retaining the correct postcondition, so composed callers keep their required
interface and only the designated producer may fail. The new prefix-erasure
control changes the checked decrement while preserving the exact SDK target.

The allocator runner now also seals its metadata, rechecks both checkout
identities and SDK cleanliness, and refuses staged/metadata symlinks before
consumption. Tests mutate metadata, change the observed checkout and substitute
a same-content staged symlink; all are rejected before goal inventory/proving.
These are verification admission repairs, not additional allocator theorems or
an adversarial-filesystem/whole-host proof.

## Qualification history

The universal-only checkpoint `113ee30e5b82feb6b94f1eefbd2e640960e59c15`
passes **16 complete reports, 77 freshly inventoried main/imported goals and
209 closed leaves**, including both original owning clients. All **364** then
present verification-tool tests pass. This positive checkpoint does not qualify
the subsequent counter/client extension or the pending final controls.

The extended candidate `aef41225` passes strict twenty-report translation and
365 tool tests, but its first full positive is unqualified: nineteen reports
close; the new owning nonfinal client closes nineteen of twenty-one main leaves.
The actual prefix and generic composed client close. The two open assertions
ask for exact resulting bin summaries, which cannot follow from universal cell
coverage alone: more than one tree representation can cover the same cells.

Follow-up `541b9d21aaf4d2f089bc3077c9b2fd0c03dd8425` forwards the existing
coalescing producer's conditional
singleton-merge shape through the generic client and uses the existing bitvector
proof mode for that interface. It changes no runtime body, precondition or trust
leaf. Its full allocator positive passes **20 reports, 101 freshly inventoried
main/imported goals and 258 closed leaves**. All three source-erasure controls
(scalar shift, coalescing order and actual counter decrement) reject exactly
their designated changed shadow. All **365** tool tests pass in 158.860 seconds.
All eight allocator actions pass, retaining each complete scoped inventory:

| Control | Exact result |
| --- | --- |
| Scalar, coalescing and counter-prefix erased-body changes | Each fails exactly its named source-erasure check with exit one. |
| False scalar result | 20 reports/101 goals, 253 closed leaves, one designated open main leaf. |
| False release counter frame | 20 reports/101 goals, 233 closed leaves, one designated open main leaf. |
| False universal conservation | 20 reports/101 goals, 233 closed leaves, one designated open main leaf. |
| False numeric mapping | One report/two goals, one closed imported leaf and one designated open main leaf. |

The affected acquisition consumer also passes at that same frozen source:
**25 complete reports, 137 freshly inventoried goals and 375 closed leaves**.
Its changed-decrement erasure control and both counter/conservation logical
controls pass. Each logical negative retains all 25 reports/137 goals, closes
every imported/support goal and leaves only its designated main leaf open.
Thus all eight allocator actions and all four acquisition actions qualify;
neither positive is substituted for the other's controls. The numerical totals
overlap producer reports and must not be added as distinct theorem coverage.

All added proof machinery stays outside SDK builds. SDK source remains clean
and unchanged; no product instruction, latency or Wasm-size measurement is
claimed. The final source/scope and generated output are retained for integration
review and audited cleanup after the authored findings are committed.

```sh
python3 verification/tools/allocator_refinement.py all
python3 verification/tools/buddy_acquire.py all
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

Existing physical/stdlib/compiler and cross-verifier assumptions remain
explicit. Fresh native checks do not create a common proof kernel or establish
compiled Wasm/IC semantics. All added induction, snapshots and permissions are
proof-only and stay outside production builds. Generated output remains ignored
and is removed only after authored findings and source identities are preserved.
