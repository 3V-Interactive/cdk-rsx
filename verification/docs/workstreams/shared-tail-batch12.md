# Shared-slice raw origin and unpublished tail, batch 12

Starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane changes no product code.
The [risk target](../../../research/verification/experiments/2026-11-07-risk-priorities/README.md#5-shared-allocation-and-published-tail)
requires actual allocation-backed pointer and permission correspondence before
claiming complete shared-slice publication.

The [runner](../../tools/shared_tail.py) reconstructs complete actual production
items from `shared.rs` and `span.rs`, with full source and fragment pins. It
preserves the real zero-length-array header field pointer, the retained raw tail
origin, construction, reference counts, range projection, final destruction,
unpublished cleanup and the complete append implementation. There is no safe
split adapter, manually supplied fabricated header, replacement append algorithm
or assumed whole-function contract.

Formal feasibility uses genuine `Global` allocation/deallocation behind an
explicit lower allocator seam. This supplies real storage to the unchanged
selected bodies, but does not prove the native Nyxus Heap/provider graph.
The Kani compiler and memory model, standard allocation/slice/pointer primitives,
host allocator/ABI and pointer provenance/alias interpretation remain trusted.
In particular, successful pointer/bounds checks do not prove Rust's permission
model. This lane cannot close target 5's shared immutable-prefix/mutable-tail
resource theorem merely by obtaining a successful Kani report.

The owning callers check a four-byte allocation, two published two-byte spans
with a live immutable prefix loan throughout the second append, clone/count and
natural final drop. A cleanup component deliberately leaves an unpublished
destination partly uninitialized, invokes the exact cleanup destructor and
checks complete zero reinitialization, unchanged used length and surviving
prefix. Generic three-element construction separately covers every initialized
prefix length and exact non-Copy destruction, including shared final drop.
This cleanup component does not prove append's panic/unwind composition.

A separate finite native fixture links the complete actual SDK and Nyxus
allocator under the production compiler. It exercises callback panic, short
return and foreign return, unchanged published prefix and used length, successful
reuse, final large-run release, partial element cloning and last-owner Drop.
It supplies execution evidence, not formal alias validity or IC/KEEP semantics.

Each formal positive requires explicit reachable covers and independently
inventoried authored plus selected product assertions. Exact semantic negatives
falsely change the preserved prefix, count and reset byte; a separately receipted
staged-body mutation must fail reconstruction, and consuming the same Building
twice must fail the compiler's designated move check. Original factory/SDK
identity is captured before tool authentication and carried through each receipt.
Receipts bind source/import/pin closure, staged files, tool, command, cwd,
environment, complete reports and actual exits. Checkpoint seals bind originals.
The producer and auditor independently reconstruct one canonical declaration
for every mode: exact scope, command population and flags, cwd, target, budgets,
and complete fixed environment including a minimal deterministic PATH. They also
reconstruct the complete staged inventory and bytes, including both permission
reproducers' root module, manifests, lock and solver configuration. A correctly
resealed receipt with changed execution meaning or staged bytes must be refused.

Reproduce using the already provisioned read-only tools, without installation:

```sh
python3 verification/tools/shared_tail.py all
PYTHONPATH=verification/tools python3 -B -m unittest -v test_shared_tail
```

The committed Creusot reproducers exercise two actual-source barriers before a
permission theorem is admitted. The direct `addr_of_mut!` bridge supplies a
conditional ultimate byte-allocation permission and retains the original raw
field operation. Translation refuses its raw-pointer dereference. A second
attempt replaces only the header reborrow with `Perm::as_mut`; strict erasure
refuses the added header borrow against the original raw field projection.
Neither attempt generates a Why3 goal or exports a permission contract. No
trusted origin leaf is added. Header/tail permission construction from the real
dynamic allocation consequently stays open.

At pinned Creusot source `65349025c67e69fcd7479f1f420fa5904f69bc27`,
`translation/function.rs:102` reports the direct `PtrDeref` refusal. Source
inspection of `backend/program.rs:924` also finds that admitted raw address-of
expressions lower to `Opaque.fresh_ptr`; their physical field-offset relation
would require a separate sound model. This is tool-source research, not a
generated term or solver result from these rejected programs. The small authored
reproducers and exact original staged Header/elements are retained for that
follow-up. They do not replace the missing origin with safe field splits.

Qualified producer: factory `b31b412d8b1333fcf2ece2b1c44b4078b7186d8f`,
unchanged SDK above. Root independently reconsumed the aggregate and all twelve
original components, including canonical declarations, complete staged bytes,
source/import closure, actual exits and original seals. Four bounded owning Kani
components pass, with all seven positive covers satisfied. Three semantic
negatives each fail only their source-designated assertion. The body-change
child and consuming-Building compiler control return their exact exit-1
rejections. Actual complete-SDK native metadata, build and execution each exit 0.
Both Creusot bridges retain their exact exit-1 OPEN diagnostics and generate no
goals. The complete driver exits 0 for this declared mixed population; this is
not permission-theorem completion.

The original cohort is
`shared-tail-20261107T014109Z-cohort-a28e0573`. Its `cohort-map.json` SHA-256 is
`b2d7092d498c5f8e274de9630058c6295d44b7d7de8cefe651c87f0ade4586f4`;
its aggregate checkpoint seal is
`ee1c0f91a2b69f3a61aa2c81bebef331a8d2ea25f2edb16ff9d95af8363f43ce`.
That map binds every original component directory and individual seal. These
identities belong to the producer above; later notes or relocation do not
relabel the receipts. All originals remain ignored for root-controlled cleanup.

All 120 focused/shared admission tests pass, including fourteen lane tests and
54 correctly resealed profile/stage drift cases. Documentation checks pass
2,086 local links across 338 Markdown files; research indexes, whitespace and
tracked-ignore checks pass. The scope remains the real Global-backed bounded
source components plus the distinct finite actual-Nyxus native execution. The
main allocation-backed alias-permission theorem, arbitrary histories and actual
Nyxus Heap/provider formal refinement stay open. No product defect or runtime
change is claimed; the runtime-fix counter remains 2.

The `06ed1007c90ba52cace64a520584375b0481b0a5` candidate is superseded for
admission. It recorded profiles and hashed staged files without independently
reconstructing the complete canonical profile and permission-stage inventory.
Root required the repaired gate and the fresh full cohort above before merge.
Its original checks remain historical; matching those old seals does not
establish the new admission checks.

Bounds remain Kani 90 seconds per harness, unwind 10, one job and default safety
checks. Creusot retains the ordinary 5-second/depth-6 configuration; neither
source bridge reaches proof search. The native compiler and its complete native
sysroot receive separate identities, and the actual SDK allocator source stays
in the native input closure. No runtime-cost or performance claim is made.
