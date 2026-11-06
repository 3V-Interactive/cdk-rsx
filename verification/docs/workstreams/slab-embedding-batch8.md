# B8-5: source-selected slab cells and populated local list frames

This lane connects two actual free words to disjoint cell permissions inside
one supplied slab span. It does not assume that the header's permission owns
the payload. Production SDK source remains unchanged.

## Source, reproduction and execution boundary

The worktree starts at factory `cf842f56666c24538086089c401b2875055a07ea` and
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The implementation comes from
`ver1/crates/cdk-rsx-platform/src/transient.rs`. Proof code lives in
`verification/proofs/allocator/creusot/slab_embedding.rs`; physical construction
in `allocator/shared/slab_embedding_source.rs`; the complete-SDK native caller
in `allocator/native/slab_embedding.rs`. Run:

```sh
python3 -m unittest discover -s verification/tools -p 'test_slab_embedding*.py'
python3 verification/tools/slab_embedding.py all
```

Final qualification uses clean factory
`a8575dcd31d50bca3006aac7a7522c72b35222c3` and the unchanged SDK pin above.
This notes update is a later documentation-only commit. Intermediate feasibility
runs are not qualified evidence. Installed tools stay
immutable. SMT keeps the standard five-second/1000-MB solver slices and depth
six; each native harness has the normal 90-second cap. No full64KiB Kani acquire
attempt, budget increase, tool rebuild or runtime proof adaptation is used.

## Exact checked scope

The checked caller accepts three existing `SlabImage` objects **by value**.
It constructs valid scalar headers without reconstructing their reserved array,
avoiding the existing frontend's array-Repeat boundary. Each object supplies a
512-byte, 512-aligned backing allocation: actual header32 plus MaybeUninit
payload480. Class0 uses an extent256, stride8, capacity28 and request1; class15
uses extent512, stride128, capacity3 and request121. These requests really map to
the selected classes. Class0 deliberately supplies 512-byte alignment, stronger
than the real class0 256-byte span alignment. The unused upper256 bytes in
class0 are an explicit frame.

For either class, `bump` is arbitrary in `3..=capacity`. Free cells form the
nonmonotone chain `2 -> 0 -> NO_SLOT`; `live + free_length == bump`. Cell1 is an
existing live neighbor. Cells3 through `bump - 1` are represented by an aggregate
unchanged other-live prefix within the residual span; no separate external
capabilities or allocation history are claimed. Bytes beyond bump and residual
span bytes are also framed as their supplied MaybeUninit values.

The actual selected free-head statements pop2, then0. Their returned pointers
are bound to those exact disjoint cell permissions, so ownership is distinct.
The caller retains each split cell `Perm` and lends its mutable permission to
a noncopy whole-stride `LiveTicket`; pop itself only borrows `&Perm`. The
requested view and padding borrow that ticket. Before release, cell2's
requested view and padding loans end. Passing the ticket by value consumes
this borrowed live authority before the actual u16 link-word write. It does
not transfer ownership of the slab: free cells stay with the caller's retained
permissions and are not moved into a ghost slab invariant.
After nonfinal release, a third actual pop returns cell2 again while cell0's
requested view and cell1's requested view remain live. The still-live cell0/cell1 initialized sentinel bytes, entire requested
MaybeUninit views and padding survive, as do other-live/residual bytes, other
slab payloads and the class0 outside frame. The consumed stride overwrites
exactly bytes0/1: for request1 this also changes padding byte1; its bytes2 onward
are framed. This is not a promise
that every byte of a requested view was initially initialized.

Checked `unlink_slab` and a three-header caller establish local middle, tail
and head removal frames. A separate link import installs a node before an
existing populated head. Every unrelated heap partial bin and page bin is
framed; headers' free/bump/live/domain/reserved fields are preserved when only
links change. Removed nodes retain the stale links the implementation actually
leaves. No arbitrary global list/history invariant is inferred.

## Source selection and explicit trusted leaves

The full partial-allocation method has an uninitialized lexical `let index;`
that strict erasure currently cannot normalize. The named free-head pop keeps
every actual selected statement from `index = (*slab).free` through the u16
read, live increment, optional unlink and returned pointer expression, plus its
actual stride statement. An ordinary prebound mutable u16 parameter supplies
the lexical binding; its input is overwritten before any read. The caller
proves the nonempty free head. Bump selection/full `allocate` are excluded from
the source-erasure theorem. The complete-SDK native witness exercises the full
public allocate/release methods as a finite complement, not a replacement.

The nonfinal release specialization requires `free == NO_SLOT` and
`live == bump`; it writes `NO_SLOT` into the returned cell. Pushing onto an
already nonempty free chain remains open. It preserves the actual
`was_full`/decrement prefix and index/write/relink tail, and its checked counter
premises establish that live remains nonzero. Class15 admits only bump3, so
its release exercises the full-slab/relink case; the nonfull case is class0.
Layout classification, `span_base`, fresh slab creation and final span return
are not part of this source theorem.

Five complete contract/body pins delimit the trusted leaves:

- The same-object physical projection derives original header and payload raw
  pointers from the whole `SlabImage` parent before subloans. Header/payload
  references then descend through that raw parent, never through a new whole
  `&mut` while subloans live. Actual repr, sizes, offsets and alignment are
  compile-time guarded, and the native helper mirrors these subloans. This
  remains a narrow trusted Rust provenance/projection premise; neither SMT nor
  the native witness proves universal Stacked/Tree Borrows semantics. No Miri
  result is claimed.
- Raw `add` requires the actual supplied span bounds, correct cell ward and
  alignment, and returns the corresponding pointer/address. Header permission
  alone supplies none of those cell capabilities.
- Native **little-endian** u16 `read` requires two initialized bytes: encoded
  low byte then high byte. `write` initializes exactly those bytes as low then
  high and frames bytes2 onward. Symbolic native eight-byte word harnesses and
  exact read-order/write-tail controls qualify this narrow correspondence.
  Their eight-byte backing is not a theorem about every128-byte object or the
  entire Rust memory model; the general raw primitive frame stays explicit TCB.
- Actual unchanged `link_slab` field/frame contract is imported because the
  frontend cannot normalize `Perm::as_mut(*head, ...)` on the computed receiver.
  Its complete body and contract are pinned. Existing actual slab-links
  ordinary/Hinted positive harnesses and predecessor negative are freshly
  qualified with every original authored assertion/cover. The checked caller
  establishes its own embedding and preconditions; this import does not supply
  a general populated-list theorem.

Actual all77 native scalar geometry is separately refreshed for stride/slots;
only classes0/15 are consumed by the owning proof. Checked ghost bitwise lemmas
supply alignment and exact zero/NO_SLOT byte facts. No trusted whole slab,
allocation, release or arbitrary partition stub is added.

The fixed import gate requires exactly six suites: slab-links, its designated
negative, all77 geometry, two word positive harnesses, and the two word-negative
suites. Producer checkout/source/tool identities, original metadata and exact
staging, diagnostics, complete independent authored obligations and nonvacuity
covers are reconsumed. Word, slab-geometry and generic Kani manifest bytes are
retained, sealed and source-digest bound before authentication; their same parsed inventories are
used for every strict postvalidation and reconsumption. Each native negative,
including the slab-link predecessor control, must fail its authored full source
Obligation, including file/line/column/category/description. Resealed metadata/staging,
missing obligations/covers, copied markers and manifest races have regressions.

## Controls and downstream boundary

The positive inventory covers every fresh checked function. Wrong-cell adds a
false actual returned-address offset33 while keeping true offset32. Chain-loss
claims the first pop erased its true successor0. Neighbor claims a preserved
initialized0xa5 byte became0. Each logical control must leave exactly its one
designated main leaf open with all fresh goals present; the body control changes
live increment1 to2 and must fail exactly strict erasure. `all` also executes
the complete-SDK native witness, including class0 bump3/7/28 and class15 bump3,
actual full/partial transitions and populated head/middle/tail operations.

This is a checked local construction and transition witness with supplied backing.
B8-4 constructs a local buddy span but exports neither a general span-origin API nor
external-old-span capability history. Therefore no automatic whole-allocator
handoff is assumed here. Fresh creation/final return, other classes, Hinted
owning construction, arbitrary allocation/free histories and a real collection
consumer remain downstream work. All proof annotations/fixtures stay outside
SDK product builds, so this lane changes neither product instructions nor Wasm.

## Qualification and retained attempts

The private owning caller computes request as `width - 7` and extent as
`256 * (1 + class / 15)`, with a checked equality to the original `requested`
and `extent` specifications. Both supported classes and the full arbitrary-bump
range remain in scope. This removes two executable conditional selectors from
the witness without changing the selected SDK statements, native caller,
resources, trusted leaves or frame guarantees. The old and new independently
printed inventories have the same eight files and exactly the same 102 goal
names; no goal was removed or reclassified.

Creusot 0.14.0 (`65349025c67e69fcd7479f1f420fa5904f69bc27`) and its reviewed
frontend patches, Kani 0.68.0 with the separately pinned corrected CBMC 6.11.0,
and the production native compiler
`rustc 1.101.0-nightly (7df81381d 2026-10-14)` remained unchanged. The standard
SMT five-second/1000-MB slices, depth six and 90-second Kani harness cap were
retained. These are native64 little-endian results; no Wasm, IC performance,
universal Rust aliasing or complete allocator result is inferred.

The complete `all` command exited successfully at this frozen source:

| Logical phase | Fresh reports | Exact goal population | Closed leaves | Designated open leaves |
| --- | ---: | ---: | ---: | ---: |
| Positive | 8 | 102 | 102 | 0 |
| Wrong returned cell | 8 | 102 | 208 | 1 |
| Lost free-chain successor | 8 | 102 | 558 | 1 |
| Changed live neighbor | 8 | 102 | 558 | 1 |

Every control retains the full independent goal inventory and closes every
supporting obligation. Strict erasure rejects only the intended
`pop_allocate_proof` body mutation. The complete-SDK native executable then
passes its four owning cases and two populated-list cases described above.
Repeated support proofs in fault runs are not counted as additional theorems.

| Native import suite | Harness result | Authored assertions/covers | Backend duration |
| --- | --- | ---: | ---: |
| `slab-links` | 6/6 pass | 68/18 | 283.973s |
| `slab-links-negative` | Exact designated failure | 3/1 | 0.169s |
| `slab-chain-geometry` | 1/1 pass | 11/5 | 2.983s |
| `slab-embedding-words` | 2/2 pass | 6/6 | 0.642s |
| `slab-embedding-word-read-negative` | Exact designated failure | 4/1 | 0.205s |
| `slab-embedding-word-write-negative` | Exact designated failure | 4/1 | 0.212s |

The complete native import family has 128 independent authored obligations:
96 assertions and 32 covers. All 32 covers are reached. Its nine positive
harnesses close; each of the three native negatives fails only its unique
designated assertion. Source, exact staging, checkout status, installed tool
identity, original report/log digests and complete authored obligation identities
are checked again before and after each logical phase using one retained family
and one retained parsed word manifest. The final standalone native witness uses
the complete unchanged SDK module and reaches its exact success sentinel.

The local source/admission regression suite passed 16 tests in 5.041s at the
frozen source. Documentation validation passed 1,697 local links in 266 Markdown
files, and the research indexes are current. A separate post-run recheck matched all
original source/staged inventories, installed tools, exact fresh printed goal
populations, native report families and the native artifact/sentinel inventory
before this documentation-only update.
Generated reports, translations, binaries and diagnostic tasks remain ignored
under this worktree's `verification/tmp/` for integration review; none is committed.

Earlier attempts retain their historical source identities:

- `6875287c` failed to compile because the proof omitted the explicit `Perm`
  import. `5d429ca5` and `d3bb3419` failed strict link erasure at the computed
  bin receiver; the final source uses the explicit pinned link import described
  above. No compiler failure is accepted as a logical control.
- The list experiment at `5d0d185c` and cell/list experiment at `79e37f85` were
  explicitly unqualified feasibility runs. The latter left correspondence
  obligations open. The `05ac3313` diagnostic closed eight files after using
  parent-derived subloans and checked word lemmas, but lacked fresh native
  import admission and is not qualified evidence.
- Intermediate proof-authoring attempts hit the existing annotation expansion,
  integer-logic typing, uninitialized lexical-index erasure and byte-cut typing
  boundaries. The selected pop path, grouped clauses and explicit byte-cut types
  replaced those attempts without changing product code or verifier budgets.
- At `44fa6fb41a50e4d1f2774304d9556f8a605dd445`, a positive run closed eight
  reports/102 goals/102 leaves with its six-suite native family. Its separate
  complete-SDK native witness was
  `slab-embedding-native-20261106T023238Z-3991cb51`. These are historical results;
  the later admission repair binds retained manifest bytes before authentication
  and requires the exact full source identity of each word-negative failure.
- At `3879d6eee85e9739cfe192c7169e71058717831d`, the first `all` attempt admitted
  its fresh native family and positive eight reports/102 goals/102 leaves.
  Wrong-cell rejected exactly one leaf with 208 closed leaves. Chain-loss then
  left 454 closed and **two** open leaves in its designated main caller, so the
  gate correctly refused the cohort and stopped before neighbor, erasure and
  final native.
  Replay showed both opens were the same false free-head assertion, split into
  class-zero/extent256 and class-fifteen/extent512 executable selector paths.
  The proof-only arithmetic selector repair above preserves both geometries and
  removes this duplicated control path; no admission rule or cap was relaxed.

Final ignored output basenames beneath `verification/tmp/`:

- Positive: `slab-embedding-20261106T025523Z-positive-d3265f07`
- Wrong cell: `slab-embedding-20261106T030145Z-wrong-cell-5683091f`
- Chain loss: `slab-embedding-20261106T030330Z-chain-loss-6c5fccef`
- Neighbor: `slab-embedding-20261106T030533Z-neighbor-39bf5af5`
- Erasure: `slab-embedding-20261106T030735Z-erasure-2f88db37`
- Complete-SDK native: `slab-embedding-native-20261106T030737Z-7ca2425a`

The retained native import producers beneath `verification/tmp/runs/` are:

- `20261106T025536Z-slab-links-cd2da022`
- `20261106T030029Z-slab-links-negative-c34b1e87`
- `20261106T030035Z-slab-chain-geometry-8772b69f`
- `20261106T030044Z-slab-embedding-words-68fe02e1`
- `20261106T030048Z-slab-embedding-word-read-negative-f6c48207`
- `20261106T030052Z-slab-embedding-word-write-negative-7a1dc59a`

The historical refused chain-loss output is
`slab-embedding-20261106T025012Z-chain-loss-d1b52f38`; its failed two-leaf report
and read-only replay diagnostic remain available for review. Qualification ended
with no owned jobs running and both slab/Kani locks released. No SDK defect or
runtime change was found in this lane. The two previously recorded runtime
findings remain separate from this proof/admission work; this lane adds none.

## Per-case caller follow-up

At clean factory `4663f3fcabc45cad504be22cb73739b2a5b97b64` with the unchanged
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, the complete slab `all` command
freshly qualifies the unchanged positive Rust source and all prior controls,
then adds three guarded cell-context probes and two guarded populated-list
probes. Each retains all eight reports and 102 independently printed goals.
The positive closes 102 leaves; the three new cell probes each close 558 leaves
with exactly one designated open, and each list probe closes 355 with exactly
one designated open. All supporting goals close.

The cell probes follow release, reuse and every original frame; the list probes
follow all actual list steps, field/bin frames and ownership returns. Read-only
replays identify their sole open tasks at the injected guarded assertions and
preserve the original report bytes. They probe each declared case bucket,
not universal satisfiability of every input. Concrete valid cases remain the
separate complete-SDK native witness. The same retained six-suite family is
reconsumed throughout; erasure and final native
`slab-embedding-native-20261106T040612Z-1f3720c9` pass. Exact commands, case
populations and output identities are in the
[per-case control report](case-controls-batch8.md). Historical qualifications
above retain their original source identities; no positive premise, frame,
trusted leaf or product code changed.
