# B10-8 installed migration commit and rollback

Prepared against Newstack `3ff940dde800ead055103b39dca945593dc9432e` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; fresh qualification is pending.
The [proof scope](../../proofs/migration-commit/README.md) separates actual emitted
lifecycle sequencing with controlled callees, native actual Store frame bodies,
source-bound conversion/flush handoffs and the finite installed witness.

The mixed-engine fixture converts one Nyxus root and two owner-local children
under one physical stable-memory capability. Minima retained carriers move
unchanged. Hylix keys, scalar values and nested Blob owners/bytes survive; an
obsolete Blob is intentionally retired and a derived field is added. Failure
occurs after app installation and a completed dirty engine frame. No SDK code,
rollback journal, multi-message migration or compatibility system is added.

Reproduce with `python3 verification/tools/migration_commit.py all --pocket-ic
/home/devbox/.local/bin/pocket-ic`. The runner seals clean source/tool/stage identities,
checks exact inventories and actual exits, and owns its server and short private
state path. Its Kani inventory has one positive harness, one false semantic claim
and one modified emitted-body control; native and installed scopes remain separate.
The installed test is a finite supported same-kernel/compiler wasm64 case.
Resource exhaustion, arbitrary converters, full engine ownership and total
installation/DTS budgets remain unproved. No new runtime finding is asserted.

An initial native staging attempt at `62f41787` stopped at a Rust syntax error:
`include!` cannot expand an impl item. The repaired stage wraps the exact selected
finish method in an external impl block. No canonical artifact or IC result was
produced by that failed attempt.

A second preparation attempt at `0f42e0ea` reached the selected native methods
but stopped at controlled-context name/lifetime typing errors. The corrected
context supplies crate aliases, an explicit static LocalKey loan and the typed
Hylix error constant. These are harness repairs; no SDK change or IC result came
from either failed preparation attempt.

The first formal attempt at `dca65467` rejected an insufficient unwind bound
(4) in the controlled 32-byte catalog equality leaf's builtin comparison. The
harness now declares 40, with all unwinding and safety checks retained. Native
execution already passed; no canonical IC artifact was built in that attempt.

At `cc818036`, the formal positive succeeded with both covers, but its runner
correctly refused the added emitted-guard inventory: the generated function had
been compiled in staged `main.rs`, while its expected assertion location named
`generated/lifecycle.rs`. The inventory now binds the exact staged source and
hash. This failed admission produced no canonical canister artifacts.

Source review of `c1c7190a` found the host's expected error prefix named the
application-update wrapper (`root memory`) instead of the actual static lifecycle
restore trap (`root rebind`). Its first canonical native package build was
intentionally interrupted (build exit 130; enclosing builder exit 1) before any
prepared canister artifact. The corrected host matches `root rebind: WrongOwner`,
and the actual `static_canister` post-upgrade body joins the source guard inventory.
Native execution, all three formal lanes and owned server preflight had passed.

The guard inventory connects Actor root upgrade to Store's write/convert/finish,
then Hylix record publication and provider `using`/frame completion. Generated
restore propagates errors before target publication; the static post-upgrade
macro converts that error into an IC trap. The source guards check exact bodies;
only the selected emitted lifecycle sequencing has the separate formal result.
