# Scoped services and explicit transient roots

Base: `6a19090e`. Candidate branch: `store-round2/services`. Service source
commits: `8d013eff` and `358208c0`. Qualified combined source: `9ab39c5b`, which
also includes memory-authoring dependency `be197097` (locally `9ab39c5b`).

The candidate generates service binding, borrowed views, dependency accessors and
ordinary application lifecycle registration. It keeps the existing Store access
primitives, actor frames, retained module tree and IC rollback boundary. No RRT
business or transport behavior changes are included.

## Authoring surface

An owner declares its service beside its business methods:

```rust
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Scores;

impl<A: cdk_rsx_store::Access> View<'_, A> {
    pub fn count(&self) -> cdk_rsx_store::Result<u64> {
        Ok(self.memory.read()?.scores.len() as u64)
    }
}
impl View<'_, cdk_rsx_store::Scope<'_>> {
    // Update methods use self.memory.write(), as before.
}
```

The macro creates a private `binding::Memory<Mem::Memory>`, the owner-local
`bind(reference)` constructor, `view(&access)` and the concrete `View<'a, A>`.
It resolves `Mem::KEY` inside the owner, so neither the key nor Data becomes
public. The generated view carries the existing `MemoryView`; constructing it
does not read memory or open another frame. `binding = path` can select the
existing stable binding facade explicitly.

Stateless composition declares actual owned dependencies:

```rust
#[cdk_rsx::service(view = View)]
pub struct Checkout {
    #[service]
    branches: std::rc::Rc<branches::Branches>,
    #[service]
    settings: std::rc::Rc<settings::Settings>,
}
```

`Checkout::new(branches, settings)` owns those services. The generated
`View::branches()` and `View::settings()` borrow views using the same access
capability. A statically dispatched `binding::Service` GAT supports this
projection, including an implementation for `Rc<S>` that borrows `S` without
cloning its Rc. The `#[service]` annotation intentionally exposes that borrowed
dependency accessor. Unmarked fields remain ordinary transient service state.

Root composition contains the actual actor and service ownership:

```rust
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: cdk_rsx_store::Actor<Mem::Memory>,
    #[service]
    scores: Scores,
}
```

The actor form generates `AppView`, `App::read` and `App::with` around the
existing actor. The root form generates the transient APP slot, `save`, one
registered root inventory, and endpoint-facing `root::read`/`root::with`.
Persistent attachment construction, opaque child lookup and startup service
wiring remain explicit in `App::install/open/bind`; they are not duplicated in a
second inventory. Shop binds its shared Rc graph once at startup.

Actor services and their state root can both specify `error = crate::Error`
(default: Store Error). The error implements `From<cdk_rsx_store::Error>`.
Generated actor wrappers preserve the callback's domain result inside the Store
frame's outer result, converting only the outer Store error. This matches the
existing Fourcans scoped wrapper pattern. Returning a domain error does not undo
prior mutation; rejection still belongs before persistent mutation, and the IC
supplies rollback when a message traps.

For an application with extra roots or domain lifecycle work:

```rust
#[cdk_rsx::root(
    state = App,
    init = install,
    restore = reopen,
    check = domain_check,
    shutdown = stop_drivers,
    transients = [CACHE],
)]
pub mod memory;
```

The root emits **one** SDK inventory containing APP and the listed reclaimable
roots. `domain_check` still runs after the Store-frame check; `stop_drivers` runs
before the inventory is cleared. The SDK still verifies the same inventory
after runtime teardown. This is explicit registration, not global discovery or
garbage collection. Ordinary examples default to Store-frame quiescence. RRT
and other asynchronous applications must supply their business/transport drain
policy; this default cannot establish that their pending work is safe.
The supplied shutdown must not register a second, partial SDK root inventory.

`arguments` defaults to `()` in state mode. The view defaults to `AppView` for
`state = App`; `view = path` can override that concrete view name. The concrete
view preserves the actor's existing higher-ranked lifetimes without relying on
normalization of a higher-ranked GAT projection at the root closure boundary.

## Source reduction

These counts compare the seven changed example source files with `6a19090e`,
after normal Rust formatting. "Production" excludes blank lines, lines beginning
with `//` after whitespace, and the file suffix starting at its first
`#[cfg(test)]`. Frozen memory and admission files are not part of this service
comparison. Total lines include new tests and capability documentation.

| Example source | Production before | After | Total before | After |
| --- | ---: | ---: | ---: | ---: |
| Quickstart root | 128 | 63 | 131 | 159 |
| Quickstart scores | 41 | 22 | 42 | 51 |
| Shop root | 152 | 84 | 154 | 86 |
| Shop settings | 38 | 19 | 38 | 19 |
| Shop branches | 88 | 67 | 88 | 67 |
| Shop inventory | 68 | 49 | 68 | 49 |
| Shop checkout | 33 | 26 | 34 | 55 |
| **Total** | **548** | **330** | **555** | **486** |

This removes 218 authored production lines (39.8%). The service macro is shared
SDK implementation; it does not require callers to maintain another handwritten
binding/view/accessor list. The remaining App fields describe actual transient
ownership and the root memory Children describe actual persistent ownership.

## Native qualification

Commands use the pinned local toolchain and checksum freshness:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/collections
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/services
source ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version 1
cargo test --manifest-path ver1/Cargo.toml --offline --locked \
  -p cdk-rsx-macros -p cdk-rsx-store -p quickstart-canister -p shop-canister \
  -p async-probe-canister
```

PASS for the combined source: macro tests 10; Store unit tests 12, binding
integration 4, rooted catalog integration 4, stable module integration 3;
Quickstart 3; Shop 4; async control 2 (42 native tests total). Store capability
doctests 10; Quickstart
positive capability doctest 1 and compile-fail doctests 4; Shop positive public
dependency projection doctest 1 (16 doctests total). The generated view
tests reject query mutation, a view escaping its actor frame, persisting a
service and access to the private owner key. The positive query control compiles.

Shop's native test checks that repeated projections leave both shared service
Rc counts at two. Its business tests still cover nested module rebinding,
checkout in one frame, rejection before stock changes, and overflow. The root
lifecycle test checks custom domain rejection, shutdown callback execution,
complete APP/cache clearing and final rejection of a cache alias recreated after
teardown. The tests use the actual generated API.
The lifecycle test also uses a custom domain error: direct callback rejections
survive both generated actor paths, nested actor admission maps `Borrowed`
through `From<StoreError>`, and the generated root read/with and hooks use that
same concrete error type.

## Actual IC qualification

PASS on qualified combined source `9ab39c5b`. Each canonical build completed
with unchanged inputs, pinned checksum freshness and a fresh native descriptor.
The runner verified 303 input/output records for each artifact before install.

| Artifact | Prepared Wasm SHA-256 | Bytes | Build seconds |
| --- | --- | ---: | ---: |
| Quickstart | `ceeef9988d13de7b5342e8cac47581f68331be4cf4a81b7563decea635c0636f` | 231,525 | 22.82 |
| Shop | `a03dce17ed5faaf361a3d6b8d10f2bdffc319b1e3d20160b44f06900bf8b4a52` | 295,929 | 4.12 |
| Async control | `9396947fd87946469faae7e1f213efe8e07b94be05ff4e243e45acab549a0d4b` | 228,935 | 2.84 |

Quickstart's map operations preserve typed values through exact-artifact KEEP.
Shop's nested modules retain stock and tax through KEEP, and subsequently
release a removed child. The async control executes a native callback, proves
rollback after its narrowly matched intentional update trap, preserves counters
through drained KEEP and permits a fresh callback afterward. This also covers
the explicit lifecycle form against the shared SDK changes.

Final builds used the exclusively leased physical
`/srv/shared/code/icrustmem/ver1/target`, after resolving target aliases. The
earlier single-app screen at `8d013eff` is superseded by all three newly built
artifacts above. Selected raw evidence and artifacts remain outside the
worktree under `/srv/shared/code/icrustmem/rrt/tmp/store-round2/services`:
`artifacts-final/`, `combined-native.log`, the three `*-final-build.log` files,
`lifecycle-final/result.json` and `lifecycle-environment.json`.

The canonical build command was the same for each package/stem pair
(`quickstart-canister`/`quickstart`, `shop-canister`/`shop`,
`async-probe-canister`/`async`):

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/services
source ver1/tools/env.sh
python3 ver1/tools/build-app.py --manifest-path ver1/Cargo.toml \
  --package quickstart-canister --name quickstart \
  --out-dir /srv/shared/code/icrustmem/rrt/tmp/store-round2/services/artifacts-final \
  --offline --locked
```

The existing `rrt/tools/sdk-lifecycle.mjs` ran with those three stems, output
`.../services/lifecycle-final`, and `--source-root=/srv/shared/code/icrustmem` for
shared runner imports and its output-containment check. The runner and every
imported project helper were hash-equal between that source root and the
qualified worktree; the environment receipt records this comparison. It spawned
its own local server with `RRT_PIC_SERVER_URL` unset: pinned PocketIC binary
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`, client
`@dfinity/pic` 0.16.1. It closed the server after the run. The result's instance
number alone does not identify a shared server.

[Compact qualification receipt](services-receipt.json) pins source, manifests,
artifacts, native output, runner and server identity. The continuing IC reviewer
independently reviewed the raw result, source/environment receipts and generated
ordering and found no lifecycle blocker. This establishes same-artifact,
same-compiler restoration; it is not compiler-upgrade qualification.

## Limits

Service declarations currently require a concrete named-field or unit struct.
The macro does not inspect domain methods or infer whether an operation should
be an update. Rust's existing `ReadScope`/`Scope` types enforce their capabilities.
Views and guards remain synchronous and cannot escape their actor frame.

The native binding path gains no dynamic dispatch, allocation or Rc cloning per
projection. Shop now allocates its two shared service Rc values at startup; this
is the selected transient composition, not persistent sharing. This experiment
does not claim a Heavy16 improvement or qualify heap-independent stable roots.
Actual stable module use of the optional binding path remains covered by the
existing Store facade, rather than a newly migrated example in this candidate.
