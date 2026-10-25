# Delta compact-path refinement, 2026-10-23

Candidate worktree: `delta-refine`, based on `e37d3073`. Owned source files are
`src/graph/delta.rs` and `tests/graph_delta.rs` in
`ver1/crates/cdk-rsx-collections-minima`. No public API or persisted representation
changes. No compatibility readers, journals, shared runtime, fixture or harness
changes.

The first optimized implementation (`8ade22ee`) saved decoded 32-byte branches
alongside pointers in 96-entry paths. Each path occupied 3,848 bytes. Native
provider traffic improved, but the measured normal IC pair regressed on 48 of
70 Delta query/mutation cases. Sparse intersections gained exactly 160,000
heap-page instructions; total increases were 177,707.28 unfiltered and
168,853.28 filtered. Sparse population rose from 14.254M to 25.529M instructions
with the same 4.000M heap fees across six updates. These are supplied measurements
from the build coordinator, preserved in `final-normal-tables`; I have not
relabelled native byte reductions as IC improvements.

Those observations support two separate hypotheses: larger live paths cross
additional tracked heap regions, while moving full Search/Option/Path records
by value costs copies even when the saved words are `MaybeUninit`. Equal page
fees on population rule out additional heap-region fees as the sole population
cause.

## Direct evidence for the copy cost

I inspected the preserved `ic-{before,after}-final-normal/result.json` profiles
and used the installed official `wasm2wat --enable-all --no-debug-names` on their
exact recorded primary Wasm files. No new artifact or build was created.
`delta-sparse / scan-hot` has equal 560,000 heap fees and identical API/stable
fees. Dynamic `bulk_length` instructions increase from 9,667 to 18,651 (+8,984),
while static instructions decrease by 197. Total 583,973 -> 592,760 (+8,787).

The observed bytecode explains the entire 8,984 dynamic increase:

| Artifact | Function | Observed bulk operations | Stack frame |
| --- | --- | --- | ---: |
| BEFORE `40a5a8ab…` | 420 | `memory.fill` 768 + 96, `memory.copy` 872 | 896 |
| BEFORE `40a5a8ab…` | 435 | `memory.copy` 856 | 3,360 |
| cached AFTER `f5e80e59…` | 425 | `memory.copy` 3,848 | 3,872 |
| cached AFTER `f5e80e59…` | 443 | two `memory.copy` 3,864 | 12,144 |

The corresponding dynamic profile sites each have one event; the listed cost
is therefore 11,576 AFTER minus 2,592 BEFORE = 8,984. Other bulk-charge totals
in that call are equal. Function indices are artifact-local, not stable source
identities. The byte counts coincide with Path/Search sizes, and source review
connects them to by-value path handling; the existence/cost of those copies is
directly observed. The relationship to population's much larger regression
remains a hypothesis without its own captured bulk ledger.

The refinement:

- A path is now 96 `MaybeUninit<u64>` words and one length: exactly 776 bytes
  on native64/wasm64. A mutation word packs the branch pointer and direction in
  an unused alignment bit. Search adds root and leaf pointers, totaling 792 bytes.
- The two reverse preflight paths occupy 1,552 bytes (two Search records occupy
  1,584 bytes), versus 7,696 bytes of decoded paths previously. Both orientation
  leaf snapshots are 512 bytes each; each bounded merge array is 512 bytes.
  Rewriting a segment constructs a further temporary 512-byte Leaf. The caller's
  shared 4,096-byte NodeBuffer is separate. These are source object sizes, not a
  claim about compiler-generated stack frames or tracked-region counts.
- Search fills a borrowed Search; apply_orientation and repair_path borrow it
  and its path. Incoming preflight no longer passes a Search through
  `Option<(Search, Leaf)>`. No helper returns or takes a path by value.
- Scan paths store pending right-subtree pointers when taking a left edge.
  Successor pops one and follows its left spine. Already visited ancestors are
  never reread, preserving one branch read per directory branch on full scans
  without retaining decoded branches. Scans/compaction keep one 776-byte path.
- Scalar edge lookup remains path-free. Clean-base materialization still skips
  delta editing and sorting. AVL repair retains the same pointer+height early
  stop; changed ancestors are reread only when repair reaches them.

Safety: push initializes exactly one occupied word after checking capacity;
pop removes only the final initialized Copy word. Empty and reused slots are
never read or dropped. Unit coverage fills, overflows, drains and reuses all
96 positions three times, and asserts exact path/Search sizes. Further tests
inject every outgoing+incoming preflight read failure on two multi-level hubs
and prove no writes or logical changes; scan traffic proves one read per
branch and segment on a permuted 2,048-edge labelled hub. Existing tests retain
std-oracle behavior, rotations/deletion/reuse, tombstones, compaction and cursor
staleness, reverse exactness, revision and rejection coverage.

Status: committed candidate `e87b46f83db93a0e25b7398eb92c9fa9aa671a73`;
formatting and diff whitespace checks pass. The sole coordinator integrated its
exact blobs together with the PMA refinement as `d41a4128`; the full Minima
native gate passed all 429 tests (one existing test ignored), including all nine
Delta integration tests and the private path unit. It captured 150 provider
traffic rows and matched compiled exact-source policy `28cd5170…`. Canonical
companions and matched actual IC measurements are in progress. These native
results do not establish that the actual IC regressions are resolved.
