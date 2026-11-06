# Store frame controls — batch 10

B10-3 starts from factory `3ff940dde800ead055103b39dca945593dc9432e`,
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This scope description
precedes qualification; results retain their exact clean source identity.

The [runner](../../tools/store_frame.py) retains complete actual native Core/
Store, Context/Active, typed guard, construction, conversion, release and
completion bodies. Actual Core fields, Rc ownership, directory/destructor map,
Hylix Storage/TLS and FrameRecords/FrameEntry/BufferedValue types remain present.
No fake Store, frame type, health implementation or supplied global ownership
boolean replaces them. Global substitutes Nyxus allocation in this native64
component; concrete u64/unit module interpretation contracts remain supplied.

The formal export is deliberately narrow: actual Store::default supplies real
Core resources; actual Context::new fixes the mode, zero loans and empty real
FrameRecords; actual Active::enter stores the live Context and refuses another
Core's Context globally; actual Loan tokens have exact increment/drop accounting;
actual no_loans rejects outstanding/forgotten tokens; actual Active::drop clears
TLS and permits the next Context. The epoch caller uses actual Core directory
and Context::resolve after a supplied metadata change. Its initialized typed Box
owns storage independently of its numeric binding. The actual insertion closure
runs under Core's real directory loan. This is not general bind/containment or a
complete conversion theorem.

Context/Core resources remain live at the formal theorem's end. Formal public
entry, execute_read/write completion, finish/retirement, typed guard integration,
Scope::create/destructor registration, nonempty Hylix, general module trees,
allocator ownership, ABI/Wasm and IC execution are **excluded**. Complete actual
bodies for those operations remain canonically selected for source audit; their
presence is not a formal integration result.

The separate complete-SDK native complement executes actual install/open/bind,
two child owners, dynamic typed borrowing, same/other-Store nested read/write
refusal while a real shared guard lives, wrong-Context refusal, returned-error
orphan retirement, conversion refusal with an outstanding loan, stale binding
after complete conversion and neighbor preservation. A deliberate forgotten
Data guard must fail only at the actual Borrowed completion fence. A query-write
compiler negative must fail at the designated E0308. This is finite native
execution, not formal public integration or upgrade ABI certification.

The initial complete owning public Kani caller at `f117ef86` translated but
reached the unchanged 90-second cap in std BTreeMap symex. A real-Core supplied-
owner caller also capped in eventual Core destruction. Retaining Store resources
and decomposing public callers still produced multi-GB formulas and normal caps;
checked constructor facts did not close them. The direct complete execute
attempt was superseded with the same resource frontier. Remaining superseded
children were terminated with reasons/exits retained in ignored output. Authored
frontier callers remain under `proofs/store-frame/frontier`; none is qualified.
No cap, safety check, tool pin or product body changed.

The full-SDK Kani allocator_ext admission blocker remains recorded by
[batch 9](store-loans-batch9.md); this lane does not repeat that unsupported route.
Native poison/quarantine is not undo. Postmutation conversion failure requires
fatal handling and IC rollback. No view, loan, guard or active frame crosses
await; owned allocations may remain live under their allocator contract.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_frame.py all
PYTHONPATH=verification/tools python3 -m unittest test_store_frame
```
