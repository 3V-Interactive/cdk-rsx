# Buddy existing-bin acquisition with owned bytes

Implementation baseline: factory `445aeec0315040eacd5f8761cdc6652b962433af`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The SDK is unchanged. This is the
first bounded physical-byte consumer of the checked buddy acquisition path. It
does not establish a whole allocator or a physical PageSource constructor.

The [checked shadow](../../proofs/allocator/creusot/buddy_owner.rs) follows the
actual ordinary `Heap` existing-bin arm, for band zero and requested order six
or seven. The [runner](../../tools/buddy_owner.py) copies the exact search prefix
and complete selection/removal/split/count/rebin/pointer suffix. Its one explicit
path cut removes band normalization and the fresh-source branch, retaining the
existing-page expression. Strict erasure binds the checked body to this selected
source arm. It is not an erasure theorem for the complete `acquire_span` method.

## Supplied page and resources

One real native `PageImage` owns the header, reserved padding and
`[MaybeUninit<u8>; 65024]` payload. Its compile-time assertions bind native64
PageHeader size 88, payload offset 512, and whole-object size/alignment 65536.
The algorithm's raw base originates at the whole object before field
projections. It is never derived through a header-only mutable reborrow. No
whole-object mutable reborrow occurs while the disjoint field loans are live.
The current projection creates its temporary header/payload references only
through the parent-derived raw fields; it does not reborrow `image.header` or
`image.payload` after creating the parent raw pointer.

The checked caller takes this page by value with arbitrary initialized or
uninitialized payload bytes and constructs only its small fixed seed header.
The seed embeds one singleton page in bin seven; every other page bin is null.
Its six pre-existing allocations correspond to the following supplied forest:

| Region | Interval |
| --- | --- |
| Reserved header and padding | `[0, 512)` |
| Six old spans | `[512,1024)`, `[1024,2048)`, `[2048,4096)`, `[4096,8192)`, `[8192,16384)`, `[16384,32768)` |
| One free order-seven node | `[32768,65536)` |

This is an admitted concrete initial state, not a reconstruction of the six
allocations' history. The old spans are represented by one owned byte prefix,
not six separately issued external capabilities. Allocation while independent
old mutable borrows remain outside this caller is not covered. Header permissions do not manufacture payload authority:
disjoint references projected through that same parent raw pointer supply the
two permissions.

The actual checked transition selects offset 32768, removes its free node,
executes zero or one split, increments the live count from six to seven and
rebins or exhausts the page. All page-bin slots and the fixed header's free
words/summaries are specified exactly. Partial slab-head arrays are not part of
this exported heap frame. A real permission split issues a noncopy
`Span` containing `&mut [MaybeUninit<u8>]`, of length 16384 or 32768, at the same
returned pointer. The complete old payload prefix and free complement remain
equal to their original snapshots. The client initializes its selected byte
before reading it. It does not promise zeroed or fully initialized storage.

The metadata method's exported contracts can be consumed by later checked
callers. The byte client constructs and consumes its span locally; it is not
a general public owned-allocation API, and does not yet return capabilities to
arbitrary callers.

## Explicit leaves and composition

Three local trusted declarations remain visible:

1. `page_parts_proof` is a source-audited native field-layout/origin leaf. Its
   full body is pinned to parent-raw projections followed by temporary references
   through those raw fields. The native helper mirrors both reference-to-pointer
   erasures, and its complete body/layout assertions are source-bound. The
   original parent-derived pointers remain the allocator base; the narrower
   permission-constructor return pointers are discarded. This assumes those
   pointers remain valid for the listed disjoint accesses while the owner stays
   live and unmoved. It is not a formal Rust provenance/ABI, Stacked Borrows or
   Tree Borrows theorem, and no Miri result is claimed. See the
   [physical review follow-up](../../../research/verification/reviews/physical-review-batch8.md).
2. `page_add` is the narrow standard raw-add leaf for a supplied same-page
   payload origin and in-range byte offset. Its postconditions state both byte
   and MaybeUninit-relative pointer identities. Cross-type pointer arithmetic
   is explicit here, rather than inferred from address equality alone.
3. `link_page_import` retains the complete actual SDK body and a reviewed
   contract hash. Its empty-target-bin field/frame contract is independently
   freshly qualified through the existing native bin producers, including both
   heap policies and their exact negatives. A fixed three-suite bin-only gate
   shares the original complete record validator; the existing full-family
   gate still requires its additional counter/history producers. Missing,
   extra, duplicate and nonstandard suite collections are refused. The current frontend cannot erase
   a `Perm::as_mut` whose receiver is a computed page-bin expression, even when
   the corresponding nonempty-head branch is unreachable in this seed.

Unlink and rebin are checked source-erased shadows. Existing denominator64 numeric and clear contracts retain their explicit
independently qualified primitive bridges. The actual bounded split body uses
the checked set-free field contract; it does not import the unrelated N1
pointwise footprint model or generic split/release conservation theorem. No trusted whole-acquisition stub, new axiom of payload ownership, or
conjunction of unrelated proof views is introduced. The loaded closure contains seven checked geometry/set/largest-order helpers,
two existing primitive resource witnesses and the six new reports. Unused
minimum, N1 footprint, release/count/history clients and their trusted
declarations are omitted. Their historical proof identities and separate
model/resource scope remain unchanged.

The runner enumerates the complete fresh translation before proving, binds
source/staging/checkout/tool/configuration identities, qualifies every consumed
native producer, and revalidates them after consumption. Logical controls must
leave exactly one designated main leaf open with every support/import goal
closed. The body control must fail the exact source-arm erasure check.

## Qualification

The positive and complement control run at frozen factory
`67a75a12e6096ad82134513578579e67f6b03182`, with the SDK identity above.
The positive has **15 reports, 97 independently inventoried goals and 248
closed leaves**. Its six new reports contribute **66 goals and 212 leaves**;
the nine reused helper/resource reports contribute 31 goals and 36 leaves.
Every consumed source producer is fresh: eleven positive native harnesses,
all 33 positive covers and four designated native negatives per logical run.
The fixed canonical three-bin family is admitted through the same complete
source/staging/tool/obligation validator as the existing full-family gate.

| Control | Frozen source | Required and observed result |
| --- | --- | --- |
| Incorrect pointer offset | `ffacb1a9356050fd18c28f4c1522a89a1dc7ed7d` | Retains true `Some +32768`, adds false `Some +32769`; all 15 reports/97 goals, 252 closed leaves and exactly one open acquisition main leaf. |
| Incorrect free complement | `67a75a12` | Retains exact complement length, adds false length one; all 15 reports/97 goals, 351 closed leaves and exactly one open byte-client main leaf. |
| Changed actual count body | `ffacb1a9` | Changing `live_spans += 1` to `+= 2` fails exactly the acquisition shadow's strict-erasure check before solver qualification. |

| Phase | Ignored output ID |
| --- | --- |
| Qualified positive | `buddy-owner-20261106T003317Z-positive-6ce2fa78` |
| Actual offset control | `buddy-owner-20261106T004550Z-wrong-origin-c673078f` |
| Complement control | `buddy-owner-20261106T004008Z-wrong-complement-40845546` |
| Final body erasure | `buddy-owner-20261106T004548Z-erasure-40a828f0` |
| Complete SDK native witness | `buddy-owner-native-20261106T004549Z-d73c5924` |

The original `67a75a12` run historically called `wrong-origin` added a false
`None` postcondition. It checks successful return shape, not pointer-origin
distinguishability, and is not counted as origin coverage. Source `ffacb1a9`
changes only that control template and its regression test. The independently
reconstructed positive and complement stages remain byte-identical across all
nine staged inputs to their accepted `67a75a12` originals; their historical
receipt identities are preserved rather than relabeled. The revised offset
control freshly requalifies every consumed producer at `ffacb1a9`.

The complete-SDK native owning witness also passes freshly at `ffacb1a9`, as
does the same-source erasure control. All 53 focused buddy tests and 21
full/bin-only provenance/family mutation tests pass at `67a75a12`; the seven
owning-runner tests pass again at `ffacb1a9`. Documentation and research-index
checks pass. No owned verifier, compiler, runner or advisory lease remains at
handoff. Generated final reports are retained ignored for integration review.
There is no SDK or runtime change, and the runtime-fix counter is unchanged.

The standalone native witness executes the complete unmodified SDK
`acquire_span` in both order cases on the real same-page fixture, checks its
returned offset, exact bins/count, selected byte and surviving old byte. Its
PageSource panics if unexpectedly called. These are finite native witnesses;
they do not establish a whole-page symbolic theorem or general allocator
history.

Earlier unqualified diagnostics exposed fixture/frontend boundaries: a raw
pointer originally derived from a header-only reference was corrected to the
parent-raw origin; an ordinary tuple containing Ghost could not erase to a
different native tuple; the computed-bin receiver needs the explicit native
link import; typed pointer offsets and slice metadata needed explicit laws;
field loans needed stable tokens and explicit resolution. A huge concrete
payload initializer was replaced by an actually owned page parameter, covering
arbitrary initialization state. The pure byte client needs no bitvector solver mode; its positive main can
close directly after explicit slice metadata/extensionality cuts. Failed or
partial SMT trials are not proofs. An initial minimal-stage translation
correctly refused duplicate adjacent helper extraction. A test cohort was
invalidated by editing source while it was still active, was refused, and was
repeated only after a fresh clean freeze; it is not a tool or runtime defect.
The old broader stage was explicitly refused at `d223e845`: all six new
reports closed and all 20 native positives/seven designated negatives passed,
but the unchanged `free_count_checked` support main closed only 19/20 leaves.
This is not a qualified 31-report result. The narrowed consumer omits that
unconsumed release/count family and qualifies its actual dependency closure
freshly; it does not replay or relabel the older free-count qualifications
recorded in [split-loop composition](buddy-acquire-batch6.md).

The first full invocation correctly refused a fresh N1 iteration producer
before SMT because its consumer expected a superseded metadata spelling and
omitted the receipt helper from its exact source inventory. The narrow repair
at `8d5fa22e` adopts only the current protocol; ordinary numeric/bitmap receipts
stay unchanged. A separate fresh iteration pair at that exact source passed
all five positives, 17 covers, its designated negative and sealed original
receipt/staging/source/tool consumption. Root integrated that helper separately
as `a42a03b3`; this does not qualify the owning-acquisition proof. The narrowed
consumer does not import that unrelated iteration contract.

Fresh physical provisioning, arbitrary valid forests, populated page lists,
HintedHeap byte ownership, general size/order/band selection, unique allocation
histories, deallocation/final page return, downstream slab/collection ownership
and compiled Wasm remain later boundaries. A supplied valid span can seed the
next slab embedding workstream; this result does not silently prove that handoff.
No production instruction path, layout or SDK source changes. No product speed
or Wasm-size measurement is claimed. The existing five-second median/1000-MB/depth-six
SMT profile and native harness caps are unchanged.

```sh
python3 verification/tools/buddy_owner.py all
python3 verification/tools/buddy_owner.py native
python3 -B tests/verification/run.py discover -p 'test_buddy*.py'
```

All generated reports, receipts, translations and logs stay ignored. Only proof
source, the runner, reusable tests and this authored scope are committed.
