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
all three bands. Counts, head and successor indices are variable, including states
compatible with longer ghost tails. This is conditional source-component coverage,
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
