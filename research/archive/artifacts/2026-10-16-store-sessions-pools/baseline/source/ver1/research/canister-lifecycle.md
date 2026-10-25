# Canister lifecycle and Candid host findings

Updated 16 October 2026 against `ver1`. This note describes the application host
added around the existing memory kernel; its execution evidence belongs in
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
  builds a distinct Wasm canister. Domain code remains generic over backing
  memory so its tests can also run natively.
- `crates/cdk-rsx` supplies synchronous IC system calls, bounded Candid
  argument/reply handling, controller authorization and exclusive hybrid-kernel access.
- `tests/apps` constructs test data, invokes Candid methods and checks actual
  binary upgrades in PocketIC. It is not part of deployed application behavior.

cdk-rsx now supplies the wasm64 executor, async calls and timer integration as
well as Store hosting. The earlier standalone synchronous adapter was removed.
See the [fork findings](../../research/cdk-rsx-fork.md).

## The root is an explicit attachment

The `root!` marker generates initialization that designates the actor's one
root owner and uses `Module::create` to install the default catalog attachment.
`Module::open` selects that same attachment and checks its stored memory revision,
structural schema and generation. The attachment does not depend on the Rust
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

`runtime::initialize()` initializes both hybrid backings and calls `Store::format`
only from `canister_init`. The canister then creates its current root. It rejects
an already present retained anchor or nonempty secondary image rather than overwriting it.

`runtime::reopen()` reopens `HybridMemory<RetainedMemory, StableMemory>` and calls
`Store::open`, checking both anchors.
Typed app methods use the generated `root::with` accessor, which follows this
path and binds the selected Module once. An optional domain facade wraps that
handle through a build-checked `From` conversion; it does not reopen the root. The generated `canister_post_upgrade` instead runs the
current root's install driver: reopen the current contract or convert its exact
declared predecessor before installation returns. Code-only queries such as
`build_revision` need no store binding. Neither path falls back to formatting if validation fails.
The host's `HostedStore` holds an exclusive lease for the entire binding's
lifetime. A second simultaneous safe acquisition traps, avoiding aliasing two
backends over the same retained/stable arenas and their cached logical lengths. Dropping
the binding frees transient metadata and releases the lease; durable bytes remain.

The compiled artifacts use the existing wasm64 layout and startup transform.
Stack/statics and transient allocations occupy the reserved prefix; durable
memory begins at 16 MiB. Binary startup reconstructs transient state, while a
compatible IC keep-memory upgrade preserves the durable region and checks its
anchor. This is a checked build profile, not ordinary Rust heap persistence.
The build script is [build-apps.sh](../tools/wasm-retain/build-apps.sh); the
underlying [Wasm findings](wasm64.md) cover its runtime assumptions.

These four canisters use one hybrid kernel each. Shop places inventory in
retained memory and settings in stable memory; workflow places its child module
in stable memory. Quickstart and world use the retained default. Module handles
connect resources across the two arenas. Opening always uses saved placement;
changing constructor defaults does not move existing objects. All graphs still
require keep-memory because shared descriptors remain retained. Each reopen
checks the stable anchor even for an otherwise retained-only call.

## Candid and synchronous failure handling

Each checked application `.did` is embedded at build time as
`icp:public candid:service`. The build and test harness inspect the exact Wasm
metadata and confirm the obsolete interface-query export is absent. Installed
module hashes connect these checks to the PocketIC execution. No runtime Candid
generator or application interface-discovery method is required.

The host uses Candid 0.10.38 on the pinned wasm64 toolchain, without dependency
patches. This was compiled for the actual wasm64 target; native-only compilation
would not validate its IC imports or Wasm-specific dependency paths.

[The decoder](../crates/cdk-rsx/src/lib.rs) limits the ingress envelope
to 128 KiB before allocating/copying it, and applies Candid work, skipping and
type-table quotas. The envelope allows a workflow's 64-KiB input plus framing.
Applications additionally bound individual fields, collection counts and query
pages. The host caps encoded replies at 128 KiB; the application must bound
result construction because Candid allocates its encoded buffer before that
final check. This is not a universal bound on every application's peak memory.

Controller checks use `ic0.is_controller` against the current IC caller; no
separate persisted allowlist is introduced. Every ordinary application mutation requires a
controller, while reads are public. This is an example service policy rather
than authorization inferred by the memory kernel.

Rejected domain operations trap through `runtime::checked`. The kernel already
rolls back returned transaction errors; an IC trap additionally rolls back the
entire update message, including any earlier successful transactions in that
message. Queries use read facades and do not perform durable mutation. Candid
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

The new application report is `tests/apps/report.json`. Earlier native timing,
locality matrices and low-level IC instruction samples retain their own source
manifests and measurement scope. A successful application run does not refresh
those benchmark measurements or establish a production throughput limit.
