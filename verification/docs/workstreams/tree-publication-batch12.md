# Generic Hylix split and local publication

This Batch 12 lane starts from Newstack
`42653b2b4e98e3f829b4f657b4fdf6cf7b487635` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It targets actual packed-plane
geometry, one overflow split, and the final insertion tail that publishes a new
root. The conditional theorem is qualified at Newstack
`60aef1f2ddd710b1036a8d05c60520038f7d8626` with the same SDK identity.
All eight original artifacts passed producer readmission and independent root
audit with that source frozen and clean. Earlier pilot reports remain
feasibility evidence only.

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
Together with the original tests, all five pass in the qualified pinned-compiler
cohort. They complement the local conditional proof and do not establish
unbounded history or IC rollback.

The runner declares the complete deterministic child environment, actual argv,
cwd, default safety, four proof jobs and Why3's original 5-second/depth-6 limits.
It rejects unlisted physical Cargo/source inputs, symlinked source parents, and
any effective project/ancestor/private-Cargo-home configuration. Reconsumption
uses original receipts and seals, independently reprints all original raw Coma
inputs in fresh report-free scratch, and checks the complete source-known goal
inventory. The semantic controls change the promoted row, published count,
and a concrete exclusive owner fragment; strict-erasure and source-body binding
controls remain separate.

The original cohort map is
`verification/tmp/tree-publication-20261107T044858Z-cohort-858a0078/map.json`,
SHA-256 `748c0a762dfa16c10c0ff2e8f1d2b8c86432322805045b2ff54c3d3000c0a808`.
Its eight original directories are below, all under `verification/tmp/`.
Generated evidence remains ignored and intact for review.

| Suite | Original directory | Original seal SHA-256 |
| --- | --- | --- |
| proof | `tree-publication-20261107T042829Z-proof-2c7a8345` | `6c03be0cb1f50db609cbf92c1e534d889596ab055c4c016467d24fdf2ceb07bd` |
| entry-negative | `tree-publication-20261107T043314Z-entry-negative-c89ee48e` | `73a7c4d4b54fe33abbf2ae3324b9183162fe608ebb4fc71b0b42247c54157a4e` |
| owner-negative | `tree-publication-20261107T043825Z-owner-negative-01c97ee4` | `934e83d719d787a57a1857a8628c80d9d109fe560f955bd68e7f02be0358e8fd` |
| root-negative | `tree-publication-20261107T044320Z-root-negative-276ca7a3` | `efc53557785671ed3317165d9c12e3d0240876c80498b3fcdc4aff25ba5ae9f5` |
| split-erasure | `tree-publication-20261107T044831Z-split-erasure-29db37ab` | `31aed3a9ca0d54892ef841d17a606c9638fe6c20329f23da2d5138411813c29a` |
| root-erasure | `tree-publication-20261107T044836Z-root-erasure-204cb30b` | `f68e6719d6ffe2fe61e94f45b04c2de3de0586368059842579c18d523fcfec06` |
| body-binding | `tree-publication-20261107T044840Z-body-binding-1d696ef7` | `4e3e827367410520e659861df9b1178a4dff1d5f68fd619e7d35ded422c48798` |
| native | `tree-publication-20261107T044841Z-native-88ddd03e` | `bd3400d89b53fd7bce392c6e019193b33d7dcce87be7375875692ea0285271ff` |

The positive proof exited 0 with 58 complete raw reports, 248 goals and 547
closed prover leaves. Each semantic negative retained the complete 58-report,
248-goal inventory and exited 1 with exactly its designated goal open. The
entry, owner and root negatives closed 566, 552 and 566 leaves respectively.
They reject the wrong promoted byte, wrong nonempty composed owner fragment,
and wrong published length in the constructive source caller. The split and
root strict-erasure controls each exited 1 at compilation, rejecting the
changed checked body against its original source target. The body-binding
control refused a resealed target mutation during canonical reconstruction;
it makes no child-process or environment claim.

The native cohort exited 0 with five tests. The 25 focused admission tests
passed, including resealed environment, argv, cwd, timeout, stage, source-set,
symlink and effective Cargo-configuration drift controls. Proof admission uses
the complete deterministic child environment for translation and raw inventory
printing. Native admission records its complete deterministic pinned SDK
environment and dependency closure. Independent audit reprinted the raw goals
in fresh report-free scratch, readmitted all eight original seals, and checked
the source, SDK and map identities before and after. The independent physical
SDK input check also found exactly the 395 tracked authored crate files and
the sole expected Rustup tool link. No SDK or runtime source changed.

The synthetic environment unit supplies a prepared tool boundary and a private
Cargo directory, so it also runs in the main checkout. Actual native admission
retains its worktree-marker, pinned-tool and Rustup-link checks.

This qualification retains the explicit byte-Storage, codec-image, owner-origin
and byte-only standard-library boundaries described above. It establishes the
admitted native64 geometry, including zero-width values and odd capacities 3
through 31, and the local actual split/root-publication byte result with
conservation of supplied existing-edge permissions. It does not construct fresh
physical node or parent-edge authority. The stronger `open_entry` shift pilots and the
physical and arbitrary-history gaps remain unqualified. All producer and audit
work completed under the original safety and prover budgets; no budget was
increased.
