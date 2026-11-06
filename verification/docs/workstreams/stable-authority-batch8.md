# Supplied stable authority and Minima virtual lease

B8-7 checks a small conditional ownership handoff rather than constructing the
IC stable world. The physical provider stays in the actual `Shared<M>`.
`HylixMemory` holds one virtual-image lease and shared ownership of that same
provider; it does not consume or duplicate the whole physical byte capability.

## Source and proposed checkpoint

The runner selects complete unchanged `Arena::hylix_memory`,
`Arena::into_memory`, `ProviderLease::drop` and `HylixMemory::drop` from SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, retaining their actual typed
Shared/Arena/Root metadata declarations and Rc/Cell/RefCell operations. The
existing Minima source selector models only the Nyxus allocator parameter with
Global, with exact-once original import checks. Actual platform Memory trait
and region declarations are retained; their general byte semantics are not
proved by these lease operations.

The formal fixture supplies one move-only Box owning sixteen arbitrary
initialized bytes, a typed Root and one provider. Its independent observer owns
only drop counters, never another byte authority. This is not `Arena::format`:
its initial metadata/provider relationship is an admitted conditional component
state. No physical page-map or source-wide Arena invariant is inferred from it.
The first two checked clients select every image byte, require unchanged
allocation origin and exercise view drop/reacquisition and early-return refusal.
The last-view client checks one fixed byte and exact destruction timing.

A complementary native crate uses the **complete actual SDK and Nyxus** with an
exclusive VecMemory provider. It formats, writes through the real virtual image,
drops/reacquires the view, extracts/reopens the provider, rejects extraction while
a live view remains usable, and keeps the provider alive after Arena drops.
It also checks an actual duplicate-view assertion and a designated compiler
rejection of using the moved physical owner. Native execution is finite evidence,
not an imported general Rc, allocator, stable-I/O or engine theorem.

## Admission and controls

The local manifest independently pins every authored assertion/cover and harness.
Each action requires clean factory/SDK identity and captures source, selected
items, staged bytes and installed tool/compiler identities before execution.
The canonical staged source is rebuilt from immutable source inputs before
admission; a changed lease guard is refused even if a replacement digest is
calculated. This direct-source body-binding control is not a Creusot erasure VC.

The early-return control falsely asserts successful extraction while the real
view remains live. The duplicate-view control reaches the actual SDK assertion;
only that source-bound staged location and exact message can qualify rejection.
All ordinary safety/unwinding properties remain enabled. Semantic controls also
retain their independent reachable witnesses and successful assertions.

Native builds use a fresh staged project and target, a private offline Cargo
cache populated only from existing dependencies, the frozen fixture lock and
the SDK's existing pinned compiler/environment. Both the source dependency tree
and executable are sealed before use and rechecked after each action. No tool
setup, update, network fetch or shared mutable build cache is used.

## Qualification

Frozen implementation: factory `ba8288680350d7476f12e2f1a04da4e4e3955381`,
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; actual qualification completed
6 November 2026. The factory/SDK were clean throughout the run. Documentation
follow-up commits do not relabel that source pair.

| Phase | Result | Ignored output ID |
| --- | --- | --- |
| Complete actual SDK native client | Three positive lifetime scenarios; exact duplicate-view panic and E0382 owner-move rejection | `stable-authority-20261106T000031Z-native-ebb5b66f` |
| Source body binding | Correctly resealed altered assertion refused by canonical source comparison | `stable-authority-20261106T000039Z-body-control-ed8dd86b` |
| Actual lease operations | Three positive harnesses, 20 required assertions, four reachable covers; all emitted safety checks pass | `stable-authority-20261106T000042Z-leases-2ac82093` |
| Early provider return | Only the designated false assertion fails; one required cover and remaining assertions pass | `stable-authority-20261106T000101Z-early-negative-628e6c80` |
| Actual duplicate admission | Only the exact SDK assertion fails at its inventoried staged line/column; one cover and remaining assertions pass | `stable-authority-20261106T000109Z-duplicate-negative-56a372c0` |

Kani verifier durations were 8.322 seconds for the three positive harnesses,
0.734 for early-return control and 0.552 for duplicate admission. These are tool
runtimes, not canister instruction measurements. Each harness retains the
90-second normal cap, native64 target and normal safety/unwinding assertions.
The explicit loop bound is 36, sufficient for the fixed expected-error string
comparison and bounded fixture construction; no unwinding assertion is disabled.
The corrected ordinary profile uses the unchanged authenticated release
inventory `5ae74a894efc286e99c098139f0fb354851e3e393e4f18874961aa35f2e5ec9f`
(120 release files, 85 native-toolchain files, two launchers).

All seven new source/control tests and the common receipt/clean-run checks pass:
**20 tests in 23.195 seconds**. Source/staged/receipt/tool and native dependency/
artifact reconsumption also passes at the frozen source above. Native compilation
uses production Rust 1.101.0-nightly; the local Cargo.lock and complete source
closure are authenticated separately from Kani's toolchain.

Initial attempts are not qualified by subtraction. `27678586` stopped before
compilation because this Nix host has no `/bin/bash`; the existing resolved Bash
is now hashed instead. At `5e84f048`, native/body checks passed and two of three
Kani clients passed, but the remaining client hit a `memcmp` unwinding assertion
with bound 18 while comparing the 27-byte expected error string. No semantic
counterexample was reported. The frozen final run above independently refreshes
all phases with the adequate checked loop bound and unchanged time budget.
No SDK implementation defect or runtime correction follows from either attempt.

## Limits and downstream use

The formal target is native64 and the normal per-harness cap is 90 seconds.
Standard Rc/Cell/RefCell, Box allocation/drop, Rust/compiler/Kani memory semantics
and the supplied Memory authority remain premises. This establishes no general
Rust aliasing theorem, Nyxus retained origin, arbitrary lifecycle induction,
System API implementation, Wasm/IC refinement, physical-page partition, growth
zeroing or rollback law. In particular the unsafe global stable acquisition
contract remains supplied by the host; no lease diagnostic constructs it.

The useful consumer is a later proof connecting this lifetime boundary to actual
owned stable pages and Minima's collection/linear partition. Existing stable
capacity/byte results keep their individual bounds and historical tool identities;
this suite imports none of the older unrefreshed broad I/O/lease conclusions.
No runtime registry, journal, product check/layout change, continuation migration
or cross-await memory loan is introduced.

```sh
python3 verification/tools/stable_authority.py all
PYTHONPATH=verification/tools python3 -m unittest test_stable_authority
```

Only authored source, the reusable native fixture lock and concise scope notes
are committed. Generated build/proof output remains ignored until review.
