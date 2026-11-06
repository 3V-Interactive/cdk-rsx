# Store child ownership — batch 11

Work begins at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification is pending.

The component reuses the [typed conversion embedding](store-conversion-batch10.md)
and selects complete actual ChildSlot, owner helpers and module_children! macro
bodies. One construction caller executes actual Scope::create/make_root and
checks that both generated child fields bind to the new root. Modular attachment,
take/clear and refusal callers supply a four-cell root/child/grandchild/sibling
forest with real initialized typed allocations and original typed pointers.
The fixture initializes actual directory, owning fields and pending entries;
it does not prove the complete public construction history of this forest.
An admitted detached-subtree prestate additionally supplies one move-only ticket
whose private brand names this actual Context. Ticket construction is a named
fixture precondition, not a proof that arbitrary callers can issue tickets.

The actual Context constructor, Active enter/drop and no-loans fence execute.
Transitions stop before pending drain. One separate empty-child-group orphan
caller targets the actual pending-retirement prefix. Empty actual FrameRecords
remain present; record finalization and natural Context destruction are outside
the formal export. Original typed pointers observe held values independently
of numeric containment; no directory predicate manufactures physical ownership.
The foreign-ticket caller checks the internal wrong-Context guard without
entering a second public frame; it does not waive Active's global exclusion.

A lane-local Allocator forwards real native Global allocation/deallocation.
A fixed six-entry nonallocating observer records only those actual live
allocation extents and removes each before its Global deallocation. The actual
bind body consumes that numeric containment observation; typed ownership and
provenance come independently from actual allocated cells. This is not the
production Nyxus contains implementation or an allocator/Wasm refinement.
The real directory is pinned by an owning native Box; qualified four-cell
callers reserve four slots. Concrete NodeData and the actual generated two-slot child group define
this finite interpretation. Native TLS, Global/compiler/std/verifier semantics
and the retained-directory target specialization remain explicit premises.

The borrowed Context is held in ManuallyDrop and transition callers deliberately
retain their actual directory/tree allocations. They prove neither full-frame
completion nor leak freedom or final root destruction. The pending-prefix
orphan caller has one actual-created owner with initially empty child fields;
its loop bound is two, with all unwinding assertions enabled. Other source-fixed
pending loops use six and the ancestor walk seven; global unwind36 preserves
32-byte comparison checks. General trees/histories, recursive final retirement,
Hylix record bytes, Nyxus refinement and IC rollback remain separate frontiers.

Earlier whole create/attach/retire histories reached the normal90-second cap.
The first admitted root construction and four-node take/attach/refusal probes
used the separate narrower claims above. No partial solver output is treated
as qualification. The supplied-tree replacement history still caps and remains
the explicit `replace-research` command, excluded from `all` and labelled
EXPERIMENTAL_UNQUALIFIED even if a later run succeeds. Its six-slot directory
reserves room for the fifth cell without changing the qualified four-cell work.

Source reconstruction, independent authored assertion/cover inventory, actual
process exits and diagnostic checks bind each result. Semantic false claims
and resealed actual body changes have separate designated rejection gates.
Generated output stays ignored for independent integration review.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_children.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_children
# Independently consume an original result before changing its producer HEAD:
python3 verification/tools/store_children.py audit --output /original/run --seal-sha256 ORIGINAL_SEAL
```
