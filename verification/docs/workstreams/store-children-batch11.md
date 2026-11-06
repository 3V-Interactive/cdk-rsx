# Store child ownership — batch 11

Work begins at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification is pending.

The component reuses the [typed conversion embedding](store-conversion-batch10.md)
and selects the complete actual ChildSlot, owner helpers and module_children!
macro. It executes actual create, make_root, attach, detach and bind bodies
against the retained-directory Store branch and a borrowed actual Context.
Actual pending-retirement prefix and TLS Active remain connected. Empty actual
FrameRecords are present; record finalization and natural Context destruction
remain explicitly outside the formal export.

A lane-local Allocator forwards real native Global allocation/deallocation.
A fixed sixteen-entry nonallocating observer records only those actual live
allocation extents and removes each before its Global deallocation. The actual
bind body consumes that numeric containment observation; typed ownership and
provenance come independently from actual allocated cells. This is not the
production Nyxus contains implementation or an allocator/Wasm refinement.
The real directory is pinned by an owning native Box; its slots reserve six
entries. Concrete NodeData and the actual generated two-slot child group define
this finite interpretation. Native TLS, Global/compiler/std/verifier semantics
and the retained-directory target specialization remain explicit premises.

Only the pending-retirement prefix is used. Its borrowed Context is held in
ManuallyDrop, retaining transient buffers; this proves neither full-frame
completion nor leak freedom. Explicit final root disposal in the proof is a
fixture operation, not a public root-destruction theorem. General trees,
arbitrary histories, Hylix record bytes and IC rollback are separate frontiers.

Source reconstruction, independent authored assertion/cover inventory, actual
process exits and diagnostic checks bind each result. Semantic false claims
and resealed actual body changes have separate designated rejection gates.
Generated output stays ignored for independent integration review.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_children.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_children
```
