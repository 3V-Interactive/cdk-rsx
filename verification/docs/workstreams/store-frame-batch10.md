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

Owning public callers construct typed cells through actual Scope::create and
install their actual root identity before borrowing. These references derive
from construction. General bind/physical containment, the allocator contract,
nonunit child trees and nonempty Hylix records remain explicit boundaries.
The complete-SDK native complement additionally executes actual open/bind,
child attachment, cross-Store nesting refusal, wrong-Context refusal,
returned-error orphan retirement, stale binding after conversion, neighbor
preservation and fatal completion with a deliberately forgotten guard.

The intended exported contract is scoped: healthy public Store entry constructs
one Context; actual thread-global Active excludes all nested root frames,
including frames of another Store; dynamic guards and immutable aliases have
exact loan/drop accounting; no-loans precedes release and completion; normal
returned Err still finishes; successful actual conversion increments the binding
epoch and refuses the old reference before dereference. This is a bounded
native64 source-selected component, not a whole-Store, general ownership-history,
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
