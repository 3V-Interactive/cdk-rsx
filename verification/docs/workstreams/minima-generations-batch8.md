# Minima generation components: batch 8

This work targets factory base `5f31f79b8b33df38e058c04e78453d4551549dd3`
and SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It keeps the owner table
and physical-slot table separate. No SDK implementation is changed.

## Exact component boundary

The native64 Kani validation suite checks complete actual Root::validate and
uses actual Rc/RefCell/Vec. Mutation suites select the entire owner, validate,
retire_owner and release bodies except each exact initial Rc/RefCell borrow
binding. Exclusive Authority references replace those bindings, and the one
domain expression in owner/validate becomes an explicit supplied parameter.
All remaining method statements and actual Vec row operations are preserved.
Only the Nyxus allocator parameter is represented by Global. Exact import and
body checks reject a different source binding or resealed staged mutation.
The borrow/lifetime connection to whole Root/Collection/Block execution remains
an explicit composition seam; compiler/std and allocation semantics are trusted.
Existing rows are bounded to two, with preallocated four-row capacity permitting
the fresh third owner; identity fields and generations retain their full u64 width.

Owner checks cover full-width identity validation, an initially empty owner
table, selected owner retirement/reuse, stale rejection, exhaustion exclusion
and an unchanged neighboring owner. A move-only OwnerPermit carries the identity
returned by the selected owner body into the selected retire_owner body. It is
not an actual Collection or a proof of its complete constructor/Drop. Two-row
seeds are admitted well-formed metadata; high-generation seeds do not establish
a history of 2^64 allocations from a fresh Arena.

Physical checks pair a private Page ticket with a supplied move-only mutable
permission to a complete 64KiB native page. Consuming the pair executes the
source-selected Root::release body. Safe split slices from one fresh initialized
three-page Kani object frame the header, selected page and neighboring page. The ordinal
physical-to-native-page mapping and initial valid metadata are supplied fixture
premises. A metadata ticket alone does not supply the mutable permission.
This is not an allocator-origin or arbitrary stable-world construction theorem.
No historical stable-I/O or lease receipt is imported as a new physical-domain
contract. B8-7's supplied bounded authority does not establish this fixture's
full-page physical origin.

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

The initial actual-Root cohort at factory `2fc26392`/SDK16 is not qualified:
`minima-generations-20261106T002323Z-owners-d3629670` has two mutation harnesses
reach the unchanged 90-second cap with no completed checks, while actual
Root::validate passes its 690 report checks. That cohort is not relabeled as a
pass and is not repeated unchanged. It motivates the explicit method-local
borrow seam above. An earlier attempt at `721cb1a2` stopped at a harness namespace
compile error before verification and adds no proof result.

## Final qualified components

Qualification source is factory
`83b6002d844f1cc45423e17ca581b60adce04618`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Later documentation commits do not
relabel that source. All default safety/unwind checks and 90-second caps remain.

| Component | Positive harnesses | Authored assertions / mandatory covers | Output ID |
| --- | ---: | ---: | --- |
| Actual Root::validate | 1 | 5 / 2 | `20261106T003241Z-validation-9a2d2519` |
| Selected owner transitions | 2 | 9 / 3 | `20261106T003154Z-owners-8ee6ddee` |
| Selected physical retirement/reservation | 3 | 17 / 5 | `20261106T003252Z-slots-7e89d640` |

These are **six positive harnesses, 31 authored assertions and ten reached
covers**. The report also retains all generated safety properties; authored
counts do not replace them. Source, staging, immutable tool and complete goal
inventories were freshly checked for every phase.

Each negative reaches its cover and fails only its designated assertion at the
exact authored file, line and column. A copied marker at a different source
location is refused. The five qualified control IDs are:

| Control | Output ID |
| --- | --- |
| Stale owner | `20261106T003313Z-owner-stale-5771a250` |
| Exhausted owner reuse | `20261106T003323Z-owner-wrap-493e6463` |
| Stale physical generation | `20261106T003334Z-slot-stale-25af5370` |
| Exhausted physical reuse | `20261106T003344Z-slot-wrap-da52925a` |
| Neighboring physical slot | `20261106T003355Z-neighbor-f08003a1` |

The resealed body control is refused at canonical source admission:
`20261106T003237Z-body-control-d8ea277e`. It is not a compiler/solver proof.
Complete-SDK native client
`stable-authority-20261106T003229Z-native-68005a5c` passes its finite interleaving,
exact Block E0382 and inherited duplicate-view control. Its receipt binds the
selected custom fixture, scope, locked private offline dependencies, compiler,
Cargo, environment and executable before and after execution.

All **15 focused tests** pass, including default native-helper equivalence,
custom source mutation refusal, method-body seam correspondence, independent
goal inventory and exact negative locations. Final reconsumption at the frozen
source checks all ten receipts, source/staging/tool inventories, native artifact
and dependency hashes, compiler identity and exact negative reports. No SDK or
runtime code changed; no new runtime finding was made. Generated results remain
ignored under `verification/tmp/` and are retained for integration review.

The next useful connection is the actual Rc/RefCell borrow/lifetime adapter to
these exclusive Authority transitions, then one same-execution claim/clear/
publication contract carrying physical ownership. Collection directories,
Hylix's linear mapping, arbitrary allocation histories, retained Nyxus metadata,
IC stable-world provisioning and general Wasm refinement remain open.
