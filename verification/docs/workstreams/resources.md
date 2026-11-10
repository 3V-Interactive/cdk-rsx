# Byte resources for actual page-pool callers

Factory baseline `430ec478`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source is unchanged.
The complete combined resource/initialization positive qualifies at `29d92b04`:
180 admitted reports, 657 freshly inventoried main/imported goals and 2,613
closed leaves. All seven resource controls, eleven common controls and both
native-zero controls pass at their recorded `29d92b04`/`a7bcc7d6` identities.
The [parallel report](../../../research/verification/qualifications/batches1-5.md) preserves the failed predecessors and
final source/format equivalence checks.

The final source `29d92b04` freshly inventories 180 admitted files/657
main-imported goals, alongside twenty original-derived files/twenty-five goals
explicitly unproved. Its focused actual initializer passes seven reports,
43 goals and 412 leaves. The complete positive and controls now pass as above;
the earlier 179-file checkpoints below keep their original identities.

The follow-up actual claim producer closes at `6f45aa71`: one complete report,
52 main/imported goals and 400 leaves after fresh 179-file/657-goal enumeration.
That component removed the former outstanding claim producer before the later
complete replay above. Its checked tuple-history extensionality lemma adds no trust leaf.

## Real origin and separated authority

The [admission client](../../proofs/page-pool/creusot/resource_admission.rs)
starts with an actual exclusive native byte image. `Perm::from_mut` supplies
its real pointer and permission; the existing liveness API justifies pointer
addition within that image. Checked code splits its authority into root bytes
`[0,512)`, metadata `[512,65536)`, and payload `[65536,image.len())`.
No trusted resource constructor, invented backing key or aligned Vec premise is
introduced.

Only the metadata byte permission reaches the page-pool mutators. A separate
actual shared root reference stays live while source-erased Pool operations
mutate metadata. The original byte owner regains the final image after all
loans end. Named ghost reborrows keep each outer guard alive until its inner
permission is restored; checked sequence joins reconnect the bytes to the
original owner.

The former whole-page `Perm<*const [u64]>` surrogate is replaced by the actual
metadata-only `Perm<*const [u8]>`. Its word view decodes unaligned little-endian
bytes. Word indices below `512/8` are mathematical zero padding, **not actual
root contents**. Actual root preservation follows from the disjoint byte loan.
Admission requires the exact metadata extent, not merely its length divided by
eight. Full numeric extent bounds do not themselves prove allocation provenance.

## Receiver and payload binding

The proof-only `ResourceBacking` models the receiver's base, independent page
observation, present payload bytes and ultimate payload-borrow image. Binding
includes both base and count: a same-base receiver with a different cached count
cannot consume the resource. Payload length is exactly `(pages-1)*65536`, and
clean-page facts imply zero bytes in that actual payload view.

The fixed [BorrowedBacking](../../proofs/provider/creusot/borrowed_backing.rs)
owns the actual disjoint mutable payload slice. Its base/page observations,
no-growth behavior and clearing body have checked source-erasure shadows.
Metadata operations frame both present payload values and the ultimate borrow
separately; the control loan also frames its exact fat pointer and ultimate
permission. These frames reconnect mutations through `into_backing` and loan
resolution instead of granting an independent ghost sequence.

`ResourceBacking` is unsafe proof-side modeling, not automatic admission.
An implementation must qualify **all imported primitive obligations** used by
its caller: observations, control/payload authority, zeroing, growth/pinning,
failure effects and present/future frames. Two correct observation methods alone
do not establish those laws.

Clean flags and zero-request events are ghost data. A Store allocation exposes
its immediate zero guarantee; fresh growth depends on the explicit provider
zeroing contract. Runtime handout invalidates the allocated run's clean facts.
A Store caller must likewise forget those facts before untracked payload writes.
This discipline adds no per-write runtime bookkeeping. The new three-page
consumer checks actual cleared endpoints while preserving the dirty root and
adjacent payload page. The full `29d92b04` positive and complete final controls
now qualify this combined native witness under the explicit primitive laws.

## Completed source-frame checkpoints

The no-claim actual-owner constructor and rejoin closed at `caa70c62`; the
current client extends that same loan tree with an actual Store claim. This
historical component result must not be relabeled as qualification of the
extended client.

At `fd759e21`, the focused recovery main closes with an exact fat-pointer loop
frame and present/future payload frames. At `234598f2`, the focused boundary
main closes using explicit table/summary index separation. At `a675c784`, the
checked header wrapper forwards its underlying exact `Seq::set` effect.

At `a81e712c`, strict-erasure initialization closes all six focused files; its
main has 360 closed leaves and none open. A ghost expected-word accumulator
links each real write to its exact word effect. Two checked pure sequence
lemmas preserve zero ownership words across prefix writes and preserve header
fields across ownership marking. No additional capability, axiom or runtime
operation is used. The remaining full union still requires fresh qualification.

The complete `cc9f9c04` candidate passed fresh source/erasure and all seven
comparison/count producer gates, with 179 independently enumerated files and
657 main/imported goals. Its full positive run closed 178 files and failed on
four leaves of the generic claim main. The actual native constructor file closed
all 60 of its main/imported goals and 290 leaves, conditional on that remaining
claim producer. This is an unsuccessful union qualification, not a full pass;
the follow-up claim composition changes require a fresh union run.

## Deliberate limits and trust

This is a usable proof-side implementation of the production generic Backing
trait. It does not establish the SDK bootstrap's admission of VecBacking or
WasmBacking. Holding the whole payload as one mutable slice makes the native
witness quiescent; it is not an admission theorem with arbitrary live app payload
loans. Built-in provider construction, relocating Vec growth, Wasm growth with
live capabilities, and actual callback/world composition remain separate work.

The current proof module uses the pinned-control subset. Production Backing
reacquires `control_ptr` after growth and permits native relocation when no
payload loan/pointer exists. Its contract alone therefore does not establish the
stronger pinned `grow_pages` law below; growing VecBacking is not admitted here.

| Primitive | Current qualification |
| --- | --- |
| Fixed base/pages | Actual fields checked by source erasure; real-image origin constructed separately. |
| Borrowed payload zero | Actual slice body/range/frame checked; shared Copy-fill remains a named std leaf. |
| Fixed `grow_to` | Checked no-expansion behavior; no successful physical-growth admission. |
| Generic pinned growth | TCB law for stable control authority, exact counts, payload frames and fresh zeros. |
| Raw read/write/add/metadata zero | Narrow source-linked TCB bridges; their raw memory semantics are not proved here. |
| Unit WasmBacking | World/System API admission remains open. |

Production WasmBacking is a unit type: a pure `resource_pages(backing)` function
of that receiver value alone cannot describe a changing VM page count. Actual
admission therefore needs an explicit nonduplicable VM/world resource or an
erased ghost carrier tied to real System API observations. The fixed native
BorrowedBacking has actual fields and borrowed contents, so its constructor is
unaffected. Generic fresh-growth contracts remain conditional; they are not an
actual Wasm admission proof. A new uninterpreted law or trusted high-level
constructor would not establish this missing connection.

Standard ownership, allocation, slice/Vec and pointer-permission contracts,
the pinned verifier, compiler and VM are also outside this batch's
implementation proof. Numeric
base/count equality cannot supply those missing origin laws for arbitrary
ResourceBacking implementations. Allocating witnesses do not prove host
resource availability or OOM handling.

The final runner must independently enumerate every fresh main/imported goal,
check exact source erasure and producer identities, and reject unrelated failures
in designated negative controls. Generated translations, reports and diagnostics
remain ignored; only authored source, tests and this scope note are retained.
