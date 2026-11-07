# Generic Hylix split and local publication

This Batch 12 lane starts from Newstack
`42653b2b4e98e3f829b4f657b4fdf6cf7b487635` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It targets actual packed-plane
geometry, one overflow split, and the final insertion tail that publishes a new
root. Qualification is pending. Pilot reports are feasibility evidence only.

The proof replaces `K::SIZE` and `V::SIZE` with independent `usize` layout
parameters, and Block's source-known width with 16. Each source-body rewrite is
reversible. The exact source capacity calculation is also checked: capacity is
odd between 3 and 31, and degree is `(capacity + 1) / 2`. The theorem admits
zero-width values and requires the complete transient prefix to fit `usize`.
This operation bound is explicit; it is not a theorem for arbitrary unbounded
custom codec widths. The fixture has native64 little-endian scope.
The carrier projection preserves the actual `u64` length field, erases only its
generic marker, and binds the original degree and node-size expressions.

The source helpers cover offsets, sizes, empty nodes, full byte frames for
entry/child copy, truncation of all planes, promotion replacement, allocation
and prefix write, and splitting a capacity-plus-one transient node. The split
contract specifies the actual promoted key/value image, actual stored left and
right headers, ordered source row/child slices, fresh right identity, room
change, and exterior storage frame. No trusted split or publication result is
used by checked callers.

The `open_entry` export preserves shape/header and the old first child when
inserting at index zero, as needed by the actual new-root tail. Full arbitrary
insertion-shift byte and owner preservation remains open. Four stronger normal
budget pilots reached 45/47, 45/49, 51/56 and 62/68 leaves with remaining value
and child phase/frame goals. Those incomplete reports remain ignored and do
not qualify the stronger contract. The source body and default safety checks
remain in the narrowed theorem.

Logical permissions are concrete `Resource<FMap<u64, Excl<Binding>>>` values.
Unlike a generic resource algebra, these permissions cannot duplicate an edge
ID inside one supplied namespace. A complete codec/owner policy is supplied
independently. It relates each key, value and child image to its logical edge
fragment; it may relate equal Shared encodings to distinct retained-edge IDs.
Leaf chunks have two fragments per row. Branch chunks interleave child, key
and value, including the final child. Splitting cuts after the left final child,
consumes two promotion fragments, then transfers the right suffix. The checked
fold-append induction justifies partitioning the supplied input resource. The
outside fragment stays unchanged and disjoint from each result.

A checked ghost prefix induction transports fixed-length key/value images and
child images separately. Its decreasing integer ranks establish termination of
this support proof; they do not establish arbitrary runtime history. Point
images are separately proved equal to contiguous slices for in-bounds ranges.
The concrete joined constructor supplies four nonempty image-bound key
fragments, unit value fragments and an outside fragment, then calls the actual
split and actual root-publication tail. It constructs a logical namespace and
does not produce a physical codec, branch-child or provider authority.

These groups conserve the existing key/value/child edges only. Neither new
right-node nor new root-node physical ownership is present in the returned
Resource partition. Fresh numeric Block IDs from the byte-Storage contract do
not create such permissions, and the root's new parent edges do not receive an
assumed child-policy interpretation. Their Arena/allocation/edge-authority
construction is open.

`owning_split` calls the actual checked split before interpreting its stored
images and consuming the supplied token. `owning_publication` composes that call
with the exact final insertion tail, preserving both byte and logical exterior
frames. These are local conditional contracts. The resource allocator used by
a separate positive witness creates a logical namespace; the actual source
callers never create logical tokens as substitutes for physical allocation.

The lower boundary remains explicit: successful byte-Storage allocation/write
laws, an encoded-image projection of Block, byte-only standard vector/slice
laws, immutable tool/compiler contracts, and a truthful complete physical
codec/owner origin interpretation. The constructive `ImageStorage` witness
checks those byte-interface premises using logical images. It is not an Arena
implementation or decoded physical owning authority. The proofs do not close
physical allocator reuse, physical owner retirement, ordinary key ordering,
arbitrary insertion or removal history, rotations/merges/root collapse ownership,
or IC rollback.

The native complement stages the unchanged SDK removal tests and their exact
counting support, plus two authored witnesses. The wide witness uses 97 owning
String keys and capacity-three values with a Shared payload and 1536-byte
padding. Its Shared encodings are equal while their retained edges are distinct;
removal checks every count change and ends with an empty allocation ledger. The
zero-value witness uses owning String keys with `V = ()`, deletion and reopen.
Together with the original tests, all five pass in an unqualified pinned-compiler
pilot. They complement the local conditional proof and do not establish
unbounded history or IC rollback.

The runner declares the complete deterministic child environment, actual argv,
cwd, default safety, four proof jobs and Why3's original 5-second/depth-6 limits.
It rejects unlisted physical Cargo/source inputs, symlinked source parents, and
any effective project/ancestor/private-Cargo-home configuration. Reconsumption
uses original receipts and seals, independently reprints all original raw Coma
inputs in fresh report-free scratch, and checks the complete source-known goal
inventory. Planned semantic controls change the promoted row, published count,
and a concrete exclusive owner fragment; strict-erasure and source-body binding
controls remain separate.
