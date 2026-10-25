# IC Rust CDK compatibility with our Store

Research date: **2026-10-16**.

This is the **historical pre-fork assessment**, not current integration advice.
The project subsequently implemented the local cdk-rsx fork, initially on wasm64,
and removed the external CDK runtime path. The current SDK supports wasm64 only;
the temporary wasm32 option was [removed](../../experiments/2026-10-18-memory/2026-10-18-wasm64-only.md). The
[runtime heap](../../../docs/runtime-memory.md) now reserves 1 GiB. The sections below preserve the inspected
versions, original recommendation and evidence limits at that date. In
particular, `root!`, the linear free-list allocator and the proposed dependency
composition describe that earlier state. Current behavior is in
[cdk-rsx findings](cdk-rsx-fork.md), [convention](../docs/convention.md), the
[whitepaper](../docs/ver1/design/kernel.md) and [verification](../docs/ver1/docs/verification.md).

## Conclusion and evidence level

Our retained/stable `Store` and the upstream IC Rust CDK are architecturally
composable. The recommended approach is to retain our allocator, startup
transform, root graph, collections and upgrades, while reusing upstream
transport, system APIs, endpoint support and async execution.

This conclusion comes from read-only inspection of our implementation, released
crate archives, and primary upstream sources by a lead researcher and two focused
reviewers. **No CDK compatibility build or PocketIC integration test was
performed during this assessment.** Existing memory tests then established the synchronous host's
behavior; they do not establish compatibility with CDK callbacks, futures or
timers.

No inspected requirement forces us to use the CDK's stable-storage helpers.
Conversely, using our storage does not make ordinary Rust futures durable across
binary replacement.

## Versions inspected

The published versions verified on the research date were:

| Component | Version | Published source commit |
| --- | --- | --- |
| `ic-cdk`, `ic-cdk-macros`, `ic0` | `0.20.3`, `0.20.3`, `1.2.0` | `624606f7fd1ecd6668e9608594946486aec29167` |
| `ic-cdk-executor` | `2.0.0` | `bb89b46a2b6027c5a3a9ff8aa4574891a0e9901c` |
| `ic-cdk-timers` | `1.0.0` | `c3f3885f5f71c5ff1ab0bfd61bc929e1ad84f499` |
| `ic-cdk-management-canister` | `0.3.0` | `070233b9c2820032b37ccf60ad9643eeb22b63a7` |

Commits were read from the published archives' `.cargo_vcs_info.json`. CDK
0.20.3 was published on September 15, 2026. Its dependencies include Candid
`^0.10.28`, executor `^2.0.0`, macros `=0.20.3`, and `ic0 ^1.2.0`; our Candid
0.10.35 satisfies that constraint. CDK/macros/ic0 require Rust 1.88, while
executor 2.0.0 requires 1.85. These declared versions do not reveal an immediate
conflict with our pinned November 2025 nightly, but do not prove toolchain
compatibility. [Published CDK manifest](https://docs.rs/crate/ic-cdk/0.20.3/source/Cargo.toml),
[executor manifest](https://github.com/dfinity/cdk-rs/blob/bb89b46a2b6027c5a3a9ff8aa4574891a0e9901c/ic-cdk-executor/Cargo.toml),
[management crate](https://docs.rs/crate/ic-cdk-management-canister/0.3.0).

## What can be reused

| Component | Assessment | Integration boundary |
| --- | --- | --- |
| Caller/controller identity, time, cycles, instruction counters, logging, certification APIs | Reusable | Ordinary IC system services; no persistent allocator ownership |
| Candid and principal types | Reusable | Transport values remain separate from persistent codecs |
| Query/update attributes | Reusable with bounded-input integration | Keep our lifecycle exports and authoritative Candid metadata |
| Inter-canister calls and executor | Reusable in principle | Runtime allocations survive messages; Store access ends before suspension |
| Management-canister helpers | Reusable | Upgrade tooling must explicitly request retained-memory `keep` |
| Timers | Optional and reusable in principle | Persist logical schedules in the root; reconstruct transient registrations |
| `storage::stable_save`, `stable_restore`, direct stable writers | Excluded from application storage | Our Store owns the entire physical stable address space |
| CDK init/post-upgrade attributes | Do not independently install | Our `root!` owns these exports |

The useful API surface is already separated into modules and crates. Depending
on `ic-cdk` brings executor/macros as dependencies, but does not invoke storage
functions or install a second persistent allocator. There is no storage feature
that must be disabled to obtain this separation.
[CDK modules and manifest](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/lib.rs),
[system APIs](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/api.rs).

Our physical stable-memory ownership is explicit in
[the platform adapter](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs). CDK
`stable_save` uses a default writer starting at offset zero. Calling it would
overwrite Store-owned bytes. `stable_restore` interprets the whole stable image
as its own Candid value and is likewise inappropriate. Independently instantiated
stable structures have the same ownership problem. This is a usage boundary,
not a reason to fork the CDK.
[Storage helpers](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/storage.rs),
[stable writer implementation](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/stable.rs).

## Wasm64, allocator and startup

CDK 0.20.3 explicitly documents experimental `wasm64-unknown-unknown` support
using nightly Rust and `-Z build-std=std,panic_abort`. Its system bindings use
`usize` for memory pointers, lengths and callback environments, with `u64` for
stable64 addressing. The inspected bindings therefore account for wasm64 rather
than assuming every pointer fits in 32 bits.
[Build instructions](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/README.md),
[system bindings](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic0/src/sys.rs).

The controlled layout inspected at the time reserved:

- 0–1 MiB for the stack.
- 1–2 MiB for statics/BSS.
- 2–16 MiB for runtime allocations.
- 16 MiB onward for the durable retained arena.

Ordinary allocations survive messages and are individually freed. The runtime
prefix is reconstructed only during initialization or upgrade. Consequently,
CDK futures and callback state can use our allocator during a binary's lifetime.

The inspected CDK components do not install a competing global allocator or
mandatory Wasm start function. Executor spawning installs a panic hook using
ordinary allocation. Nevertheless, the complete linked artifact must pass our
transformer: it rejects unsupported start functions, globals, imports and
layouts. Transitive dependencies and compiler output remain qualification
inputs.
[Executor machinery](https://github.com/dfinity/cdk-rs/blob/bb89b46a2b6027c5a3a9ff8aa4574891a0e9901c/ic-cdk-executor/src/machinery.rs),
[our Rust transformer](../../../ver1/crates/cdk-rsx-wasm/src/lib.rs).

Keep `#[cdk_rsx::root]` as the sole owner of allocator installation and generated
init/post-upgrade exports. CDK's ordinary query/update attributes can coexist
with these. Avoid additionally generating CDK lifecycle exports with the same
names.

The then-current 14 MiB runtime allocator used linear
free-list search. Concurrent futures, Candid buffers and timer tasks
consumed that capacity. This warranted workload measurements; it was not a
requirement to replace the persistent Store.

## Endpoint ergonomics and Candid

Stock endpoint attributes support guards and custom `decode_with`/`encode_with`
functions. However, custom decoding receives a `Vec<u8>` after the CDK has
allocated and copied the entire argument payload. Preserving our preallocation
128 KiB limit therefore requires a guard that first checks
**`ic0::msg_arg_data_size()`**, or a local wrapper that performs this check before
allocation. Custom decoding can then enforce our existing decoding quotas and
type limits. Bounded reply encoding needs the corresponding integration.
[Argument allocation](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/api.rs),
[endpoint generation](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk-macros/src/export.rs).

A small application-facing macro can generate this consistently. This is
appropriate build-time machinery: developers should not repeatedly assemble
guards and codec configuration.

There is one metadata detail: CDK's custom-codec attributes alter the generated
Candid dummy signature to byte vectors. Our interface generation must continue
to describe the actual application contract rather than blindly consuming that
dummy signature.

Keep embedding `icp:public candid:service` during our build. CDK's optional
`export_candid!` currently emits a `get_candid_pointer` extractor helper; we can
omit it. No interface-discovery query needs to return.
[Candid export macro](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk-macros/src/lib.rs).

## Async execution and Store access

The CDK executor holds boxed futures, reference-counted values, task registries
and queues in ordinary Rust memory. Calls register callback environments
containing raw pointers to runtime-owned state. These allocations need to
survive suspension and subsequent messages, which our runtime allocator already
permits. They do not require stable structures.
[Executor integration contract](https://github.com/dfinity/cdk-rs/blob/bb89b46a2b6027c5a3a9ff8aa4574891a0e9901c/ic-cdk-executor/src/lib.rs),
[call implementation](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/call.rs).

Our [HostedStore](../../../ver1/crates/cdk-rsx/src/wasm.rs) owns an exclusive
lease. It must be released before `.await`; otherwise another message cannot
acquire the Store. CDK attributes do not enforce this automatically.

A proposed ergonomic boundary is synchronous root-access closures:

```rust
// Illustrative API shape; with_root is not implemented.
let request = with_root(|store, root| root.prepare(store, input))?;

let response = remote_call(request).await;

with_root(|store, root| root.complete(store, response))
```

The closures return owned transport data or identifiers. After suspension, code
reopens the root and validates the current state. Persistent borrows,
transaction guards and the HostedStore lease do not cross the suspension.

A copied resource handle inside a future is not another persistent graph root.
Durable work and ownership remain attached to the actor root. Other messages
may change or retire resources while a future waits, so resumption must resolve
current state rather than assume an old view remains valid.

No per-map storage algorithm needs to change for this integration. Any
endpoint/executor overhead and transient allocation costs should be measured
separately from collection performance.

## Upgrade safety: runtime reset and old callbacks

Two distinct issues must be handled:

1. Our upgrade initializer resets transient runtime memory, destroying old
   futures, wakers, timer registrations and callback environments.
2. Replacement code installs new function-table meanings. Even preserving those
   allocations would not establish compatibility with callback code registered
   by the previous binary.

CDK callback-trap cleanup handles failed callbacks during a binary lifetime. It
is not an upgrade drain protocol or durable-future implementation.
[Call cleanup implementation](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic-cdk/src/call.rs).

Direct `install_code(mode=upgrade)` does not promise that outstanding callbacks
have drained. The IC upgrade transition preserves call contexts; the IC's own
root implementation warns about callbacks arriving after code replacement and
uses stopping before installation where required.
[IC upgrade behavior](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/#ic-management-canister-code-upgrade),
[IC root implementation](https://github.com/dfinity/ic/blob/master/rs/nervous_system/root/src/change_canister.rs).

The integration policy proposed by this assessment was:

**stop/drain → upgrade with keep-memory → start**, or an equivalently enforced
quiescent boundary.

Stopping permits outstanding responses to finish and waits for open call
contexts to disappear. This lifecycle issue also exists for conventional Rust
CDK upgrades; retained storage does not create it. Our existing DTS tests prove
atomic root-conversion visibility, not safe handling of old async callbacks.

Timers require separate reconstruction. Their runtime registrations do not
persist across upgrades. Persist logical deadlines and schedules under our
root, then recreate transient timers after successful conversion. Never persist
`TimerId`, closures, futures or wakers as memory contracts. A small
post-initialization runtime composition point could hide this restoration behind
our root integration.
[Timer implementation and contract](https://github.com/dfinity/cdk-rs/blob/c3f3885f5f71c5ff1ab0bfd61bc929e1ad84f499/ic-cdk-timers/src/lib.rs).

## Historical implementation recommendation

Start with pinned upstream dependencies and a thin local integration layer:

1. Preserve our Store, global allocator, startup transform and root lifecycle.
2. Reuse upstream system APIs and ordinary call/executor support.
3. Generate bounded endpoint handling and synchronous root-access helpers.
4. Keep authoritative Candid metadata in the build pipeline.
5. Add deployment/drain orchestration and optional transient-runtime restoration.
6. Enforce forbidden storage/lifecycle usage through build-time project conventions.

If qualification finds an incompatible seam, patch that seam in a pinned fork
and pursue an upstream fix. A standalone executor crate already provides
integration points for authors of other runtimes, so custom endpoint generation
does not require copying its executor.

A wholesale CDK fork is possible under its Apache-2.0 license, but would
transfer maintenance of callback cleanup, system API changes, management types,
timers and macro behavior to us. The inspected memory requirements do not
justify that cost. A local facade can provide our desired developer experience
while retaining upstream implementation maintenance.

## Minimal qualification before claiming compatibility

- Build a pinned CDK wasm64 canister with our allocator and final-artifact
  transform; verify imports, layout, lifecycle exports and Candid metadata.
- Exercise calls, authentication, cycles and representative system APIs.
- Write/read both storage domains before and after an awaited inter-canister
  call; run competing ingress while suspended.
- Test callback traps, cleanup, cancellation and subsequent Store acquisition.
- Measure transient allocation reuse, concurrent calls, large bounded payloads
  and fragmentation.
- Test query and composite-query execution without persistent mutation leakage.
- Stop with calls outstanding, finish draining, perform a keep-memory root
  upgrade, and restart; also test failed-upgrade rollback.
- If timers are enabled, verify their reconstruction from persisted schedules
  after upgrade.
- Verify oversized arguments are rejected before copying and that generated
  metadata describes the actual interface.

These tests qualify composition. They do not require redesigning the memory
manager or persisting the CDK executor.
