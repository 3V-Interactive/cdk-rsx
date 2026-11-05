# N6 slab chain, live slots and bump partition

Historical qualified factory source: `2e1283f3d547c2d7fea50399730d92b39315547b`.
SDK source: `409a7176096c06c2dd9b7e491e8dc630951e83b4`. This final notes update
is separate from that clean frozen source. Earlier frontend feasibility is not
being counted as qualification.

This work separates a conditional mathematical invariant from actual-source
checks. Neither establishes a whole allocator theorem. An integrating proof must
own the entire correctly aligned span, bind the actual header and free-word cells
to the ghost state, consume/restore client loans, supply valid list ownership, and
connect fresh acquisition/final retirement to the buddy capability. N5 has a
native owning acquisition seed; its formal physical connection remains open.
No successful N5 contract is assumed here.

The model partitions the issued prefix into unique live identities and an ordered,
acyclic free-chain sequence; the bump suffix is unissued. Counts, termination links
and partial-list membership agree. Pop/bump allocation and nonfinal prepend preserve
this invariant for any capacity 1..28 and any class geometry satisfying the stated
stride/span bounds. Finite histories compose these steps. Final release is only a
pre-dispatch boundary: no post-release ownership or payload-frame assertion.

Reserved stride and initialized user prefix are separate. The allocator owns every
reserved stride byte even when a user asks for one byte. That request reserves an
eight-byte slot; release writes two bytes after consuming the user's loan. The
model tracks a conservative initialized prefix bounded by the requested size,
resets the guaranteed prefix to zero on allocation, and frames other live prefixes.
An explicit trailing-padding length is bounded below one stride; the 32-byte
header, reserved slot strides, each user prefix, and trailing padding are distinct
regions of the geometry. This is arithmetic separation, not a physical resource
capability. Owning uninitialized padding does not make reading it valid.

Actual source checks keep the unchanged SDK prefix and pin the complete partial
allocation/nonfinal release bodies and guards. The executed components are smaller:
two pop statements (with the intervening pointer calculation omitted), contiguous
bump/counter/full-unlink statements, release decrement, and contiguous two-byte
push/full-to-partial statements. Actual list helpers execute on typed real Slab/Heap
objects. A separately owned initialized word supplies pop; release initializes a
separately owned uninitialized u16. One arbitrary other partial-list cell and a
separate initialized word are framed. Ordinary Heap uses domain 0; HintedHeap uses
all three bands. The selected native partial list is empty before full→partial
insertion and a singleton for allocation/full-unlink or an already-partial release.
Its header's previous/next are null: populated-list insertion, middle/tail unlink
and global list-world invariants are not native claims here. An independently
selected other bin contains a singleton canary and is framed. Pop uses
`bump == capacity`; bump allocation uses `bump == count`, and release uses
`bump == capacity`. Thus variable counts/head/successor do not imply arbitrary-bump
pop coverage. Local head/successor values can be compatible with longer ghost
tails, but the native fixture owns only the selected word, not a realized chain.
The broader ghost model permits arbitrary valid chains/bump partitions and tracks
per-slab listed status; it is not a physical populated-list embedding.
This is conditional source-component coverage,
not a whole path: the integrating proof must bind the word to its actual span slot,
bind release index/pointer, and establish the complete ghost-chain correspondence.
No annotation/refactoring was added to production code. One-slot classes have no
nonfinal release; class 76 is reached by final bump/full unlink.

The first physical-span experiment at factory `a292b7ed` had a typed 32KiB payload
and tried whole partial-allocation/nonfinal paths over all classes. Its first
HintedHeap release harness timed out at the normal 90-second cap; remaining owned
Kani/CBMC jobs were stopped. There is no complete result.json and the entire source
step experiment is UNQUALIFIED. Its earlier separate model/geometry passes do not
qualify the physical paths. The final design uses exact small components with
explicit binding premises; it neither increases the cap nor suppresses pointer
checks. The known mixed byte-Slab/typed-Heap backend discrepancy is not used.

An explicit 77-row geometry specification independently checks actual stride,
span and capacity, including maximum capacity 28 and the 18 one-slot classes.
The logical witness reaches the maximum 28 identities, final bump, full→partial,
nonmonotone `[7,0,27]` chain, a reused head, and class-76 final-release boundary.
Five model controls mutate a cycle, live/free duplicate, lost tail, count or another
live initialized prefix. The last mutation preserves the partition itself but
violates the allocator step's frame relation, so it tests more than prefix bounds.
Two actual-source controls reject preserving the old user word and keeping a
previously full slab out of its partial list after release. Only each designated semantic assertion may fail.

Reproduce from a clean frozen checkout with
`python3 verification/tools/slab_chain.py all`. The default per-harness/process
cap is 90 seconds; larger caps are refused. Source-derived local inventories,
source/tool/checkout/staged metadata receipts and exact diagnostics gate admission.
Generated output remains ignored under `verification/tmp/`.

The first component run at `fb1699c1470e572e612fbe981041ddc2e2fa2da1` was
rejected because the four-step unwind bound did not close the nine-byte header
memcmp. Its four harnesses completed in 35.689s with only that unwind failure;
no positive source-step result was admitted. The reviewed bound is ten (nine
bytes plus exit), and all unwind checks remain enabled. The complete 469-test
Python suite passed on that clean source in 332.773s before this bound correction
and the explicit padding/frame-control additions. Final qualification is below.

## Historical qualification at 2e1283f3

Pinned Verus `0.2026.11.02.8bf68ee` and Kani `0.68.0` / CBMC `6.11.0`, native64,
were used unchanged through isolated private environments. No tool installation,
SDK change, runtime annotation or unchecked high-level allocator contract was
introduced. The per-harness/process cap remained 90 seconds. The four positive
component harnesses use unwind ten only to close the actual nine-byte memcmp;
scalar geometry has no loop bound, and native controls retain unwind four.

| Suite | Result | Reachable covers | Backend duration |
| --- | --- | --- | --- |
| Conditional Verus partition/history | 29/29 VCs; five controls each reject exactly one assertion, leaving 29 closed | Concrete 28-identity/nonmonotone/single-slot witnesses | — |
| Actual all-77 geometry | 1/1 harness | 5/5 | 3.645s |
| Actual conditional components, both policies | 4/4 harnesses | 16/16 | 107.172s total |
| Released user-word control | Exact designated assertion rejected | 1/1 | 0.351s |
| Full→partial list control | Exact designated assertion rejected | 1/1 | 5.811s |

The four component durations were Hinted release 24.988117s, Heap release
14.339381s, Hinted allocation 53.056202s and Heap allocation 14.789757s. Their
claims remain the conditional components described above, not complete calls.
The local manifest requires 84 source-derived semantic macro clauses across
seven native harnesses; none is learned from successful solver output. All 23
native covers are reached. The 29 mathematical VCs comprise 22 proof functions,
one recursive-spec termination check and six separately checked arithmetic blocks;
rechecking the same 29 positives in fault runs does not create additional theorems.

The complete Python verification suite passed **469 tests in 326.401s** at the
frozen source. Documentation validation passed 1,574 local links in 245 Markdown
files; research indexes were current. An independent final reconsumption checked
the original receipt digests, checkout identities/status, every source and staged
input, installed tool identities, original report/diagnostic digests, complete
source-derived obligations, reachable covers and exact semantic negative failures.
No SDK defect was found. No physical span/refinement or wasm32 claim is added.

Final ignored run basenames beneath this worktree's `verification/tmp/runs/`:

- `20261105T203840Z-slab-chain-model-940d1552`
- `20261105T203900Z-slab-chain-geometry-ae780481`
- `20261105T203914Z-slab-chain-steps-142ecda3`
- `20261105T204113Z-slab-chain-negative-7ecfa1aa`
- `20261105T204123Z-slab-chain-list-negative-bf1daa62`

The incomplete physical-span trial and the rejected unwind-four component trial
remain explicitly unqualified. Final outputs are retained for integration review;
superseded model/geometry outputs and frontend scratch have been removed. No
generated evidence is committed.

## Review follow-up: positive fault invalidity

The historical 29-VC run above is not relabeled. Five additional self-contained
positive theorems now prove the canonical cycle, duplicate, lost-tail and count
mutants violate the partition, and that the live-prefix mutant preserves the
partition but is not an allowed step. Each also establishes the valid base witness;
the duplicate theorem exposes simultaneous live/free ownership, and the frame
theorem exposes the changed still-live request. Exact wrong-assertion controls use
the same model constructors and invoke their positive invalidity theorem before
their designated failing assertion. Thus a mere failure to prove an invalid-state
assertion is not the evidence of invalidity.

The reviewed inventory now has 34 VCs: 27 proof functions, one recursive-spec
termination check and six arithmetic blocks. Source/type guards and all native
Rust fixtures are unchanged; their native results and 469-test result remain
historical at `2e1283f3`. This model/docs-only follow-up qualifies the new model
and its five exact fault controls separately.

Follow-up qualified factory: `bd79b40c23b7bcdee338a6ec0df206dabf30f0e6`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. At that clean frozen source the
unchanged pinned Verus tool closed **34/34 VCs** in the independent positive
crate. All five wrong-assertion controls then rejected exactly their designated
assertion, with all 34 positive obligations still closed in every run. Each
invalidity theorem therefore succeeds independently of the corresponding negative
failure; the latter is not being interpreted as a solver-produced counterexample.
The 90-second cap and complete-crate/source/tool/diagnostic checks are unchanged.

Nine focused component/admission tests passed in 0.367s; 43 common Kani admission
tests passed in 15.231s. The coupling regression checks that the negative control
uses the constructor named in the positive theorem's postcondition and invokes
that theorem. Its initial body-only inspection missed two postcondition-only
references and was corrected; no mathematical invalidity theorem failed.
Documentation and research-index checks passed. The earlier 469-test qualification
was preserved as historical and was not relabeled or rerun for this scoped delta.

The final ignored model run is
`20261105T212510Z-slab-chain-model-866f83df`. Its original input-receipt SHA256 is
`db5370796a95eb271c9a0312c43aff6fb4faa07fb780c5419639d2df25a20040`.
Independent final reconsumption passed all six reports, exact negative diagnostics,
source and staged hashes, clean factory/SDK identities, reviewed inventory and
installed archive/executable identities. Native fixture source/type guards are
byte-for-byte unchanged from the historical source; their results are not rerun
or claimed fresh here. No SDK/runtime change, new assumption, populated-list
embedding or arbitrary-bump native pop theorem is introduced.
