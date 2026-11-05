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
The checked clients select every image byte, require unchanged allocation origin
and exercise view drop/reacquisition, early-return refusal and last-view lifetime.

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

Implementation is frozen before actual qualification. Exact source identities,
counts, output IDs and failures will be recorded in a documentation-only follow-up.
No passing compiler, prover or runtime result is claimed by this draft.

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
