# Structural schemas, memory revisions and root attachments

The selected design removes per-type `#[persistent(family = "...", version = N)]`
annotations. Ordinary records and enums use plain `#[derive(Persistent)]`.
Each complete memory boundary declares its revision once, and the kernel attaches
the actor at a fixed default root. This is the current development format; it
adds no reader for earlier experimental family-bearing schemas or catalogs.
For current authoring and representation details, see
[convention.md](../../convention.md) and [schema.md](../docs/schema.md).

## Separate contracts

| Contract | Source of identity | Purpose |
| --- | --- | --- |
| Canonical encoded shape | `Codec::SCHEMA` and recursive `CONTRACT`, derived from encoding domain, normalized member names/IDs and nested codecs | Interpret canonical bytes and declared resource edges |
| Stored object layout | `OBJECT_CONTRACT`, its compact `object::schema<T>()` projection and compiled size/alignment/field offsets | Interpret fixed slots and mixed object records independently of canonical framing |
| Memory revision | `MemoryContract::VERSION`, inferred by `#[derive(MemoryContract)]` in `vN` | Require an explicit transition when the complete memory contract changes, including meaning |
| Root attachment | Fixed default or explicit label in one namespace per kernel | Find the existing root independently of its Rust type or revision |

A resource below the root retains its allocated `ResourceId` with kernel namespace,
descriptor slot and serial. It is not identified by the route used to reach it.
The same child can occur in several maps or be moved to another field without
changing that allocated identity. Field paths cannot serve as stable object IDs
when aliases and repeated instances exist.

## Authoring a memory version

```rust,ignore
// shop/memory/v1.rs
use cdk_rsx_store::{MemoryContract, Persistent};
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_collections::map::Map;

#[derive(Persistent)]
pub struct Listing {
    pub name: BoundedString<64>,
    pub amount: u64,
}

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub listings: Map<u64, Listing>,
}
```

The `MemoryContract` derive implements the trait, adding `VERSION = 1` to the boundary
record. `Listing` needs neither a family nor a revision. Children may declare their
own complete memory boundaries without registering catalog roots. Constructors
return ordinary records and collection handles through their parent's write scope.

The derive reads only the final Rust module component using `module_path!`
during constant evaluation. It must appear directly in a canonical `vN` module,
where N is a positive `u32` with no leading zeroes. It does not inspect the source
filename, hash a path or perform runtime discovery. A file convention becomes a
checked compiler constant because `memory/mod.rs` declares `pub mod v1` or `v2`.
The complete derived boundary is concrete and eagerly validates its recursive
contract and codec bounds. Generated or isolated test contracts may implement
the `MemoryContract` trait directly.

`memory/mod.rs` selects a complete namespace with `pub use v2 as current`. Frozen
parents import exact child versions, never a changing current alias. Merely
changing that alias does not convert stored bytes or publish a target root.

## Structural compatibility and its deliberate limits

The derive hashes normalized member names, generated IDs and contained codec
schemas in canonical order. A record/enum encoding domain distinguishes the
kind of representation. Complete normalized names contribute to the fingerprint;
a coincidental match of the 32-bit member ID alone does not preserve the schema.
The existing 64-bit fingerprint remains a compact compatibility identifier rather
than an exact or cryptographic schema registry. Collision checks reject ambiguous
member IDs within one record or enum at compilation.

Rust type names, full module paths and memory revisions are excluded. Two distinct
Rust structs with identical fields/codecs have equal structural schemas and
compatible bytes, even across memory versions. Rust's nominal type system still
requires explicit construction/conversion between those structs. There is no
optional nominal-family layer in this implementation.

Consequently, duplicating an unchanged small helper type in a later frozen version
does not by itself force its containing map or cell to change codec. Reusing an
exact previous-version type remains useful for clear ownership and avoiding
duplication. Altering a field name, codec, bound or variant changes shape and can
propagate through parent records and typed collection handles. A representation
change requires an explicit root upgrade; its affected collections must be rebuilt
when their element codec changes.

An equal shape can have different application meaning. A V2 integer may represent
a different unit, or a flag may receive a different interpretation. The author
must advance the complete memory revision and write the semantic converter even
when source and target schemas are equal. An inline child revision is not silently stored in its enclosing record.
The hybrid module layer adds `ModuleRef<R>`, whose codec explicitly incorporates
`R::VERSION` and whose access validates the child revision. With either
representation, a same-shape child change requires its parent to pin the successor
and explicitly advance the containing actor root revision. The parent converter calls the child converter. Automatic discovery
of semantic change is not provided.

Ordering is another contract outside the byte schema. Reordering fields of a map
key with derived `Ord` can change its comparison behavior while canonical field
encoding remains unchanged. The old index must be rebuilt under the new ordering
through a versioned migration. Trusted custom codecs must also revise their schema
when byte interpretation changes; application-level meaning changes can instead
be expressed by the surrounding memory revision and converter. A fingerprint
cannot certify behavior that implementation code fails to declare.

## Root discovery and upgrade checks

Current root binding compares the explicit revision, compact canonical `SCHEMA`
and recursive compile-time SHA-256 `OBJECT_CONTRACT`. The object digest includes
the compiled representation and child object contracts and is stored in the
104-byte catalog. Typed object resources separately check `OBJECT_SCHEMA`.
Canonical `CONTRACT` remains relevant to canonical collection payloads. These
are compiled declarations, not heap hashes or runtime schema discovery; custom
codecs and internal layouts remain trusted declarations. See the
[object layout implementation](../crates/cdk-rsx-store/src/codec/object.rs).


`Module::create` installs the kernel's default root once. Another default create
returns `AlreadyExists`, even for a different Rust type; it never silently creates
a second root based on type identity. `Module::<Memory>::open` finds that same
attachment and requires the stored structural schema, object contract and memory
revision to match. This permits a renamed or relocated Rust root with unchanged shape and
revision to reopen the same state.

Explicit `create_named` / `open_named` attachments remain available for hosts that
need separate owners. Their case-sensitive UTF-8 labels are bounded to 256 bytes;
the empty label denotes the default. Labels are global within the kernel, not
scoped to a Rust type. The catalog uses a framed hash as an index and compares the
exact saved label at binding time. Hash collisions fail rather than alias state.
Child memory instances do not consume labels or catalog entries.

Both low-level migrations and typed `UpgradePlan` require a strictly increasing
target memory revision, including equal-schema semantic transitions. The durable
job records source/target schemas and revisions plus the exact plan identity;
reopening and executing validate these independently. Publication advances the
catalog generation, making old bindings stale even when both root codecs match.
Atomic application and resumable declaration replay retain the execution rollback,
freeze, abort, adoption and cleanup contracts described in
[upgrade authoring](upgrade-authoring.md).

The build-time `upgrade_plan!` fingerprint is intentionally a different identity.
It covers selected type/converter expression tokens and ordered source-file bytes,
plus optional revision input. A source move or type rename can require token or
content edits and change that digest even while the storage shape and attachment
remain stable. Paths locate source dependencies but are not themselves hashed.
An unfinished job still needs the same conversion behavior and identity when
resumed; codec compatibility does not waive that requirement.

## Cost and qualification boundary

Member IDs, canonical ordering, structural fingerprints and the memory revision
are computed at compilation. Ordinary encoding/decoding does not hash field names
or traverse a path from the root. Root attachment checks revision and contracts
against its fixed 104-byte catalog; ordinary bound service calls do not rediscover
the root or rescan attachment labels.
Removing per-record nominal/version metadata does not introduce a runtime schema
registry or require a general garbage collector.

This change simplifies authoring and separates contracts; it is not a claim that
all workloads become faster. Existing collection algorithms, explicit retirement,
cross-owner isolation and IC startup obligations remain in force. The hybrid
profile now unifies retained/stable placement beneath one kernel namespace.
Historical performance artifacts describe their recorded sources. Structural
compatibility, semantic-only upgrades, catalog label isolation and stale bindings
need correctness qualification independently of throughput measurements. Executed
checks are recorded in [verification](../docs/verification.md).

Implementation: [codec and memory contract](../crates/cdk-rsx-store/src/codec.rs),
[derive](../crates/cdk-rsx-store-derive/src/lib.rs),
[root catalog](../crates/cdk-rsx-store/src/module.rs),
[migration engine](../crates/cdk-rsx-store/src/module/migration.rs),
[shop contracts](../canisters/shop/src/root/memory/v2.rs).
