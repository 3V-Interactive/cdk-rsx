# Minima generation components: batch 8

This work targets factory base `5f31f79b8b33df38e058c04e78453d4551549dd3`
and SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It keeps the owner table
and physical-slot table separate. No SDK implementation is changed.

## Exact component boundary

The native64 Kani context selects complete actual Root methods, Block/BlockRef
methods and declarations, PageDirectory methods, and Collection declaration/Drop
from `cdk-rsx-engine-minima/src/storage.rs`. Only the Nyxus allocator parameter
is represented by Global; actual std Rc, RefCell, Cell and Vec remain. Exact
import and original-body checks reject a different source binding or resealed
staged mutation. Compiler/std and allocation semantics remain trusted.

Owner checks cover full-width identity validation, an initially empty owner
table, actual empty Collection retirement, owner reuse, stale rejection,
exhaustion exclusion and an unchanged neighboring owner. The empty Collection
constructor is a fixture using the actual `Root::owner`, with an empty actual
PageDirectory. It is not the complete public Collection constructor. Two-row
seeds are admitted well-formed metadata; high-generation seeds do not establish
a history of 2^64 allocations from a fresh Arena.

Physical checks pair an actual move-only Block with a supplied move-only mutable
permission to a complete 64KiB native page. Actual Block Drop calls actual
`Root::release`. Safe split slices from one fresh initialized three-page Kani
object frame the header, selected page and neighboring page. The ordinal
physical-to-native-page mapping and initial valid metadata are supplied fixture
premises. A metadata ticket alone does not supply the mutable permission.
This is not an allocator-origin or arbitrary stable-world construction theorem.

Reuse checks select the exact `Shared::claim` planning prefix and the reused
metadata assignments preceding `Self::clear`. A consumed FreePage returns an
unpublished ReservedPage with the same mutable permission. Payload may still be
dirty: a positive cover explicitly requires a nonzero byte. These checks do not
include RefCell provider borrowing, clearing, physical growth, Block publication,
Collection directory publication, `claim_pages`, or a same-execution physical-page
partition. The exhausted-slot case checks the next fresh planning choice only.
No complete claim_pages or engine theorem follows.

The complete-SDK native client separately exercises ordinary owner/slot
interleaving through Arena::format: a raw Block outlives its owner, next owner
reuse does not release that Block, later Block retirement allows physical-slot
reuse with a separate generation, clearing preserves its neighbor, and final
provider destruction occurs once. This is a finite host witness, not formal
Wasm/IC refinement. Its Block-move rejection is source-bound E0382. The inherited
native duplicate-Hylix-view protocol is retained as a control; it is not new
B8-9 coverage or a replay of the historical B8-7 proof cohort.

## Qualification protocol

`minima_generations.py` seals current source, selected literal fragments, staged
files, immutable tool identity, complete asserted/cover inventory and scope.
Positive and exact false-control suites use normal 90-second per-harness budgets
and declared unwind40, retaining pointer, safety and unwinding checks. Five
negative controls target stale owner, exhausted owner reuse, stale physical
generation, exhausted physical reuse and neighboring-slot corruption. A separate
resealed staged-body control changes the selected generation increment and must
fail canonical source admission before verification.

The narrow `stable_authority.py` helper extension selects a native fixture and
additional source inventory without changing its default package, bins,
sentinel or rejection protocol. Both selected fixture files and scope are
sealed before build. Historical B8-7 qualification remains at `ba828868`; it is
not relabeled as a qualification of this extension.

```sh
PYTHONPATH=verification/tools python3 -m unittest test_minima_generations test_stable_authority
python3 verification/tools/minima_generations.py all
```

Qualification is pending. Final source identities, outcomes and remaining
frontier will be recorded after a clean source freeze. Generated results remain
ignored under `verification/tmp/`.
