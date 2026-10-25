# cdk-rsx

An Internet Computer SDK for wasm64 with Store as its sole persistence system.
This is a local source fork of IC Rust CDK, integrated with the controlled retained
memory profile. It is an unreleased prototype; there are no legacy compatibility
APIs or alternative storage backends in the SDK.

The root owns persistent application state. Mark it once in `root/mod.rs`:

```rust,ignore
#[cdk_rsx::root]
pub mod memory;
```

`root/memory/mod.rs` selects the current `v1.rs` or `v2.rs` contract. Each version
owns its complete types, constructor and any conversion from its frozen
predecessor. Root and child records derive `Persistent, MemoryContract`; the root
also declares `actor_memory!`. Frozen parents pin exact child versions through
their opaque `MemoryHandle` types. The marker generates initialization, upgrade
checks, conversion and allocator integration. Persistent children may live in
retained or stable memory; all belong to the same Store and root graph.

Use `bindings = MyApp, bind = MyApp::bind` to construct transient services from
installed opaque child handles once after installation/conversion. A service's
private `memory: cdk_rsx_store::binding::Memory<Mem::State>` field lets `Bindings`
generate its constructor and scoped memory view. Read methods require `Access`;
write methods require `MutAccess`. Services may share dependencies through `Rc`
and call public methods without Store arguments. The root only composes memory
and startup dependencies. See the repository [conventions](../../../convention.md)
for complete setup.

Declare public endpoints as ordinary functions with `#[query]` / `#[update]`,
using `guard = cdk_rsx::guards::controller` for controller-only updates. The SDK
owns Wasm exports, Wire decoding/replies and target selection; apps need no
target `cfg` wrappers. Controlled internal endpoints use the bounded raw mode and
`cdk_rsx::wire`; see the [Wire guide](../../docs/wire.md) for payloads, calls,
paired private init/upgrade decoders and metadata. Annotated endpoint bodies
compile only for IC. Native tests call
ordinary domain functions; actual Wasm builds and PocketIC check the endpoints.
Optional `runtime = || { ... }` in the root marker reconstructs timers after
installation or upgrade; this synchronous closure must return `()`.

```rust,ignore
#[cdk_rsx::query]
fn banner() -> String {
    root::read(|app| app.settings().banner())
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn set_banner(banner: String) {
    root::with(|app| app.settings().set_banner(&banner));
}
```

The example uses the [Shop settings service](../../canisters/shop/src/settings/mod.rs).
Store access is synchronous and released before an IC call suspends. Values
returned by the closure are owned; scoped views and guards cannot cross `await`.
Keep create/move/attach operations inside one `root::with` closure, whose end
finalizes persistent attachments. Returned handles are IDs; only references
saved under the root keep their resources alive. Store has no undo journal:
persistence failures trap and the IC rolls back the execution across both
placements. Validate ordinary business rejections before mutation.

The advanced lease API also checks release at call scheduling.
Ordinary futures and timer registrations are transient. Stop/drain before
upgrade: the generated pre-upgrade guard rejects outstanding callbacks/tasks.
An optional runtime hook reconstructs timer registrations after root installation.
No pre-upgrade serialization is needed. The controlled compiler enables and denies
`must_not_suspend` for advanced leases. This catches common suspension mistakes;
its incomplete nested-type propagation does not replace scoped access or the
runtime call-boundary guard.

The SDK has local API, macros, system bindings, executor, timers and management
crates. `cdk-rsx-management::InstallMode::Upgrade` selects
`wasm_memory_persistence = keep` and runs the generated guard. Every Store graph
requires this mode, including graphs with mostly stable payloads. Application
Wire is embedded in `cdk-rsx:wire` Wasm metadata by the
build tool; there is no interface-query method. Native-only endpoint descriptors
produce `root::wire_interface()` for build tools. The host generator uses the same Cargo
features as each Wasm revision; final validation compares the public service and
compiler-emitted raw-method inventory with actual exports. Raw methods and
private raw constructors are absent from the public DID. Transport DTO definitions
must be target-independent. Custom codecs and manual replies on public typed
methods must honor their declared Wire types.

Build your application's checked final artifact with the SDK's generic builder:

```sh
python3 /path/to/icrustmem/ver1/tools/build-app.py \
  --manifest-path /path/to/my-app/Cargo.toml \
  --out-dir /path/to/my-app/artifacts
```

The library declares `crate-type = ["cdylib", "rlib"]` and exports its public
`root` module. The builder supplies the pinned wasm64 profile, derives Wire
from `root::wire_interface()` with the same Cargo features, then prepares and validates
the final Wasm. Use `--features`, `--no-default-features`, `--all-features`,
`--package` and `--name` as needed. Caller-selected `CARGO_HOME`,
`CARGO_TARGET_DIR` and `TMPDIR` remain in effect. No application descriptor binary
or handwritten interface is needed. See [building](../../BUILDING.md) for
first-checkout setup, isolation and artifact details.

Native testing explicitly selects the host target via `tools/env.sh`.
See [provenance](UPSTREAM.md), [the quickstart](../../canisters/quickstart/src/lib.rs)
and [qualification](../../docs/verification.md).
