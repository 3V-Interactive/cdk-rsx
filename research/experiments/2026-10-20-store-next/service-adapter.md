# Existing authored service views

This bounded increment makes existing RRT library services available to the
generated service composition. It adds a static projection implementation;
fields, constructors, binding validation, authored views, persistent ownership
and application lifecycle policy remain as authored.

```rust
#[cdk_rsx::service_view(view = EngineView<'a, A, D, E>)]
impl<D, E> Engine<D, E>
where
    D: PayloadContract + PayloadSize + Clone,
    E: PayloadContract + PayloadSize + Clone,
{
    // Existing bind, view and domain methods.
}
```

The attribute marks the inherent impl containing `view`, so its actual generic
parameters and where clause supply the implementation's precise bounds. In the
example, the generated bridge is:

```rust
impl<D, E> cdk_rsx_store::binding::Service for Engine<D, E>
where
    D: PayloadContract + PayloadSize + Clone,
    E: PayloadContract + PayloadSize + Clone,
{
    type View<'a, A: cdk_rsx_store::Access + 'a> = EngineView<'a, A, D, E>
    where Self: 'a;
    #[inline]
    fn view<'a, A: cdk_rsx_store::Access + 'a>(
        &'a self, access: &'a A,
    ) -> Self::View<'a, A> {
        Engine::<D, E>::view(self, access)
    }
}
```

There is no new view wrapper, actor frame, Rc clone, allocation, dynamic dispatch
or RootService certificate. Rust checks the annotated return type against the
actual inherent method; the macro uses no cast. A generated `#[service]` field
can now project these existing services using the same static GAT interface as
the concise owner service declarations.

The marked impl reserves `'a` and `A` for the borrowed frame template. Trait
impls, missing/unsafe/async view methods and ambiguous frame parameter names
reject with macro diagnostics. Conditional views gate the marked inherent impl,
whose conditions are mirrored on its bridge; method-only conditions reject to
avoid accidentally resolving a missing inherent view back to the trait method.
This is a small authoring constraint, not a compatibility adapter.

Applied source coverage is RRT Reactor transport Runtime and Reactor, Rechain
Runtime, Takt Runtime and Coordinator, generic Takt Engine and Fourcans Flows.
Fourcans's real RootView/FlowsView projections now call `Service::view` for its
Flows, generic local engine and shared Reactor/runtime/coordinator. Their public
return types and the custom root's drain/shutdown/inventory remain unchanged.
No RRts service bodies, frozen schemas or generated workflow definitions changed.

## Native qualification

The branch includes the already integrated generic memory declarations
`c73a3846`, provider profiling/map prerequisites `a61d3774`/`aa909c68`, scoped
provider workspace `0ad3bf60` and RRT/RRts memory conversion `3e548b62` as
dependencies. The two RRT/RRts lockfiles add the SDK's already selected mandatory
Collections dependency. Full locked offline metadata resolves for all three
SDK, RRT and RRts workspaces after materializing their required source members.

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/collections
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/services
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-macros --offline --locked
cargo test --manifest-path rrt/Cargo.toml --offline --locked \
  -p cdk-rsx-reactor -p cdk-rsx-rechain -p cdk-rsx-takt \
  -p rrt-fourcans-canister
```

PASS: 11 macro tests, 127 RRT functional tests and eight Reactor/Rechain
doctests. Fourcans has 14 tests, including all seven original graph effect-count
checks and the new real composition test. The new test proves that projected
Flows and its generic Engine refer to their original service addresses, pending
and shared runtime state read through the current query frame, peer mutation is
visible through another service in the same write frame, and repeated
projections leave all relevant Rc counts unchanged.

The Reactor doctests include a positive read projection, rejection of query
mutation through the bridge, and rejection of a projected view escaping its
actor frame. Existing Rechain selector/commit-token capability failures remain.
These exercise the actual library adapter rather than a token-only model.

Raw logs remain outside the worktree at
`/srv/shared/code/icrustmem/rrt/tmp/store-round2/services/adapter-native-final.log`
and `adapter-macros-final.log`. The combined final Wasm and lifecycle gates are
coordinator-owned; this increment makes no new IC, Heavy16 performance or
compiler-upgrade claim. The earlier [admission gate](root-admission.md) remains
qualified only for its recorded exact source/artifact set.
