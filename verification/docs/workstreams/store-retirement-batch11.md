# Store recursive retirement and nonunit conversion — batch 11

Work starts at factory `af8769d82`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This source is an unqualified
pilot until clean-source execution and independent review are recorded.
Product implementation is unchanged.

The first checkpoint reuses the [reviewed ChildSlot embedding](store-children-batch11.md)
and its actual borrowed Context, retained directory, generated ownership group,
real initialized typed cells and six-entry live-allocation observer. A supplied
four-cell root/parent/descendant/sibling forest additionally starts after valid
parent detachment, with the root's child field empty and exactly one actual
parent pending entry. This is an explicit initialized ownership/history seam;
constructor/clear history is not checked by this caller. Numeric directory and
containment answers do not create ownership or observation permissions.

The caller executes the actual selected write-frame control and pending prefix:
parent release removes its actual directory slot, real typed PhysicalCell drop
runs ChildSlot drop, actual retiring/detach enqueues the still-owned descendant,
and the same pending loop releases it. It checks both old bindings are refused,
each typed data destructor runs once, the list ends empty, and the surviving
root/sibling ownership fields, directory edges and values remain unchanged.
A normal returned error still executes this prefix. The source-fixed pending
loop bound is exactly three (parent, descendant, empty pop); inherited comparison,
observer and ancestor bounds remain unchanged, with every default safety and
unwinding check retained and the normal 90-second cap.

Native64 TLS, compiler/std/Global allocation semantics and the explicit retained-
directory specialization are lower premises. The original typed allocations
and independent original raw pointers supply genuine provenance. The actual
Context remains in ManuallyDrop, actual FrameRecords are empty, and root/sibling
and directory allocations remain held. This is neither full Context destruction,
record finalization, full public construction history, arbitrary-tree induction,
Nyxus/Wasm refinement nor IC rollback. Nonunit child conversion is a subsequent
separate checkpoint, not implied by retirement.

The reader reconstructs exact selected source, binds all imported tool/proof
sources, canonical argv/cwd and a fixed complete environment population, inventories
all authored assertions/covers before execution and retains actual exits and
original report seals. A false descendant-survival claim must fail at exactly
its designated assertion; an independent resealed actual-destructor mutation
must be rejected as source drift. Generated output stays ignored for root audit.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/store_retirement.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_retirement
python3 -B verification/tools/store_retirement.py audit \
  --output /original/run --seal-sha256 ORIGINAL_SEAL
```
