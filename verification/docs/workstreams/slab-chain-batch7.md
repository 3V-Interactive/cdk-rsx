# N6 slab chain, live slots and bump partition

SDK source: `409a7176096c06c2dd9b7e491e8dc630951e83b4`. Source qualification is
pending. Frontend feasibility closed the Verus model; it is not a frozen-source
qualification receipt.

This work separates a conditional mathematical invariant from actual-source
checks. Neither establishes a whole allocator theorem. An integrating proof must
own the entire correctly aligned span, bind the actual header and free-word cells
to the ghost state, consume/restore client loans, supply valid list ownership, and
connect fresh acquisition/final retirement to the buddy capability. N5 establishes
an acquisition seed separately; no successful N5 contract is assumed here.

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
Owning uninitialized padding does not make reading it valid.

Actual source checks use the unchanged SDK prefix and existing exact, source-pinned
partial allocation and nonfinal release fragments. The complete original release
guard and both path blocks remain pinned. Release executes the prefix, checks the
same live header is positive, and executes the else body without reconstruction.
The native local fixture deliberately has at most two reusable identities, with
arbitrary valid indices/successor, and otherwise live issued slots. It is not a
realization of every general ghost chain. Typed real Slab/Heap objects and a real
aligned uninitialized payload owner avoid the quarantined mixed byte-Slab/typed-Heap
Kani representation. Ordinary Heap uses domain 0; HintedHeap uses all three bands.
One arbitrary initialized payload byte is framed outside the released two-byte word.
One-slot classes have no nonfinal release; class 76 is reached by final bump/full unlink.

An explicit 77-row geometry specification independently checks actual stride,
span and capacity, including maximum capacity 28 and the 18 one-slot classes.
The logical witness reaches the maximum 28 identities, final bump, full→partial,
nonmonotone `[7,0,27]` chain, a reused head, and class-76 final-release boundary.
Five model controls mutate a cycle, live/free duplicate, lost tail, count or another
live initialized prefix. A separate actual-source control rejects preserving the
old user word after release. Only each designated semantic assertion may fail.

Reproduce from a clean frozen checkout with
`python3 verification/tools/slab_chain.py all`. The default per-harness/process
cap is 90 seconds; larger caps are refused. Source-derived local inventories,
source/tool/checkout/staged metadata receipts and exact diagnostics gate admission.
Generated output remains ignored under `verification/tmp/`.
