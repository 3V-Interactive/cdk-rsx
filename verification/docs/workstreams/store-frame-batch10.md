# Store frame controls — batch 10

B10-3 starts from factory `3ff940dde800ead055103b39dca945593dc9432e`,
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Final qualified factory:
`35c698dfef19a4e003933c4411fa71acd0e51b4c`. Root independently reconsumed
the original artifacts before this notes-only closure. The narrow formal
export and separate native execution scopes below remain unchanged.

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
TLS and permits the next Context. The epoch-resolution caller also reached the normal cap and remains an
unqualified frontier. General binding/containment and conversion are excluded.

The formal callers deliberately skip Context/Core destruction with `forget`.
They make no claim of later access to those Context stack values; eventual
destruction and resource reclamation are outside this theorem. Formal public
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
Data guard must fail only at the actual Borrowed completion fence. A native stale-binding false claim after actual conversion must fail only at
its designated assertion; a query-write compiler negative must fail at the
designated E0308. This is finite native
execution, not formal public integration or upgrade ABI certification.

The initial complete owning public Kani caller at `f117ef86` translated but
reached the unchanged 90-second cap in std BTreeMap symex. A real-Core supplied-
owner caller also capped in eventual Core destruction. Retaining Store resources
and decomposing public callers still produced multi-GB formulas and normal caps;
checked constructor facts did not close them. The direct complete execute
attempt was superseded with the same resource frontier. Remaining superseded
children were terminated with reasons/exits retained in ignored output. The
historical callers and their source identities remain in Git at `35c698df`;
the superseded `proofs/store-frame/frontier` files have been removed. None was
qualified, and this source cleanup supplies no new qualification. No cap,
safety check, tool pin or product body changed.

The full-SDK Kani allocator_ext admission blocker remains recorded by
[batch 9](store-loans-batch9.md); this lane does not repeat that unsupported route.
Native poison/quarantine is not undo. Postmutation conversion failure requires
fatal handling and IC rollback. No view, loan, guard or active frame crosses
await; owned allocations may remain live under their allocator contract.

## Reviewed qualification

The final `all` driver exited 0. Its artifact map,
`verification/tmp/store-frame-acceptance-35c698df/qualification-map.json`, has
SHA256 `c5950ab8c810829d5fc33c02a1f5d98dac0572a8b3e2b0408434762598fcf9e0`.
All six original outputs are under the lane's ignored `verification/tmp/`.

| Component | Original output suffix | Result |
| --- | --- | --- |
| Actual frame controls | `20261106T181929Z-controls-28a19d52` | Child 0; twelve authored assertions and two reachable covers |
| Global-entry control | `20261106T181941Z-context-negative-9458506a` | Child 1; only designated false assertion fails |
| Forgotten-loan control | `20261106T181950Z-loan-negative-a060439c` | Child 1; only designated false assertion fails |
| Active body control | `20261106T181925Z-active-body-control-b41981ea` | Exact resealed source change refused |
| Finish body control | `20261106T181926Z-finish-body-control-624dead4` | Exact resealed source change refused; no semantic finish proof inferred |
| Full-SDK native | `20261106T181911Z-native-f5992739` | Metadata/build/positive 0; forgotten-guard and stale false claims 101; query-write 101/E0308 |

Root reconstructed the canonical stages and both exact body mutations, checked
the independently declared assertions/covers and original process/tool/report
identities, and readmitted the three original Kani reports. Native review
covered 550 source bindings, 1,393 dependency files, all fifteen sealed artifacts,
compiler/Cargo/environment, actual recorded exits and exact output/diagnostics.
The native record SHA256 is
`2df0df8af13a04d77abc3c815713f02a766604478b8bca341e003549d3614b57`.
No verifier, compiler or witness was rerun for this independent artifact audit.

All nine focused tool tests and documentation/index checks passed. The earlier
large/capped callers listed above remain unqualified; they do not contribute to
these successful controls. Jobs ended and the lease was released. Evidence
remains ignored until root cleanup; these historical identities do not require
permanent generated-output retention. No SDK runtime change or new confirmed
defect; the runtime-fix counter remains **2**.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_frame.py all
PYTHONPATH=verification/tools python3 -m unittest test_store_frame
```
