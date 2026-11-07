# Shared-slice raw origin and unpublished tail, batch 12

Starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane changes no product code.
The [risk target](../../research/experiments/2026-11-07-risk-priorities/README.md#5-shared-allocation-and-published-tail)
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

Reproduce using the already provisioned read-only tools, without installation:

```sh
python3 verification/tools/shared_tail.py all
PYTHONPATH=verification/tools python3 -B -m unittest -v test_shared_tail
```

Qualification is pending. Bounds remain Kani 90 seconds per harness, unwind 10,
one job and default safety checks. No runtime-cost or performance claim is made.
