# cdk-rsx

An Internet Computer SDK for wasm64 with one typed retained persistence engine.
This unreleased source fork keeps the CDK call, executor and timer machinery,
with bounded Wire endpoints and checked KEEP upgrades.

Each persistent owner defines its complete data in `memory/vN.rs`; `memory/mod.rs`
selects the current version. Ordinary data uses the native containers from
`cdk-rsx-collections`. The allocator and recursively checked `RetainedData`
boundary live in `cdk-rsx-memory`. Opaque module ownership, scoped access and
explicit owner conversion live in `cdk-rsx-store`.

Mark the root memory module in `root/mod.rs`:

```rust,ignore
#[cdk_rsx::root(
    init = install,
    restore = reopen,
    check = drained,
    shutdown = clear,
    arguments = (),
)]
pub mod memory;
```

The root supplies these four functions. Installation initializes a `Store`,
creates its typed root and binds transient services. Restoration opens the
admitted source root, converts it when explicitly declared, and binds the new
services. The check rejects pending work and live physical callbacks; shutdown
clears the application's declared transient root inventory. The SDK then tears
down its timer/executor allocations and publishes a clean handoff only after
all default-allocator blocks and registered roots are gone.

A canonical build runs the application's allocation-free closed catalog hook
before reopening any retained allocator or module pointer. The catalog covers
the actual private container layouts, compiler/standard-library qualification,
allocator and module policies, and every admitted source/target module version.
An equal outer record size or a source hash alone cannot admit an upgrade.
Publish the target catalog only after successful conversion and service binding.
Use the ordinary root examples rather than writing raw lifecycle exports.

Services bind once to an opaque `ModuleRef`. Each endpoint lends them one root
scope through a borrowed view; synchronous nested calls reuse that frame.
Queries receive read access, updates receive a `Scope`. Only data has a mutable
projection; child attachments remain private and use checked attach/take methods.
No view or borrow guard may cross `await`. Services and SDK futures are transient;
persistent values must not contain service references, code pointers or vtables.

```rust,ignore
#[cdk_rsx::query]
fn get(player: u64) -> Option<u32> {
    root::read(|app| app.scores().get(player))
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.scores().put(player, score));
}
```

Typed endpoint macros own decoding, replies and Wasm exports. They validate
signatures natively while compiling endpoint bodies for IC; test domain methods
natively and endpoints through actual Wasm/PocketIC. DTOs use Serde and
`cdk_rsx::wire::WireType`; their declaration order is their Wire contract.
Candid is confined to separate adapters for fixed external protocols.

The SDK owns the Wasm global transient allocator. Applications must not declare
another global allocator. Retained containers select `Retained` explicitly, so
moving or reallocating a native container keeps its allocation domain. Transient
owning statics must appear in one explicit teardown inventory; zero default
allocations alone cannot prove that all retained `Rc` aliases were dropped.
Whole-application draining is currently required for upgrades. Arbitrary
forgotten owning statics and strong cycles are not collected automatically.

The engine implements retained native memory and checked typed KEEP conversion.
Stable collection, archive and fleet APIs are unfinished; no superseded encoded
Store implementation is kept as an alternative. Persistent failures trap and the
IC rolls back the execution. Validate ordinary business rejection before writes.

Build a checked artifact with the canonical builder:

```sh
python3 ver1/tools/build-app.py \
  --manifest-path ver1/canisters/quickstart/Cargo.toml \
  --out-dir /tmp/quickstart-artifact --offline --locked
```

The crate declares `crate-type = ["cdylib", "rlib"]` and exports `pub mod root`.
The builder uses the pinned wasm64 profile, the typed-root startup guard, and
native `root::wire_interface()` metadata, then checks the final artifact against
the compiled method inventory. Caller-selected `CARGO_HOME`, `CARGO_TARGET_DIR`
and `TMPDIR` remain in effect. See [building](../../BUILDING.md),
[the quickstart](../../canisters/quickstart/README.md),
[the nested shop](../../canisters/shop/README.md) and [provenance](UPSTREAM.md).
