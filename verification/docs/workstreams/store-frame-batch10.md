# Store frame ownership — batch 10

The B10-3 producer starts from factory
`3ff940dde800ead055103b39dca945593dc9432e`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification identities and results
are recorded after the clean-source run; this initial scope is not a proof claim.

The [runner](../../tools/store_frame.py) selects complete actual native
Core/Store construction and destruction, Context construction and counters,
Active entry/drop, public install/read/with, typed guards, Scope::create,
conversion, release and frame completion. Actual Core fields, Rc ownership,
RefCell directory/destructor map, Hylix Storage/TLS and FrameRecords/FrameEntry/
BufferedValue declarations remain present. No fake frame record or independent
flag supplies global exclusion. Global substitutes Nyxus allocation in this
native64 bounded component; symbolic u64/unit module contracts remain supplied.
Only an absent Hylix provider and empty actual FrameRecords are reachable.

The formal callers construct actual Core/Store with Store::default, then supply
initialized typed Boxes and directory entries through the actual insertion
closure under Core's actual directory loan. These owners stay live independently
of their metadata numbers. Direct callers of the complete actual scope::execute_read/execute_write bodies
derive global frame exclusion and exact guard/fence behavior for that embedding.
Formal public Store::read/with integration is excluded; those complete public
bodies remain canonically selected and the native complement executes them. A separate
supplied pending Box transfers its unique destructor permission to the actual
pending list; actual finish/release/remove retire it on ordinary returned Err.
General Scope::create/destructor registration is not formally qualified. General bind/physical containment, the allocator contract,
nonunit child trees and nonempty Hylix records remain explicit boundaries.
The complete-SDK native complement additionally executes actual open/bind,
child attachment, cross-Store nesting refusal, wrong-Context refusal,
returned-error orphan retirement, stale binding after conversion, neighbor
preservation and fatal completion with a deliberately forgotten guard.

The intended exported contract is scoped: healthy supplied Core plus actual execution-frame construction creates
one Context; actual thread-global Active excludes all nested root frames,
including frames of another Store; dynamic guards and immutable aliases have
exact loan/drop accounting; no-loans precedes release and completion; normal
returned Err still finishes; selected epoch metadata changes refuse the old reference before dereference.
Complete conversion is exercised only by the native complement. This is a bounded
native64 source-selected frame-control component, not a whole-Store, general ownership-history,
Wasm/ABI or installed IC theorem. Native execution is separate from formal proof.

A forgotten-loan formal negative constructs real Context/Active and checks the
actual no-loans fence before the fatal completion call; it does not assert that
an invalid client can return normally. The separate native process checks the
actual completion panic. Native poison/quarantine is not undo; failures after
installed conversion mutation require fatal handling and IC rollback. No loan,
guard, view or active Store frame may cross await. Owned allocations can remain
live under their allocator contract.

The existing full-SDK Kani blocker remains the actual allocator_ext feature
reported by [batch 9](store-loans-batch9.md). This lane does not repeat that
unsupported full-product route or silently remove the product feature.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_frame.py all
PYTHONPATH=verification/tools python3 -m unittest test_store_frame
```

The first complete owning Kani caller at `f117ef86` translated the actual
Core and installed public caller but reached the unchanged 90-second cap in
std BTreeMap symex. Its report has no failing authored assertion and does not
qualify. The authored frontier callers remain under `proofs/store-frame/frontier`.
The narrower formal cohort retains the complete actual bodies/types and states
its supplied ownership/registration boundary. No runtime code changed.

A second narrowing attempt still reached the normal cap in eventual Core Drop's
std BTreeMap iterator, even with an empty fixture destructor map. The formal
frame theorem therefore retains Store allocations at its end; all actual
Context/Active/frame finalization and typed guard drops still execute. Eventual
Core destruction remains outside that theorem and executes in the full-SDK
native complement. This changes proof scope, not production implementation or
its destructor body.

Checked fixture assertions independently require the actual Core::default
postconditions (healthy, absent provider, empty destructor map) and each actual
new Context's empty FrameRecords before consuming them. These are executable,
fully inventoried assertions about real fields, with no assume or unchecked
operation. They admit no global ownership flag or replacement carrier.

The decomposed public entry cohort and its constructor-fact follow-up also
reached the normal 90-second cap. The remaining superseded children were
terminated, with actual exits and reasons retained in ignored run output.
No public formal result is claimed. The final formal scope invokes the complete
actual execute_read/execute_write bodies directly, avoiding the outer provider
adapter. Exact native Core and Context/Active construction, guard counters,
no-loan completion, actual retirement and actual FrameRecords stay present.
Public entry, full create/registration and typed owning integration remain a
separate finite native complement.
