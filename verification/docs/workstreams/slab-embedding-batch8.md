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

The final frozen source identity and output inventory are reported separately;
intermediate feasibility runs are not qualified evidence. Installed tools stay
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
the selected classes. The unused upper256 bytes in class0 are an explicit frame.

For either class, `bump` is arbitrary in `3..=capacity`. Free cells form the
nonmonotone chain `2 -> 0 -> NO_SLOT`; `live + free_length == bump`. Cell1 is an
existing live neighbor. Cells3 through `bump - 1` are represented by an aggregate
unchanged other-live prefix within the residual span; no separate external
capabilities or allocation history are claimed. Bytes beyond bump and residual
span bytes are also framed as their supplied MaybeUninit values.

The actual selected free-head statements pop2, then0. Their returned pointers
are bound to those exact disjoint cell permissions, so ownership is distinct.
The requested view and padding borrow a noncopy whole-stride `LiveTicket`.
Before release, cell2's requested view and padding loans end. Passing the ticket
by value consumes its live authority before the actual u16 link-word write.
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

The nonfinal release specialization preserves the actual `was_full`/decrement
prefix and index/write/relink tail. Its checked counter premises establish that
live remains nonzero. Layout classification, `span_base`, fresh slab creation
and final span return are not part of this source theorem.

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
covers are reconsumed. Word-manifest bytes are retained and source-digest bound
before authentication; the same parsed inventory is used throughout. Each word
negative's unique failed check must equal its authored full source Obligation,
including file/line/column/category/description. Resealed metadata/staging,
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

This is a checked local construction/transition API with supplied backing. B8-4
constructs a local buddy span but exports neither a general span-origin API nor
external-old-span capability history. Therefore no automatic whole-allocator
handoff is assumed here. Fresh creation/final return, other classes, Hinted
owning construction, arbitrary allocation/free histories and a real collection
consumer remain downstream work. All proof annotations/fixtures stay outside
SDK product builds, so this lane changes neither product instructions nor Wasm.
