# Root-generated catalog admission

This increment follows the qualified service candidate (`8d013eff`, `358208c0`,
combined source `9ab39c5b`; [prior evidence](services.md)). It removes ordinary
application admission modules, their ABI exports and require/publish calls.
Qualified source: `da22b1b2`, including the existing `be197097` memory-authoring
dependency. Later generic-library memory changes are outside this artifact set.

## Static authority and authoring

```rust
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

type AppActor = cdk_rsx_store::Actor<Mem::Memory>;
#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: AppActor,
    #[service]
    scores: Scores,
}
```

The actor service emits a static `RootService::Memory` certificate from the
actual field type. A sealed `ActorMemory` projection is implemented only for
`Actor<M>`, so type aliases work and a lookalike cannot claim another module.
The generated scoped methods use that same actual typed field. The certificate
exposes neither the actor nor its Store; manual implementation is an explicit
unsafe infrastructure contract, like ModuleMemory.

Root generation compiles `catalog::<RootService::Memory>()`. The memory
declaration's complete owning closure is already checked at compile time. There
is no inferred root path, handwritten child list, registry or saved-state scan.

The root always includes the built-in `COLLECTIONS_POLICY`. The SDK now depends
normally on Collections for this compiled default; Store remains independent
of Collections. Stable collection layout is therefore pinned even when the
application supplies no extra policies. An application adds its custom
interpretation/configuration digests with `policies = [digest, ...]`. These
expressions enter a constant array, preventing runtime policy construction.
Custom collection/ordering/codec semantics remain explicit owner contracts.

The later integrated follow-up also includes `wire::WIRE_POLICY` automatically.
The `da22b1b2` artifacts below predate that addition. Wire's build-host policy
pins the bridge, controlled codec source tree, qualified serializer versions and
selected Cargo configuration. Native RRT owners retaining interpreted block,
frame or task bytes declare that dependency locally; RRts includes it through
its carrier contract. This closes a same-layout persisted-codec gap without
adding normal-call validation. Final combined qualification is separate from
the frozen artifact set recorded here.

For a deliberate conversion:

```rust
#[cdk_rsx::root(
    state = App,
    init = install,
    restore = reopen,
    previous = [memory::v1::Memory],
    policies = [CUSTOM_POLICY],
)]
pub mod memory;
```

Only the target and explicitly listed complete source catalogs are accepted.
Each uses the same declared built-in/custom policy set. A changed compiler,
kernel or external collection policy rejects; merely naming an old module does
not authorize changed interpretation policies. The callback must still perform
its explicit owner-local conversion. This does not infer a migration from the
presence of an old version in the source tree.

## Lifecycle boundary

The canonical checked startup admits the fixed bootstrap, consumes the clean
handoff and replays new statics before calling the generated raw admission hook.
That hook reads only the saved fixed digest and freshly compiled metadata. It
does not allocate, inspect App or follow a retained pointer. Rejection uses the
static diagnostic `root catalog rejected` through the direct IC trap primitive.

Generated init and restore wrappers require the admission flag **before** calling
application code. After the callback returns Ok, the wrapper verifies that the
transient App was installed and publishes the target digest. An error or trap
cannot reach publication. The application no longer repeats these steps in its
callbacks. The original SDK callback/task gate, supplied domain check, supplied
shutdown, complete transient inventory and final alias check remain intact.
There is no new work on ordinary read/with calls.

Quickstart, Shop and the async example now use generated admission. The async
example also adopts the service/state declarations while preserving its supplied
drain callback. No example frozen memory version was changed in this increment.

## Authored-source delta

Compared with qualified combined source `9ab39c5b`, the selected seven ordinary
example files below shrink from 412 to 233 production lines, or 543 to 334 total
lines. Production counting excludes blank/line-comment lines and the suffix from
the first `#[cfg(test)]`, using the same method as the service experiment.

| Source | Production before | After | Total before | After |
| --- | ---: | ---: | ---: | ---: |
| Quickstart root | 63 | 58 | 159 | 154 |
| Shop root | 84 | 79 | 86 | 81 |
| Async root | 128 | 62 | 131 | 65 |
| Async counters | 53 | 34 | 53 | 34 |
| Quickstart admission | 28 | 0 | 38 | 0 |
| Shop admission | 28 | 0 | 38 | 0 |
| Async admission | 28 | 0 | 38 | 0 |
| **Total** | **412** | **233** | **543** | **334** |

The three 38-line admission modules are deleted. Users maintain the real
attachment tree and startup composition; the generated catalog consumes their
typed declaration directly. The focused qualification fixture is additional
test source, excluded from this authoring comparison.

## Qualification

The new `root-authoring-probe` has an aliased Actor field, a private Scores map,
and an intentional V1 unit-root to V2 scalar-root conversion. Its complete frozen
schemas stay separate from the typed converter. Conversion moves the existing
Scores child without changing its identity or rebuilding its map.

Native qualification checks the actual generated API: exact default collection
policy inclusion, target/unknown catalog decisions, explicit predecessor
selection, admission before callback execution, rejection when no App is saved,
and identity/content preservation through typed owner conversion. A compile-fail
doctest rejects a counterfeit ActorMemory type; the aliased Actor is the positive
control. Existing scope/privacy, domain-error and transient-root tests remain.

PASS: the focused native command runs 41 tests and 17 doctests across macros,
Store, Quickstart, Shop, async control and the new probe. Separate V2 and
undeclared-source probe feature runs each pass three tests. Full locked offline
metadata includes the new workspace member. Commands use the distinct physical
native target `/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/collections`
and pinned `ver1/tools/env.sh`, with checksum freshness. The feature commands are
`cargo test --manifest-path ver1/Cargo.toml -p root-authoring-probe-canister
--features v2 --offline --locked` and the same with `undeclared-source`.

The actual IC runner `rrt/tools/root-authoring-lifecycle.mjs` passes all four
named gates with five artifacts from the same frozen source. Changed custom
policy, undeclared source and the V1 downgrade all reject with the narrowly
matched `root catalog rejected` diagnostic and a raw admission-hook backtrace.
The callback-error artifact rejects with `root rebind: IntentionalAfterSave`
after conversion, App save and mutation of the existing Scores map. Old root
generation 1 and both original values remain queryable, the added key is absent,
and an update succeeds after rollback. Successful V2 conversion returns root
generation 2, preserves both values, rejects the V1 downgrade at admission, then
passes V2 KEEP and a fresh map update. The downgrade check proves that the target
catalog was published, rather than relying on acceptance of the predecessor.

The ordinary three-application runner also passes on the new generated hooks:
Quickstart map/KEEP; Shop nested stock/tax/KEEP and removed child; async callback,
intentional update-trap rollback, KEEP and fresh callback. Each of the eight
artifacts verified 309 input/output records before install; every canonical
build reported unchanged inputs.

| Artifact | Prepared Wasm SHA-256 prefix | Bytes | Build seconds |
| --- | --- | ---: | ---: |
| Quickstart | `61d49fb4bde67e6f` | 231,874 | 16.19 |
| Shop | `96acded002db3e9a` | 296,346 | 4.19 |
| Async | `335d69da95ac5fdf` | 229,295 | 3.05 |
| Root V1 | `c041de7dac0f74b5` | 218,880 | 2.83 |
| Root V2 | `b69393ef94de8dc8` | 229,390 | 2.87 |
| Bad policy | `db3251989497f341` | 218,880 | 2.79 |
| Undeclared source | `2782a014a1a19068` | 228,756 | 2.88 |
| Late callback error | `7a56d28d2cf071f2` | 229,747 | 2.89 |

Canonical builds used the exclusively leased physical
`/srv/shared/code/icrustmem/ver1/target`. The package is
`root-authoring-probe-canister`; the five probe feature sets are empty, `v2`,
`bad-policy`, `undeclared-source` and `trap-after-save`. The standard three app
packages use no features. All use `ver1/tools/build-app.py --manifest-path
ver1/Cargo.toml --offline --locked` and separate artifact stems under
`/srv/shared/code/icrustmem/rrt/tmp/store-round2/services/admission-artifacts`.

Raw results are `.../services/admission-root-lifecycle/result.json` and
`.../services/admission-sdk-lifecycle/result.json`; native and canonical build
logs share that external output directory. Both runners spawned independent
servers with `RRT_PIC_SERVER_URL` unset and closed them after the run. The server
is pinned binary `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`
and client `@dfinity/pic` 0.16.1. Shared runtime helper sources were hash-equal
between the worktree and the explicit main source root used for imports/output
containment; `admission-environment.json` records the comparison.

[Compact qualification receipt](root-admission-receipt.json) supplies all full
artifact/manifest hashes, raw-result hashes, expected error reasons and runner
identity. The continuing IC researcher independently reviewed these receipts,
raw hook backtraces and ordering, and found no blocker.

No compiler upgrade, heap-independent stable root or workload performance claim
is made by this fixture. RRT logical/transport eligibility still requires its
explicit application policy; a generated Store-frame check alone is insufficient.
