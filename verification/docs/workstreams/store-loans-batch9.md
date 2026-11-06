# Store typed-cell loans — batch 9

Qualified source: factory `a7f1026e0622b4c77afb9f342052d0ce775f4c0c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is a conditional,
source-selected bind/typed-guard component with a separate complete-SDK native
complement. No SDK/runtime implementation, tool pin, budget or production
representation changed. The confirmed runtime-fix counter remains **2**;
this lane identified no additional runtime defect.

## Checked bodies and supplied resource

The [runner](../../tools/store_loans.py) preserves actual
[PhysicalCell/PhysicalModule, ModuleRef, Data/DataMut/Children and guard bodies](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/lib.rs#L130).
The bind adapter preserves the complete
[bind checks](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/backend.rs#L406),
with exactly two declared seams: the result of slot lookup and the physical
containment predicate. It checks semantic/physical/state/overflow/alignment
ordering, exact extent and conditional result fields. Failed lookup propagates
before containment. This nonowning decision establishes no dereference authority.

The [physical caller](../../proofs/store-loans/kani/support.rs) independently owns
two actually initialized `PhysicalModule<M>` boxes, with `Data=u64`, unit children
and symbolic contract tags. It retains their original typed pointers and exposed
provenance until all guards end, and joins their exact addresses to canonical
two-slot directory entries. These are typed cells with real RefCell state;
the earlier metadata-only byte endpoints are not reused as physical evidence.
The range predicate describes the supplied cell extent; the Box ownership
supplies the permission independently. This does not admit production Nyxus
allocation/containment or certify an upgrade ABI.

Actual Context counter/read/resolve methods and guard bodies execute on a small
carrier with a supplied healthy Store/directory embedding, Global metadata
allocation and an opaque unused FrameRecords field. The actual no-loans checks
lead the source release/conversion functions; their full operations are not
executed by this formal component. Full Store/Core/Active/frame construction,
physical containment, deferred retirement, conversion, Hylix publication and
module-tree ownership remain **unjoined**.

For read-only `try_borrow_unguarded`, the supplied global frame invariant excludes
**every other Scope/write/conversion that could coexist with these shared
references**, including another Store's root frame. The physical owners stay
live throughout. `read_only=true` is only the carrier flag; it does not establish
that global exclusion. Each checked caller uses one Context per Store, fixture
constructors assert the correct read/write mode, and only write-frame callers
test competing dynamic borrows. The read-only caller separately rejects a
supplied preexisting RefMut before exposing Data, then checks immutable aliases
and children. Actual Active/Core enforcement remains a required later producer.

The [guard clients](../../proofs/store-loans/kani/guards.rs) establish real typed
read/write values, alias refusal without extra counter increments, a live
neighbor frame, normal guard-drop accounting and the no-loans fence. The
[epoch client](../../proofs/store-loans/kani/epoch.rs) uses selected actual epoch
metadata updates at the same physical address; the old binding rejects before
the cell's existing mutable borrow is inspected. It is not a completed converter.

## Frozen qualification

All individual runner actions below exit **0** at clean `a7f1026e`/SDK16.
The remaining-controls driver also exits0. Kani uses the existing corrected,
authenticated 0.68.0/CBMC 6.11.0 profile, ordinary pointer/safety/unwinding checks,
unwind36 where declared and the normal90-second harness cap. Complete assertions,
covers and fixture-mode premises come from the independently
[pinned inventory](../../tools/store_loans.toml).

| Action | Harnesses; assertions / covers | Kani child exit | Ignored output ID |
| --- | --- | --- | --- |
| Bind checks and failed lookup | 2; 6 / 8 | 0 | `store-loans-20261106T143021Z-bind-61ee341f` |
| Typed guards/read-only aliases | 2; 17 / 2 | 0 | `store-loans-20261106T143137Z-guards-e4afa433` |
| Same-address epoch resolution | 1; 5 / 1 | 0 | `store-loans-20261106T143440Z-epoch-7f1a444f` |
| Neighbor false claim | 1; 3 / 1 | 1 | `store-loans-20261106T143511Z-neighbor-negative-d129996a` |
| Guard-drop false claim | 1; 3 / 1 | 1 | `store-loans-20261106T143535Z-drop-negative-c828e71e` |
| Old-epoch false claim | 1; 3 / 1 | 1 | `store-loans-20261106T143556Z-epoch-negative-15ed27f6` |
| Live-loan fence false claim | 1; 3 / 1 | 1 | `store-loans-20261106T143618Z-fence-negative-78c2c016` |

Five positives pass **28 authored assertions and eleven covers**, including
three fixture mode assertions. Each negative fails only its designated assertion
at its exact source identity, while retaining true facts and reachable covers.
Complete reports retain all emitted safety checks; missing, unreachable required
checks, unrelated failures and fatal diagnostics are refused. These overlapping
bounded components are not a whole-Store theorem or coverage percentage.

Two resealed canonical-source controls reject before verification:
`store-loans-20261106T143433Z-drop-body-control-a4436137` changes actual DataMut
unloan to loan; `store-loans-20261106T143435Z-resolve-body-control-a35a6eba`
reverses the consumed epoch comparison. These are body-admission tests, separate
from semantic negatives.

The unchanged actual SDK feature declaration is rejected by the pinned proof
compiler at exactly **E0635, unknown feature allocator_ext**:
`store-loans-20261106T143001Z-full-sdk-feature-gate-876b981c`, compiler exit1.
This focused probe establishes the feature-admission blocker; it is not a
translation or proof of the complete Store caller. The selected-body fallback
does not remove that product feature or refactor runtime code.

## Complete-SDK native complement and review

`store-loans-20261106T143258Z-native-663d21ce` uses the pinned product compiler
and a private locked offline dependency graph. Metadata, build and the positive
process exit **0**. Actual public Store installation, two child cells, dynamic
borrow refusal, neighbor values, read-only aliases, conversion refusal with an
outstanding loan and stale old binding after conversion execute successfully.
The deliberate forgotten-guard process exits **101** only at the actual Borrowed
completion fence; the query-write compiler control exits **101/E0308** at its
designated source line. Symbolic native tags isolate lifetime behavior and
provide no ABI certificate, universal conversion proof or IC execution claim.

The native record SHA256 is
`eadb63a87544681bd427ee0235a2a1b28cef0682c6ee6a99d9755b292d616c36`.
Root independently reconsumed complete source/stage/manifest/tool/report sets,
the feature diagnostic, both body controls, compiler/Cargo/environment,
1,393 dependency-source files and all native artifacts/sentinels/exits before
this notes-only commit. A separate callback-lane source review found no blocker;
that source review did not rerun or requalify artifacts.

All **11 admission tests pass**, covering exact bodies/seams, source and symlink
substitution, complete required obligations, exact negative identity, fixture
mode premises, dirty-checkout refusal and complete default dispatch. Initial
offline lock preparation stopped on missing cached dependencies; integration
provisioned already installed matching packages, without downloads or installs.
No accepted Store proof timed out or required a runtime correction.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_loans.py all
PYTHONPATH=verification/tools python3 -m unittest test_store_loans
```

Generated outputs remain ignored for integration review. Later Markdown retains
the original qualification identity. No new benchmark, push or deployment is
claimed; synchronous DTS upgrades, private owner memory and no loan across await
remain policy.
