# cdk-rsx

A wasm64-only Internet Computer SDK with Store as its sole persistence system.
This is a local source fork of IC Rust CDK, integrated with the controlled retained
memory profile. It is an unreleased prototype; there are no legacy compatibility
APIs or alternative storage backends in the SDK.

The root owns persistent application state. Mark it once in `root/mod.rs`:

```rust,ignore
#[cdk_rsx::root]
pub mod memory;
```

The selected `memory/vN.rs` owns its types, constructor and conversion from its
predecessor. The marker generates initialization, upgrade checks, conversion and
allocator integration. Persistent children may live in retained or stable memory;
all belong to the same Store and root graph. Use `bindings = MyApp, bind = MyApp::bind` to construct transient services from
installed opaque child handles once after installation/conversion. `Bindings`
derives their lightweight typed views. Services may share dependencies through
`Rc` and call public methods without Store arguments. See the repository
[conventions](../../../convention.md) for complete setup.

Declare endpoints as ordinary functions with `#[query]` / `#[update]`, using
`guard = cdk_rsx::guards::controller` for controller-only updates. The SDK owns
Wasm exports, Candid decoding/replies and target selection; apps need no target
`cfg` wrappers. Annotated endpoint bodies compile only for IC. Native tests call
ordinary domain functions; actual wasm64 builds and PocketIC check the endpoints.
Optional `runtime = || { ... }` in the root marker reconstructs timers after
installation; this synchronous closure must return `()`.

```rust,ignore
#[cdk_rsx::update]
async fn refresh(peer: candid::Principal) -> u64 {
    let key = root::read(|app| app.key());
    let value = cdk_rsx::call::Call::unbounded_wait(peer, "lookup")
        .with_arg(key).await.unwrap().candid::<u64>().unwrap();
    root::with(|app| app.set_value(value));
    value
}
```

Store access is synchronous and released before an IC call suspends. Values
returned by the closure are owned. Returned handles are IDs; only references
saved under the root keep their resources alive. The advanced lease API also checks release at call scheduling.
Ordinary futures and timer registrations are transient. Stop/drain before
upgrade: the generated pre-upgrade guard rejects outstanding callbacks/tasks.
An optional runtime hook reconstructs timer registrations after root installation.
No pre-upgrade serialization is needed. The controlled compiler enables and denies
`must_not_suspend` for advanced leases. This catches common suspension mistakes;
its incomplete nested-type propagation does not replace scoped access or the
runtime call-boundary guard.

The SDK has local API, macros, system bindings, executor, timers and management
crates. `cdk-rsx-management::InstallMode::Upgrade` retains memory and runs the
guard. Application Candid is embedded in `candid:service` Wasm metadata by the
build tool; there is no interface-query method. Native-only endpoint descriptors
produce `root::candid()` for build tools. The host generator uses the same Cargo
features as each Wasm revision; final validation compares service names/modes
with actual exports. Transport DTO definitions must be target-independent.
Custom codecs and manual replies must honor their declared Candid types.

Cargo defaults to wasm64. Build the checked final artifact using the repository's
`tools/wasm-retain/build-apps.sh`; a raw Cargo Wasm is not yet a prepared Store
canister. Native testing explicitly selects the host target via `tools/env.sh`.
See [provenance](UPSTREAM.md), [the quickstart](../../canisters/quickstart/src/lib.rs)
and [qualification](../../docs/verification.md).
