# Actor-root installation implemented in Rust

Current implementation note. The initial actor driver was implemented on
15 October 2026 and has since adopted the SDK root attribute and journal-free
Store scopes. Current authoring and qualification are authoritative in
[convention](../docs/convention.md), the [whitepaper](../docs/ver1/design/kernel.md) and
[verification](../docs/ver1/docs/verification.md). This note joins the
[Motoko investigation](motoko-actor-upgrades.md),
[IC installation findings](ic-atomic-upgrade-execution.md) and
[root authoring model](root-as-actor-body.md).

## The application boundary

`root/mod.rs` places `#[cdk_rsx::root(...)]` on `pub mod memory;`, selecting
`memory::current` and optional typed constructor arguments. The macro generates
IC initialization, pre-upgrade and post-upgrade exports, allocator integration
and scoped access. Root V1 uses `actor_memory!(Memory)`; V2 names
its exact predecessor and ordinary typed converter. Child modules keep their
own `memory/vN.rs` types and converters. Fresh V2 calls V2's constructor directly.

The driver accepts only a kernel marked as this actor's single-root owner.
It rejects raw multi-root kernels and independent owner writes, including after
reopening. Folder/type names do not locate persisted objects. The root's fixed
attachment and saved typed handles do.

## Lifetime bookkeeping

The catalog is a protected owner-root anchor. It is created before the initializer,
so every application resource born under the owner has automatic disposal intent.
Saved handles count references; unattached births and final unpins are candidates
at command commit. Moving/reinserting a handle within a command preserves it.
Shared children survive while referenced. Physical reclamation follows counted
edges and needs no application decoder. Updates amortize eight work units;
installation drains the queue before returning. No entire-heap/root scan occurs
on ordinary method entry. Idle garbage may wait physically for later work.

The native Rust heap is transient; persistent resource ownership is acyclic.
Logical recursive/cyclic data use NodeStore-owned nodes and nonretaining IDs.
This does not add a general tracing garbage collector to Rust. Raw unrooted
kernel APIs and custom StoreWrite/Codec implementations are trusted lower-level
facilities, not an adversarial isolation boundary.

## Atomic installation over bounded internal steps

The driver loops the existing migration engine with eight copy items / 64 KiB
logical encoding work per internal step. Target births and engine aliases are
pinned by the migration job until publication/cleanup, including raw encoded
continuations. Reclamation runs in sixteen-unit scopes. These scopes finalize
ownership and access; they are not independent IC commits or local transactions.
Store has no undo journal or savepoint. The hook returns only after activation
and old-graph cleanup. Errors trap the whole installation; the IC restores the
application state of both arenas and the old binary. A native returned error
after earlier writes cannot supply that outer guarantee.

IC deterministic time slicing suspends synchronous Wasm execution. It does not
require an application continuation or async executor. The current implementation
retains task frames and alias metadata for the bounded conversion engine; it
does not duplicate IC rollback with a local journal.
Finite whole-install instruction/memory limits and source-plus-target space still
apply. Checkpoint abort/restart behavior is source research, not exercised by
the actor qualification fixture. The [driver](../../../ver1/crates/cdk-rsx-store/src/module/actor.rs)
defines the current step budgets and installation path.

Both placements require `wasm_memory_persistence = keep`: stable payloads still
depend on retained roots and allocator metadata. The SDK's generated pre-upgrade
hook rejects outstanding physical callbacks or executor work. After successful
conversion, startup-bound services and optional runtime registrations are rebuilt;
ordinary Rust futures and timers are not persistent memory contracts.

## Build-time contracts

Root binding compares explicit revision, compact `SCHEMA` and recursive
`OBJECT_CONTRACT`, including the compiled object representation.
Contract digests are domain-separated SHA-256 evaluated as a Rust
constant through [sha2-const-stable](https://docs.rs/sha2-const-stable/0.1.0/sha2_const_stable/).
Derives include full field/variant names, ordinals/tags, bounds, reference depth
and child contracts. Typed collections propagate their selected representation;
ModuleRef propagates
child revision. Catalogs use 104-byte headers; migration jobs save both expected
contracts. No graph traversal or hashing happens when checking saved identities.

Opaque custom codec declarations remain trusted; fixed collection layouts remain
represented by their declared internal schema constants. A digest cannot prove
that encoding, reference visitors or conversion semantics are truthful. Compact
per-object/alias checks remain u64. The stronger root gate is not a claim that
every object lookup became a cryptographic check.

## Evidence

The actor fixture converts a retained map and stable Cell and omits an obsolete
stable Blob. It burns over 4.1B instructions inside item conversion after an
internal batch commits. The PocketIC16 run observed three execution rounds:
a queued update waited and then executed V2, while a query during the pause saw
the old snapshot. A deliberate late trap restored both complete backing images
byte-for-byte and the old executable. Fresh V2, repeated V2, failed-upgrade retry
and wrong-source rejection also passed. Four ordinary app canisters separately
exercise the generated root exports. Current artifacts, counters, limitations
and reproducible commands are in [verification](../docs/ver1/docs/verification.md).
