# Canister lifecycle and Candid host findings

This note describes the current cdk-rsx host and distinguishes it from the earlier
native application runner. The authoring authority is
[convention.md](../../convention.md); executed qualification belongs in
[verification](../docs/verification.md).

## A Rust module is not an IC canister

The earlier native `shop::run()` formatted `VecMemory`, performed domain calls and
returned a report. It exercised storage code but supplied no IC entrypoint,
installation hook, Candid boundary or persisted canister lifecycle. The current
examples separate these responsibilities:

- Each `canisters/{quickstart,shop,workflow,world}` directory is a self-contained
  crate owning its domain operations, selectors, memory contracts and tests.
  `src/lib.rs` exports query/update methods; `root/mod.rs` marks the root and
  generates its lifecycle hooks. Each crate
  builds a distinct wasm64 canister. Native tests exercise the same domain code
  through Store access capabilities.
- `crates/cdk-rsx` supplies synchronous IC system calls, bounded Wire
  argument/reply handling, controller authorization and exclusive hybrid-kernel access.
- `tests/apps` constructs test data, invokes Wire methods and checks actual
  binary upgrades in PocketIC. It is not part of deployed application behavior.

cdk-rsx now supplies the wasm64 executor, async calls and timer integration as
well as Store hosting. The earlier standalone synchronous adapter was removed.
See the [fork findings](../../research/cdk-rsx-fork.md).

## The root is an explicit attachment

The `#[cdk_rsx::root]` marker on `pub mod memory;` generates initialization that designates the actor's one
root owner and uses `Module::create` to install the default catalog attachment.
`Module::open` selects that same attachment and checks its stored memory revision,
structural schema, object contract and generation. The attachment does not depend on the Rust
name `Root`, the `root/` source directory, a canister's name or fields such as a
shop name. Applications supply the current version's constructor to the marker.

Nested module memory is stored in the attached root, inline or through typed
handles. Those child resources have allocated identities. They are not found by
reconstructing a parent-field path or assigning strings to every module instance.
One root can hold repeated children without registration or ordering dependence.

The distinction matters during upgrades: a new build must open the saved root,
not invoke its constructor to recreate its children. Even an unchanged schema
still needs an actual persisted root to open. A missing attachment is an error.

## Install, message and upgrade boundaries

The generated `canister_init` initializes both hybrid backings and calls `Store::format`.
The canister then creates its current root. It rejects
an already present retained anchor or nonempty secondary image rather than overwriting it.

On a cold acquisition, the [SDK host](../crates/cdk-rsx/src/wasm.rs) reopens
`HybridMemory<RetainedMemory, StableMemory>` and calls `Store::open`, checking both
anchors. Between scopes it retains the Store and bounded metadata-location caches
in thread-local state. `HostedStore` holds an exclusive lease; dropping it returns
the Store to that cache and releases the lease. A simultaneous acquisition traps.
Cold-open validation never falls back to formatting on failure.

The [root macro](../crates/cdk-rsx-macros/src/root.rs) installs one Actor and builds
its service bindings once after initialization or conversion. Updates use
`root::with` and queries use immutable `root::read`; these lend scoped views of
those existing bindings. They do not rebuild services or reopen the root catalog
on every call. Views and guards cannot cross `await`.

Generated `canister_pre_upgrade` checks that storage access has ended and SDK
callbacks and executor work have drained. Generated `canister_post_upgrade`
opens the current contract or converts its exact declared predecessor before
installation returns, then rebuilds bindings and invokes optional runtime
restoration. Applications do not supply competing lifecycle hooks. Code-only
queries such as `build_revision` need no Store access.

The compiled artifacts use the checked shared-page wasm64 profile. Stack/statics
occupy 2 MiB; one common control page starts there, and the known bootstrap page
remains protected at 16 MiB. Runtime and retained Store claim disjoint 64 KiB runs
from the same pool, with no fixed capacity split. Binary startup checks format 3
and saved bounds before resetting stack/statics; runtime recovery validates
compact ownership and reclaims only old runtime runs. New decoded upgrade input
remains live across Store reopen. Async work must still be quiescent before
upgrade; ordinary Rust heap objects are not persistent state. Current actual
qualification is recorded in [verification](../docs/verification.md).

These four canisters use one hybrid kernel each. Shop places inventory in
retained memory and settings in stable memory; workflow places its child module
in stable memory. Quickstart and world use the retained default. Module handles
connect resources across the two arenas. Opening always uses saved placement;
changing constructor defaults does not move existing objects. All graphs still
require `KEEP` main-memory persistence because shared descriptors remain retained.
A cold Store open checks the stable anchor even for a retained-only graph; this
does not imply a stable-anchor read on every warm call.

## Candid and synchronous failure handling

Native descriptors generated from the typed endpoints supply each application
`.did`, which is embedded at build time as
`icp:public candid:service`. The build and test harness inspect the exact Wasm
metadata and confirm the obsolete interface-query export is absent. Installed
module hashes connect these checks to the PocketIC execution. No runtime Candid
generator or application interface-discovery method is required.

The host uses the [workspace-pinned Candid dependency](../Cargo.lock) on the pinned
wasm64 toolchain. It is compiled for the actual wasm64 target; native-only compilation
would not validate its IC imports or Wasm-specific dependency paths.

[The host](../crates/cdk-rsx/src/wasm.rs) and
[Candid boundary helpers](../crates/cdk-rsx/src/memory.rs) follow upstream CDK
message handling. The IC admits requests and enforces reply sizes according to
execution context and subnet topology. RSX adds no smaller byte envelope, total
decoding quota or type-table-count cap. Its default decoder retains upstream's
10,000-unit quota for skipped wire data. The earlier 128-KiB policy was removed
when the Reactor port exposed its mismatch with normal IC batches.
Applications still bound individual fields, work, collection counts and result
construction. These application limits are separate from transport limits;
Candid serialization itself does not bound application peak memory.

Controller checks use `ic0.is_controller` against the current IC caller; no
separate persisted allowlist is introduced. Every ordinary application mutation requires a
controller, while reads are public. This is an example service policy rather
than authorization inferred by the memory kernel.

Store write scopes own access and lifetime finalization; they are not local
transactions and maintain no undo journal. Persistent mutation failures abort
execution. The SDK's checked root access traps on returned errors, and the IC
rolls back the entire execution, including earlier write scopes. Native tests
must supply their own snapshot/restore boundary. Ordinary business rejections
should be validated before mutation. Queries use immutable views. Candid
response types describe public snapshots separately from the persistent codecs.

## Binary retention and schema conversion are separate tests

The application build script produces a normal binary and a `revision-two`
binary for each canister. Their `build_revision` query returns different code
markers. Quickstart, workflow and world retain their root contracts and qualify
same-schema retention and reopening. Shop installs V1 data and exercises its
actual root/inventory V1-to-V2 conversion inside the generated upgrade hook,
including adopted stable settings and newly created stable pricing. Its first
business query after installation sees V2; repeated V2 installation preserves it.

The separate IC qualification canister additionally tests time-sliced actor
conversion, late-trap rollback, resumable low-level conversions across binary
replacement, equal-schema semantic revisions and obsolete-resource cleanup.
Those probes stay outside the four applications' ordinary Candid APIs.

The application report is `tests/apps/report.json`. Earlier native timing,
locality matrices and low-level IC instruction samples retain their own source
manifests and measurement scope. A successful application run does not refresh
those benchmark measurements or establish a production throughput limit.
