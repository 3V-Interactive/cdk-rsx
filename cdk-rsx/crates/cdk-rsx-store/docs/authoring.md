# Application memory conventions

Use these rules when adding an owner, wiring an actor root or changing a memory
contract. [Engines](../../../../docs/engines.md) explains storage choices; [upgrades](upgrades.md)
defines admission, conversion and the single synchronous upgrade boundary;
[status](../../../../docs/status.md) records current limits.

## Owner folders and versions

Every stateful owner, including the actor root, has its own memory folder:

```text
src/
  lib.rs                    # endpoints call domain methods
  root/
    mod.rs                  # lifecycle, attachments and service binding
    storage.rs              # optional physical-provider setup
    memory/{mod.rs,v1.rs,v2.rs}
  governance/
    mod.rs                  # domain service, views and business operations
    memory/{mod.rs,v1.rs,v2.rs}
```

`memory/vN.rs` owns the complete persisted `Data`, any `Children`, and its opaque
`Memory` marker. When an optional integrity library manages part of the domain,
put its row, table, index, relationship and interpreting-rule declarations here
too; attach its opaque database beside ordinary SDK children. These are part of
the domain's memory contract, not a sibling application-wide `schema/` layer.
Attach the database directly if this owner may bind it. When only a
child service should bind it, put the database slot behind that child's
private key. Even with `data = ()`, the child's `module_memory!` declaration
keeps its parent from reaching the slot. A type alias alone permits rebinding.
Keep fields and `MemoryKey` private to that owner subtree. Parents receive the
marker and intentional constructors/converters; endpoints and other domains call
the owner's business methods instead of importing schema helpers.

`memory/mod.rs` only declares versions and selects `current`:

```rust
pub mod v1;
pub use v1 as current;
```

Active service code uses `memory::current`. Frozen parents pin exact child
`memory::vN::Memory` types, so changing `current` cannot retarget an old contract.
Versions belong to each owner: a root V4 may still attach governance V2. Do not
renumber unchanged children to match their parent.
Use the [application evolution guide](../../../../docs/evolution.md) to choose
which baselines to support. For each supported predecessor, freeze its exact
owner declarations and interpretation inputs. See
[root catalog admission](upgrades.md#contract-admission).

Keep the complete source-local converter in its target `memory/vN.rs`, including
its target action list, limits and mapping helpers. A parent converter delegates
to the exact child version's converter. Do not put converters in the selector or
route frozen code through `current`. Small domains need no further files. If a
version grows large, split it into `memory/vN/{rows,rules,conversion}.rs` and wire
those files into the owning `sources` or `dependencies`. Default source capture
includes the declaration file, not the whole Rust module tree.

Version the meaning that interprets persisted values: identity packing, units,
state tags, comparisons, quorum rules and configuration used by those rules.
Business methods must actually use those frozen helpers. Merely declaring a
policy constant does not connect it to admission: the selected memory, table or
projection must depend on it. Ordinary endpoint formatting and unrelated query
code need not become part of the frozen memory contract.

## Declare the record

List `cdk-rsx-engine-nyxus` in the application's direct dependencies when you
derive `NyxusData`. The expansion uses the engine crate path even when you
import the derive through Collections.
[Probe manifest](../../../../tests/canisters/root-authoring-probe/Cargo.toml)

For example, `src/scores/memory/v1.rs` can declare a Nyxus score map:

```rust
use cdk_rsx_collections::nyxus::Map;
use cdk_rsx_engine_nyxus::NyxusData;

#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::scores) scores: Map<u64, u32>,
}

#[cdk_rsx_store::memory(owner = crate::scores)]
pub struct Memory;
```

The [memory attribute](../../cdk-rsx-store-derive/src/lib.rs) generates
`ModuleMemory`, an owner-private `KEY`, and physical and source contracts.
`data = ()` declares an owner without fields;
`children = Children` adds attachments. Nyxus is the default engine. `hylix`
selects Hylix for the complete record; derive `Codec` and `HylixValue` on its
`Data` type instead.
One service may compose several private memories with different engines at any
depth beneath the root.

Persistent fields must use admitted engine carriers; ordinary Global-owned
`std::String`, `Vec`, `Box` and `Rc` remain transient. See
[collections](../../cdk-rsx-collections/docs/guide.md) for supported carriers and explicit conversion.
The compiled catalog collects the interpretation recipes visible to reflection.
Reflected Hylix records collect the codecs of their encoded payloads, including
logical key/value types hidden behind stable descriptors. An unused `Codec`
implementation on native data adds no codec policy. Minima carriers include
their concrete encoded contracts in their own recipes. Derived
`NyxusData` and `Codec` proofs capture the selected declaration; they preserve
recursive records without recursively evaluating child policy constants.
Freeze aliases and generic argument choices in the memory file or its
[`sources`](upgrades.md#contract-admission). Declare extra codec, comparator,
drop and configuration inputs through `sources` and `dependencies`.
`cdk_rsx_source_policy::source_policy!("v2.rs", "v2/rules.rs")`
can supply a source dependency; connect it to the selected declaration. Include
interpretation-changing compiled configuration explicitly through a semantic
contract. Saved Wire bytes require the exact frozen Wire/schema
contract on their owner; a generic byte carrier cannot infer it. Manual opaque
infrastructure proofs must supply complete own/helper interpretation policies.
See [upgrade contracts](upgrades.md#contract-admission).

### Work around pinned reflection compiler failures

If native code generation reports duplicate `drop_glue` for a retained map
with an array key alias such as `type Key = [u8; WIDTH]`, use the equivalent
literal width in the alias or declare a named key type. The signed release
registry used a transparent `NyxusData` key with the width in its own field.

```rust
const WIDTH: usize = 32;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, cdk_rsx_engine_nyxus::NyxusData)]
struct ProjectKey([u8; WIDTH]);
```

The support dashboard also reproduced duplicate `drop_glue` during wasm64
code generation for fixed arrays of retained records owning Minima sketches.
A bounded Nyxus `Vec` of the same records compiled with the same window
count. Rehearse a memory conversion if the array is already
part of a supported installed layout.
[Dashboard trial](../../../../research/experiments/2026-11-28-ai-agent-app-trials/wave-11-registry-cli/overview.md#installed-app-checks)

If const evaluation of a reflected field fails with `expected a computed
const` and `AliasConst`, use the same width as a literal in that field's
const-generic type, for example `Text<3072>`. Exercise the canonical Wasm
build. A check-only build can leave an associated ABI constant unevaluated.
For already frozen layouts, follow the ordinary upgrade qualification for
the changed source declaration.
[Native drop-glue reduction](../../../../research/experiments/2026-11-28-ai-agent-app-trials/wave-2/codegen-reduction.md) ·
[Const reflection reduction](../../../../research/experiments/2026-11-28-ai-agent-app-trials/release-replay/named-const-reflection.md)

### Retain a tagged enum

Use an explicit byte tag for a retained `u64` that can be absent. Add
`cdk-rsx-memory-abi` as a direct dependency and place
`#![feature(arbitrary_self_types_pointers)]` in the canister crate root. Build
the canister for wasm64 with the pinned compiler.
[Canonical build guide](../../../../docs/building.md)

```rust
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_memory_abi::Tagged;

#[repr(C, u8)]
#[derive(NyxusData, Tagged)]
pub(in crate::scores) enum LastScoreKey {
    Unset = 0,
    Recorded(u64) = 1,
}
```

Use explicit `u8` literals for every case and keep them in the frozen owner
version (for fieldless unit-only `Tagged` enums, use `#[repr(u8)]` instead of
`#[repr(C, u8)]`, which Rust rejects with `E0566`). Match the stored cases in
the owner and return `Option<u64>` as an ordinary Wire value at the endpoint. Use the same `Unset = 0` and
`Recorded(Snapshot) = 1` shape for an optional retained collection descriptor,
where `Snapshot` owns the collection and implements `NyxusData`. A native
`cargo check` can accept the derive before code generation checks the physical
layout. The canonical wasm64 build can reject a retained `Option<u64>` with
`native enum requires an explicit tagged representation`. The root authoring
probe checks both `LastScoreKey` cases and preserves the payload across KEEP.
[Root authoring probe](../../../../tests/canisters/root-authoring-probe/README.md) ·
[Native enum layout and niche rules](../../cdk-rsx-memory-abi/README.md)

## Discharge authoring obligations explicitly

Make source-known errors fail in types, derives, macros or constant evaluation,
and verify that the relevant static checks are instantiated. Keep runtime checks
for changing input, bounds, installed contracts, ownership, generations and live
borrows. Rebuilding fixed metadata or scanning unrelated owners on each request
does not replace a complete declaration or improve its proof.

When an interface requires a pure validator, projection, comparator, codec or
conversion mapper, its implementation must obey that contract. Keep it
deterministic over its specified immutable inputs: no clocks, randomness,
external calls, unrelated writes or reentrant mutation. Converters read only
their own source memory and delegate opaque children. Ordinary business service
composition remains separate from these restricted callbacks.

Shared aliases must not bypass the owner's write capability or alter values
whose interpretation depends on an immutable key/index. Admitting a carrier as
`NyxusData` or `HylixValue` establishes its stated storage contract; it does not
prove every higher-level invariant of a library using that carrier. Audit the
additional obligations of each unsafe implementation, including opaque owning
edges, resource retirement and interpretation helpers.

Declare the complete relevant source/helper/configuration closure in the owning
contract. Source reflection and derives cannot infer arbitrary custom
comparison, Drop, serializer or business-rule meaning. A type name, equal layout,
passing test or successful runtime access gate does not establish semantic
equivalence, purity or bounded custom work. Do not add runtime purity monitors
as a substitute for these author proofs.

Expected business rejection precedes persistent mutation. A returned `Err` does
not roll a Store frame back; failures after mutation must trap when rollback is
required. Native tests have no IC transaction: after a panic or a mutation/
conversion failure requiring rollback, restore or discard the complete affected
Store/provider image before continuing. Do not catch a panic and treat rebuilding
a transient service as recovery.

Store callbacks use the SDK's error type. Preserve a domain error from binding
by returning it as the callback value, for example
`actor.read(|scope, root| Ok(bind_domain(scope, root)))??`; the two `?` operators
preserve the frame error and domain error separately. Do not replace either with
generic `Conversion`. Validate expected business refusals before construction;
unexpected domain failures inside installation must trap with their original
cause. Conversion callback errors already trap after ownership is consumed and
retain their specific SDK cause.

Plan memory versions for the [single-upgrade migration policy](upgrades.md#single-upgrade-migration-policy).
The whole conversion, startup, validation, reindexing and restoration must fit
the selected canister upgrade budget. Large stable structures may require
representations whose supported changes avoid rewriting unchanged payloads.

## Bind services once, borrow access per call

Declare the service beside its business methods. For this fieldless service,
the attribute generates a private binding, `bind(ModuleRef)`, `view(access)`
and a borrowed view.

```rust
pub mod memory;
use cdk_rsx_store::{Access, Detached, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Scores;

pub(crate) fn create<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Mem::Memory>> {
    scope.create(&Mem::KEY, Mem::Data {
        scores: cdk_rsx_collections::nyxus::Map::new(),
    })
}

impl<A: Access> View<'_, A> {
    pub fn get(&self, player: u64) -> Result<Option<u32>> {
        Ok(self.memory.read()?.scores.get(&player).copied())
    }
}
impl View<'_, Scope<'_>> {
    pub fn put(&self, player: u64, score: u32) -> Result<()> {
        self.memory.write()?.scores.insert(player, score);
        Ok(())
    }
}
```

For a Hylix owner, add `binding = cdk_rsx_store::hylix::binding` to the
`#[cdk_rsx::service(...)]` attribute. This gives `read()` and `write()` the
encoded record view for that owner. Create it with `hylix::create` under an
attached stable-memory provider. See [Attach the Hylix arena](#attach-the-hylix-arena).
[Hylix counter service](../../../../tests/canisters/hylix-quickstart/src/counter/mod.rs) ·
[Hylix Quickstart](../../../../tests/canisters/hylix-quickstart/README.md)

Bind from a `ModuleRef` once during startup. Share services through their public
interfaces or transient `std::rc::Rc`. A composition service declares its actual
dependencies as `#[service]` fields; generated accessors borrow their views in
the caller's frame. For example, the root's `#[service] scores` field below
exposes `app.scores()` without opening another Store frame. See the
[service macro](../../cdk-rsx-macros/src/service.rs) and
[Store binding API](../src/binding.rs).

A `#[service]` field generates a dependency accessor. Keep implementation-only
children, such as a private text store, in ordinary private fields and call their
views inside the owner. Bind their opaque attachments during startup without
exposing a path that bypasses the owner's public methods.

For example, a register can hold a private `count: count::Count` field.
The generated view has a private `self.access()` method for borrowing that
child in the current frame. The parent can expose the child's count
without exposing its binding or write methods.

```rust,ignore
impl<A: Access> View<'_, A> {
    pub fn issued(&self) -> Result<u64> {
        self.service.count.view(self.access()).issued()
    }
}
```

In a write view, `self.service.count.view(self.access()).reducer()`
can supply the count leaf of the [private tree](#decide-and-apply-a-private-change).
Construct it before dispatch. Each leaf still decides from its own data.

For synchronous processing of large values, the owner can keep its data guard
and lend a read-only projection through a callback instead of cloning a DTO.
A signature such as `impl for<'row> FnOnce(&'row str)` prevents the lent text
from escaping the callback. This exposes selected data, not the private record
or memory key. The callback can still call other services; existing borrow
checks handle aliases, and its signature does not prove it has no side effects.

Queries enter through `root::read`, which lends `ReadScope`; updates enter through
`root::with`, which lends `Scope`. The bound scores service is called in those
scopes:

```rust
let score = root::read(|app| app.scores().get(player));
root::with(|app| app.scores().put(player, new_score));
```

Public business methods take domain arguments, without Store parameters or
ancestor forwarding closures. Read scopes cannot write. Release mutable guards
before callbacks or another service that may access the same memory. Scopes, views, guards and borrowed
values stay inside their actor frame and never cross `await`; carry owned DTOs
and acquire a fresh scope in the continuation. Validate business rejections
before mutation: returned errors still finalize write scopes, while traps rely
on IC rollback.

### Decide and apply a private change

A transient service can update its private Nyxus or Hylix data directly.
To compose several owners, give each one a [bound reducer](../src/reducer.rs).
Only the module sees its writable memory. A thunk is ordinary application
code that can consult read-only selectors from many services, choose an
action and return a reply. Each reducer validates the action against its
own current data and prepares the exact write or refuses. Keep calls to
other services, time, randomness and mutable globals out of both functions.
If a Takt handler invokes the thunk, reuse the current write scope.

```rust,ignore
use cdk_rsx_store::reducer::{self, Commit};

fn decide(data: &Mem::Data, action: &Reserve) -> std::result::Result<u64, Refusal> {
    data.available.checked_sub(action.amount).ok_or(Refusal::Insufficient)
}
fn apply(data: &mut Mem::Data, next: u64) {
    data.available = next;
}

impl View<'_, Scope<'_>> {
    pub(super) fn reducer(self) -> impl Commit<Reserve, Error = Refusal> {
        reducer::pure(self.memory, decide, apply)
    }
}
```

A parent gathers its own reducer and child reducers using the same scope.
Each leaf accepts the same action type and shares one refusal type.
For example, the market can compose its own check with the balance and
reservation services. Nesting specifies the application order.

```rust,ignore
let reducers = (market.reducer(), (balances.reducer(), reservations.reducer()));
let outcome = reducer::dispatch(&action, &reducers)?;
```

The outer `?` propagates a Store error. Return or handle `outcome`, whose
type here is `std::result::Result<(), Refusal>`. Store prepares left to right
and drops every earlier plan on refusal. On acceptance it applies the
plans in order. Any commit error traps, since returning an error after a
write can retain the earlier changes. Separate calls to dispatch have
separate admission decisions. Use one dispatch when all owners must agree.

A plan can hold the few rows selected by a native range search. The
[private binding](../src/binding/transition.rs) retains the read loan
and write function until the plan commits or drops. Include each owner
only once. Keep parent links stable, exclude shared mutable aliases and
never carry a plan across an await. Retire displaced Hylix values.

For a single local owner, `self.memory.transition(&action, decide, apply)`
is a shorthand that can return a write-loan error before any write.
Specialized services can implement `Prepare<Action>` and `Commit<Action>`
with a private plan. The commit method receives `&reducer::Local`.
Bind the plan to the original owner. Dropping it must have no business
effect. Forward every failed child commit with `?` or trap immediately.
If a custom committer returns success after an error, the dispatcher
can persist earlier writes. [Mixed-engine tests](../tests/reducers.rs)
exercise refusal order, loan release and a late write failure.

For a replayable operation, keep the raw tree inside the authorized
service. Bind it with Rechain's `recorded::<Chain, _>(reducers)` and
dispatch through history. Rechain records the accepted action according
to the chain's record hook. Each application of the action computes a
fresh plan. Exposing a writable raw tree would permit unlogged dispatch.

### Bind transient service fields

Keep the score map in `Mem::Data` and reusable scratch on `Scores`. Declare
transient fields on a concrete service struct. Its generated `bind` takes
`ModuleRef<Mem::Memory>` first, then the named fields in declaration order.
The view gets a shared reference `self.service` only when you declare fields.
Leave off `#[service]` for ordinary fields. The macro reserves `memory` for
the binding.

For signed high scores, add `cdk-rsx-platform` at your SDK version and
`cdk-rsx-crypto-mldsa` 0.1.0 as direct dependencies. Save the trusted
referee's 1,312-byte ML-DSA-44 public key in `src/scores/referee.pk`.
In `src/scores/mod.rs`, replace the unit `Scores` declaration, keep `create`
and `get`, and make `put` private.

```rust
use cdk_rsx_crypto_mldsa as mldsa;
use cdk_rsx_platform::scratch::Workspace;
use cdk_rsx_store::ModuleRef;

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Scores {
    scratch: Workspace,
    referee: &'static [u8; mldsa::PUBLIC_KEY_BYTES],
}

impl Scores {
    pub(crate) fn open(reference: ModuleRef<Mem::Memory>) -> Self {
        Self::bind(
            reference,
            Workspace::new(mldsa::WORKSPACE_BYTES),
            include_bytes!("referee.pk"),
        )
    }
}

impl View<'_, Scope<'_>> {
    pub fn submit(&self, player: u64, score: u32, signature: &[u8]) -> Result<bool> {
        if self.get(player)?.is_some_and(|best| score <= best) {
            return Ok(false);
        }
        let mut message = [0; 12];
        message[..8].copy_from_slice(&player.to_le_bytes());
        message[8..].copy_from_slice(&score.to_le_bytes());
        let valid = self.service.scratch
            .with_bytes(mldsa::WORKSPACE_BYTES, |bytes| {
                mldsa::with_workspace(bytes, |verifier| {
                    verifier.prepare_paired_bytes(self.service.referee);
                    verifier.verify(&message, b"scores-v1", signature)
                })
            })
            .expect("scratch unavailable")
            .expect("full aligned verifier workspace");
        if valid {
            self.put(player, score)?;
        }
        Ok(valid)
    }
}
```

In the [root binding](#keep-the-root-declarative) shared by install and
restore, replace `Scores::bind(scores)` with `Scores::open(scores)`. Each
binding gets fresh scratch and the key embedded in that build. Accept
`signature: cdk_rsx::wire::bytes::ByteBuf` in the update and call
`root::with(|app| app.scores().submit(player, score, &signature))`.
Only the best verified score per player goes into retained memory.

The [platform workspace](../../cdk-rsx-platform/README.md#reusable-scratch)
allocates its cap rounded up to a multiple of 64 KiB on first nonempty use.
It clears the borrowed bytes on return. A nested loan on the same workspace
returns `Busy`.
The [experimental ML-DSA verifier](../../crypto/mldsa/README.md#borrow-initialized-bytes-for-a-batch)
borrows those bytes for one call. This example traps on workspace failure
and returns `false` for a rejected score. Neither loan may cross `await`.

Other transient fields need their own restore steps. For
[timers](../../cdk-rsx-timers/README.md), retain deadlines and operation IDs.
After saving the rebound app, register pending timers again from those
deadlines and keep the new `TimerId` values on the service. For a
[Minima provider](../../cdk-rsx-engine-minima/README.md#hylix-composition-and-keep),
release the old arena during teardown. After admission, reopen the arena with
`Arena::open(physical_memory, root.clone())` using the retained root descriptor.
Pass the reopened arena to `bind`. Format only on fresh install.

## Account for child ownership

For named child slots, `module_memory!` declares the memory and its accounted
child group together. Fields name exact module memory types. The helper supplies
their `ChildSlot` wrappers.

```rust
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) scores: crate::scores::memory::v1::Memory,
    }
}
```

It preserves the ordinary physical/ownership certificates and owner-private
`KEY`; the child group uses concrete generic parameters for reflected types.
Optional `sources = [include_str!("v2/rules.rs")]` before `dependencies` captures
additional files. Use this declaration at every ancestor with named slots when
a nested owner contains an Ashroot database. Custom groups, including
`ChildMap<K, M>` dynamic children, use `#[memory]` with `module_children!`.
[Quickstart root](../../../../tests/canisters/quickstart/src/root/memory/v1.rs) ·
[Ashroot binding guide](../../cdk-rsx-ashroot/docs/authoring.md#install-and-bind-through-the-owning-application)

Create and take return move-only `Detached` tickets. Attach the ticket
inside the same write scope; an unconsumed ticket retires its module during
finalization. Keep create/move/attach sequences in one `root::with` call.
Each child has one persistent owner. `ModuleRef` and transient service `Rc`
references do not retain it. Parents manage attachments and call child services
without accessing child fields.

## Keep the root declarative

`root/` contains persistent attachment composition, construction, upgrade
delegation and startup dependency wiring. Stateful modules own business methods,
dynamic child management and their tests. Constructors create empty domain state
unless application configuration requires initial values.

Mark the root's memory module and declare the actor field on the bound app:

```rust
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: cdk_rsx_store::Actor<memory::current::Memory>,
    #[service]
    scores: crate::scores::Scores,
}

fn bind(actor: cdk_rsx_store::Actor<memory::current::Memory>)
    -> cdk_rsx_store::Result<()>
{
    let scores = actor.read(|scope, root| {
        root.children(scope, &memory::current::KEY)?
            .scores.reference(scope)?
            .ok_or(cdk_rsx_store::Error::NotInstalled)
    })?;
    save(App::new(actor, crate::scores::Scores::bind(scores)));
    Ok(())
}
```

In the `install(_: ()) -> cdk_rsx_store::Result<()>` callback, use
`Store::initialize()` on Wasm and `Store::default()` on native. Call
`store.install(&memory::current::KEY, ...)` to create the root with
`scope.create(&memory::current::KEY, ())`, create the scores child with
`crate::scores::create(scope)`, attach it through the root's `scores` slot in the
same scope, and return the root ticket. Pass the resulting actor to `bind`.

The `reopen() -> cdk_rsx_store::Result<()>` callback opens the admitted Wasm
Store with `unsafe { Store::reopen()? }`, then opens the typed root with
`store.open(&memory::current::KEY)?` and passes it to `bind`. This unsafe call
requires the canonical startup guard to have admitted the saved representation;
it is only valid inside the generated restoration lifecycle. Rebuild transient
services after any required owner-local conversion.

The [root attribute](../../cdk-rsx-macros/src/root.rs) generates app
storage, `save`, endpoint-facing `read/with` and teardown registration. Domain
drain and shutdown use explicit `check`/`shutdown` callbacks; registered extra transient
roots use `transients = [CACHE]`. See [upgrades](upgrades.md) for lifecycle rules,
[runtime memory](../../../../docs/runtime-memory.md) for transient lifetimes and
[Store construction](../src/backend.rs) for the
installation and reopening APIs.

### Attach the Hylix arena

When any child uses Hylix, including direct stable Rechain history, attach
one arena to the actor's Store **before** installing or opening the root.
Use direct dependencies on `cdk-rsx-engine-hylix` and `cdk-rsx-platform`
at the app's SDK version. These snippets assume the app owns the whole
stable address space. A second owner needs a shared partitioning design.

In the install hook, replace the starter's Store initialization with the
following setup. Keep the existing root creation and child attachment code.

```rust
use cdk_rsx_engine_hylix::{Arena, HYLIX_POLICY};
use cdk_rsx_store::Store;

#[cfg(target_family = "wasm")]
let (store, bytes) = (Store::initialize()?, unsafe {
    // SAFETY: this is the only provider for this canister's stable memory.
    cdk_rsx_platform::StableMemory::acquire()
});
#[cfg(not(target_family = "wasm"))]
let (store, bytes) = (Store::default(), cdk_rsx_platform::VecMemory::new());
let arena = Arena::format(bytes, HYLIX_POLICY).map_err(|_| cdk_rsx_store::Error::Hylix)?;
let store = store.with_hylix(arena)?;
```

In the Wasm branch of the restore hook, open the same arena with the same
contract before calling `store.open`. Reuse the imports above.

```rust
// SAFETY: startup admitted the retained Store and teardown released the provider.
let (store, bytes) = unsafe { (Store::reopen()?, cdk_rsx_platform::StableMemory::acquire()) };
let arena = Arena::open(bytes, HYLIX_POLICY).map_err(|_| cdk_rsx_store::Error::Hylix)?;
let store = store.with_hylix(arena)?;
```

Propagate an open failure. Formatting here would discard retained data.
Keep an existing owner's arena contract and use the same Store for all
Hylix children. For query cursors see [read-only pages](../../cdk-rsx-collections/docs/guide.md#continue-a-read-only-page-after-a-text-key).

## Keep endpoint data typed

Public DTOs are target-independent:

```rust
#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Score {
    pub player: u64,
    pub value: u32,
}
```

Their declaration order is their Wire contract. Return owned DTOs from services;
do not expose persistent carriers, keys or guard references. See the
[Wire guide](../../cdk-rsx-wire/docs/guide.md).

Use [building](../../../../docs/building.md) and [testing](../../../../docs/sdk-testing.md) for qualification commands;
the [kernel](architecture.md) owns the architectural explanation.
