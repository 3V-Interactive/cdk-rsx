# cdk-rsx: shared Wasm runtime fork with Store

The fork was introduced on 16 October 2026. This note describes its current
integration; [convention](../docs/convention.md), the
[whitepaper](../docs/ver1/design/kernel.md) and
[verification](../docs/ver1/docs/verification.md) are the current authoring and
qualification references. All implementation and build state belongs to this
repository; neighboring repositories were read-only. This supersedes the
composition recommendation in [the earlier CDK study](ic-rust-cdk-compatibility.md).
The user chose a clean fork with one memory system and no legacy API surface.

## What was forked

The pinned released IC Rust CDK source supplied IC calls, reply/reject handling,
cycle accounting, execution contexts, trap cleanup, timers, endpoint generation
and management conveniences. Those are useful independently of its old storage
helpers. We copied six crates into `ver1/crates/cdk-rsx*` and rewired them to local
path dependencies. [UPSTREAM.json](../../../ver1/crates/cdk-rsx/UPSTREAM.json) records
published archive hashes and source commits; each crate retains Apache-2.0 licensing.
The [fork notes](../../../ver1/crates/cdk-rsx/UPSTREAM.md) list exact versions and removals.
No upstream CDK runtime remains as an alternate dependency.

wasm64 is the Cargo default; wasm32 selects the same modern runtime and Store
through `CDK_RSX_WASM_TARGET`. Native targets are selected for tests/tools. The
[target contracts and qualification](../../experiments/2026-10-18-memory/2026-10-18-wasm-targets.md) distinguish
actual high-address/KEEP checks from matched application measurements. The final
artifact still needs our
layout validation, startup transformation and retention metadata; changing the
Cargo target alone would not make an ordinary Rust heap persistent.

Removed API surface includes stable save/restore helpers, public raw stable
bindings, the legacy executor adapter, independent lifecycle
hook attributes, crate-name compatibility overrides and runtime Candid interface
extraction. Store's platform backend retains the stable64 imports it owns.
Candid 0.10.38 and the management wire-type crate remain dependencies for their
respective protocols, not competing persistence runtimes.

## The important memory boundary

Our durable graph consists of codecs, qualified handles and allocated Store
resources. It can cross between retained and stable arenas. Runtime futures,
callback environments, timer registries and ordinary Rust allocations remain in
the transient arena. A pending future must remain allocated across IC messages,
so the allocator cannot reset at each call. It is rebuilt only at installation,
after the old runtime has drained.

The retained backend is a fixed byte arena beginning at 1026 MiB, with its
64-byte bootstrap fixed separately at 16 MiB. Growth uses Wasm `memory.grow` and never moves
existing durable bytes. Ordinary allocations use a separate reusable heap in
`[2 MiB, 1026 MiB)`, excluding the bootstrap. Startup resets the 2 MiB
stack/static range and rebuilds allocator ownership without clearing heap payload.
Stable payloads use stable64 copy calls, while retained reads
can lend checked bytes. Both placements are one Store graph and require KEEP
on upgrade, including stable-heavy applications.
[Platform backend](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs),
[transient allocator](../../../ver1/crates/cdk-rsx-platform/src/transient.rs).

`root::with` and `with_store` offer synchronous closure access. References cannot
escape those closures; callers take owned values or handles and re-open after
awaiting. The advanced `reopen` lease remains available, and scheduling a CDK IC
call while holding it traps. This check does not prohibit every possible custom
Future implementation from suspending with arbitrary application state.

The SDK keeps the opened Store resident during the binary's lifetime.
`reopen` acquires that Store's lease on ordinary calls; it does not reconstruct
its directory on every operation. Startup after installation or upgrade opens
the durable image. Read/write admission caches remain scoped to their access
capability; resident Store state is not an application payload cache.
[Store host](../../../ver1/crates/cdk-rsx/src/wasm.rs).

An executor becoming idle is insufficient by itself: a canceled future can leave
an actual IC callback outstanding. The call layer therefore counts successful
async submissions until callback delivery or cleanup, independent of future
cancellation. Timer dispatch contexts also hold executor method handles. The
root's generated pre-upgrade hook requires both drained call callbacks and an
idle executor before transient memory reconstruction.

This is an upgrade-time guard and constant-size per-call accounting, not a scan
of Store resources or a new workload on every map operation. It does not invent
a replacement IC scheduling protocol. Existing callback rollback and cleanup
semantics are retained. The new management `InstallMode::Upgrade` always requests
keep-memory mode and runs the pre-upgrade guard. Controllers making raw IC calls
must follow the same contract.

The optional root `runtime` hook is synchronous and must return `()`. It runs
after Store release following initialization or conversion. Timer registrations
are rebuilt there; durable scheduling intent belongs to the root. Ordinary Rust
continuations are not persistent and are not migrated as part of root memory.

## Review findings incorporated

Independent read-only reviews identified three concrete integration issues:

1. Timer cleanup needed to enter the failed method's recovery context, release
   dispatch counters and remove one-shot resources. Leaving a method context
   behind could permanently block the new upgrade guard.
2. A serial timer canceled while suspended must not write back through a removed
   slot. Both serial completion and repeated factory invocation now restore only
   a still-present slot. Discarded closures are dropped outside the registry borrow,
   so their destructors can safely interact with timers.
3. Runtime restoration must reject async functions and unhandled Result returns
   during compilation; silently discarding either could omit timer reconstruction.

Native regression tests cover cleanup/context release and restoration into a
canceled slot, including a destructor that re-enters the registry. They do not
alone establish every possible IC timer failure sequence.

## Qualification and limits

The [verification record](../docs/ver1/docs/verification.md) and the generated
[application report](../../../ver1/tests/apps/report.json) contain the executed results.
The async fixture uses separate application subnets, real await/callback delivery,
a 256-KiB future allocation, repeated callback traps and both memory domains.
Long peer messages use IC instruction slicing to make suspension observable;
the harness submits management/ingress messages and polls one round at a time,
avoiding blocking helpers that can finish unrelated calls before observation.

Focused cases cover Store access during another call's suspension, a rejected
peer call, a held-Store call rejection, 64 callback traps with recovery drops and
rollback, in-flight upgrade rejection, stopped/drained replacement and timer
registration reconstruction. The ordinary app and low-level memory suites remain
separate evidence for typed root conversion, IC installation slicing, whole-install
rollback, nested storage, scaling and addresses above 4 GiB.

This is not blanket qualification of all management APIs, every cancellation
combination, composite-query behavior, every timer cleanup path on IC, unbounded
concurrent futures, full-capacity memory or long-run allocator fragmentation.
In particular, cancellation with a second callback still outstanding requires
additional runtime evidence; source review of its counter is not that evidence.
The fixed transient arena and bounded Candid envelopes remain explicit limits.

## Follow-up: application authoring

Ordinary apps use typed endpoint attributes, shared controller guards and
`root::read`/`root::with`. The `#[cdk_rsx::root]` marker on `pub mod memory;`
binds services once after installation or upgrade. `Bindings` derives typed
scoped service views; stateful services hold a private `Memory<Mem::State>` and
parents store opaque child handles. This replaces the earlier per-access root
facade. Build fixtures check typed contracts, visibility and generated paths.

Endpoint macros also own IC-only compilation. No application architecture cfg
wrappers are needed. Native tests exercise ordinary domain functions and validate
macro declarations; wasm64 builds/PocketIC check endpoint bodies. The root's
optional runtime setup accepts a synchronous closure, keeping transient timer
registration code inside the root declaration. The app harness now checks every
controller guard before decoding and explicit request/envelope bounds.
