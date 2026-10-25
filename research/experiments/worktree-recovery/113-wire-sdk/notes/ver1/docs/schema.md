# Persistent contracts in ver1

The implemented frontend is `#[derive(Persistent)]`. It generates ordinary Rust
implementations of `Codec` and `Record` for named-field structs and enums with
automatic name-derived identities. Schema derivation itself needs no compiler
fork or Wasm transformation. The separate retained-memory host does transform
Wasm startup to preserve its durable arena; that does not change the codec
contract described here.

The full application module/type graph is compiled into the canister. There is
no runtime schema registry or plugin discovery. Generated identities, field
order, structural bounds and fixed collection layout rules are build-time
contracts. A release may compile exactly V1 → V2 with every child contract and
converter already known. Opening confirms the expected saved root version/phase;
current module and collection accesses still compare their saved kind/schema/
version headers with compiled constants and check the resource/allocation used. Runtime checks of value lengths, stale handles or changing
reference relationships concern data unavailable to the compiler.

```rust
use cdk_rsx_store::Persistent;
use cdk_rsx_store::codec::BoundedString;

#[derive(Persistent)]
pub struct Listing {
    pub price: u64,
    pub title: BoundedString<120>,
}
```

Ordinary records need no family or version annotation. `Persistent` describes
their structure; a separate `MemoryContract` declares the revision of a complete
memory boundary. Fields and variants need no attributes. The derive computes their IDs from the
normalized Rust name (without a raw identifier's `r#` prefix) during compilation:
start at zero and, for each UTF-8 byte, compute `id = id * 223 + byte` modulo
2^32. The algorithm is frozen; it does not use Rust's randomized hash tables.

The compiler checks that all generated IDs within a record or enum are distinct.
A collision reports both names and fails the build. It never silently chooses a
new ID or shifts other IDs to resolve a collision. Numeric overrides are not part
of this fresh format. The hash itself is not collision-free; accepted schemas
have no ambiguous field/variant IDs because the build checks them.

Source declaration order is irrelevant. Field and variant names are persistent
identities, so renaming one changes the schema. Changing a field's canonical
codec changes its record's value fingerprint. A changed stored representation
requires an explicit migration at the module boundary. Provided bounded codecs include their
bounds in their schema; custom codecs must change `SCHEMA` when their encoding
contract or bound changes. A handwritten codec's own `SCHEMA` remains a trusted
declaration; graph contracts include its declared `MAX_SIZE` and structural child representations. The root's
`OBJECT_CONTRACT` also identifies its selected object representation. Neither
mechanism proves handwritten declarations truthful. Moving or renaming
the Rust type itself preserves its codec when its members remain unchanged.
The enclosing memory revision does not enter that codec fingerprint. Freeze
published contracts; this development format has no compatibility adapter for earlier manually numbered experiments.

`Codec::CONTRACT` is a 32-byte, domain-separated SHA-256 identity of the
canonical value encoding, computed during compilation from a finite descriptor
graph. Recursive type edges become structural backreferences rather than an
infinite expansion of associated constants. `OBJECT_CONTRACT` separately identifies
the selected persistent object representation: ABI version, width, alignment,
field offsets and recursive representation contracts where applicable. A
collection contract identifies the representation it actually stores: Map's
canonical key/value encodings, Cell's object representation, and the sequence
engine's private layout and selected value representation. `ModuleRef` includes
its child's revision and object contract. Object admission's compact schema is
derived from `OBJECT_CONTRACT` alone. A canonical-only custom codec change that
preserves the declared object representation need not change an object-backed
child or Cell handle's identity; canonical stores such as Map still include that
canonical change. Root catalog binding separately checks the root's `SCHEMA`.

Concrete derived records anchor the graph; nominal identities recognize an active
ancestor but do not enter the digest. Descriptor pointers join immutable static
data during constant evaluation and are never persisted. Matching recursive
graph shapes keep their identities when Rust types are renamed or moved.
Equivalent unfoldings with different graph shapes, such as some self-recursive
and mutually recursive declarations, are not guaranteed equal identities.
This is conservative rejection, not permission to reinterpret a different graph.
Each contract or reference-depth traversal permits at most 256 active descriptor
edges and 16,384 descriptor visits; exceeding either bound fails compilation.
The visit budget includes compile-time cache-eligibility scans, not only distinct
types. These static limits are
separate from runtime ownership-publication budgets.

The 104-byte root catalog saves `OBJECT_CONTRACT` beside compact `SCHEMA` and
explicit revision. Binding compares compiled constants with saved bytes; no
runtime schema hashing or graph scan occurs. A layout change is therefore not
silently accepted merely because canonical `encode` bytes stayed the same.
These are strong digests, not mathematical collision freedom or proof of
handwritten codec correctness. Custom codecs, raw resource IDs and fixed library
layouts remain trusted declarations. Custom composites must propagate the child
contracts of the representations they use. `Codec::GRAPH` and `REFERENCE_GRAPH`
are implementation hooks for trusted codec authors; ordinary applications use
the derives without graph annotations. Canonical record framing and migration
alias checks retain compact `u64 SCHEMA`; Cell's saved value schema also incorporates
its object representation identity.

These graph-based identities replace the earlier unreleased prototype's
identities, including schemas embedded in canonical bytes. Existing prototype
images are not compatible, even where physical collection geometry is unchanged.
There is no legacy reader or kernel-format migration for this development change.
Explicit application V1-to-V2 examples still compile both source and target using
the current identity scheme.

## Versioned source ownership

Declare persisted child types in their module's `memory/vN.rs`, alongside that
version's constructor. The application root has its own `root/mod.rs` and
`root/memory/{mod.rs,v1.rs,v2.rs}` when a second representation exists. A memory
`mod.rs` selects the whole current namespace, for example `pub use v2 as current`.
Ordinary code imports it as `Mem`; this compile-time alias adds no runtime lookup.
Derive the boundary revision on the complete memory record in each version file:

```rust,ignore
// inventory/memory/v1.rs
#[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
pub(in crate::inventory) struct Memory {
    pub(in crate::inventory) listings: cdk_rsx_collections::map::Map<u64, Listing>,
}
```

Export an opaque `MemoryHandle` with an owner-private `ModuleRef<Memory>` field
for parent attachments; keep the state and its collections inside Inventory.
The complete [memory convention](../../convention.md#declare-an-opaque-child-memory)
shows the wrapper and constructor.

The `MemoryContract` derive implements `MemoryContract::VERSION`. It reads
only the final Rust module component, `v1` here, during constant evaluation. It
must appear directly in a `vN` module, where N is a positive `u32` without leading
zeroes. It does not inspect a source filename or assign a path-based identity.
The complete boundary is concrete; generic `Persistent` records may be its fields.
The derive eagerly evaluates its revision, recursive contract and codec validation,
even for an unused type. Low-level generated/test contracts outside this convention
can implement the `MemoryContract` trait directly. The revision is stored and checked on attached roots;
ordinary inline records remain structurally encoded. `ModuleRef<R>` stores a
version-checked child record and incorporates `R::VERSION` and the child's object
representation graph into its handle codec. Child memory boundaries need no catalog entry.

Source paths and Rust type names do not enter codec or catalog identity.
For advanced resumable hosts, upgrade-plan identity separately includes selected
type/converter expression tokens and source-file contents. Normal actor installs
need no application-authored plan identity.

A frozen parent imports exact child versions, never a child's current alias.
V2 imports its exact V1 source to implement conversion and may reuse unchanged
frozen types. Child V2 owns its typed value conversion. Root V2 composes those
converters through `UpgradeContext` and declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. The generated hook completes
traversal, activation and cleanup within installation. Conversion functions remain
deterministic and bounded, and their behavior is distinct from codec identity.

Two records with equal field names and equal recursive value/object contracts
have matching structural representations, even if they are different nominal
Rust types or belong to different memory versions. Rust still requires explicit construction/conversion between
those types. The library deliberately provides no hidden nominal family identity.

An unchanged structure can acquire different meaning, such as an integer changing
units. Advance the complete memory revision and supply a typed converter even
when `Source::SCHEMA == Target::SCHEMA`. Attached-root migration requires a
strictly greater target revision and validates both revisions, both structural
fingerprints and the plan. An inline child's revision alone does not change its parent's codec, while a
`ModuleRef` includes that revision. Frozen parents pin exact child versions;
a semantic child change must also advance the containing root revision and run
the composed conversion in either representation.
This responsibility is not automatically inferred from field paths.

Structural compatibility also does not establish equal ordering. A `Map` key's
`Ord` implementation is part of the index's interpretation. Reordering fields in
a Rust key with derived `Ord` can change ordering while the canonical codec
remains identical. Changing ordering requires a new memory revision and index
rebuild through an explicit migration; do not reopen the old tree under the new
comparison behavior. Application semantics may change while encodings remain
equal; trusted custom codecs must still change their declared schema when byte interpretation changes.

Deriving a schema or declaring a memory revision does not register an instance.
The `#[cdk_rsx::root]` marker generates the actor's one protected attachment. Raw stores
may separately use explicit named roots; actor mode rejects them. Child memories
need no catalog names. Business calls borrow startup-bound services through
`root::read` or `root::with`; generated upgrade hooks run the compiled conversion.
A public Wire type is independent of
these persistent types. Updating the current alias never rewrites stored bytes:
opening a saved V1 root as V2
fails until the explicit upgrade activates. See
[memory conventions](memory-conventions.md) and
[the shop root contract](../canisters/shop/src/root/memory/v2.rs).

## Encoding and validation

All integers are explicitly little endian. The canonical derived record format,
used by `encode`/`decode`, is:

| Part | Representation |
| --- | --- |
| Schema fingerprint | `u64`, 8 bytes |
| Field count | `u32`, 4 bytes |
| Each field, in ascending generated-ID order | generated ID `u32`, byte length `u32`, encoded bytes |

For generated graph-backed codecs, the fingerprint is the first eight bytes of
the SHA-256 value contract, interpreted little endian. The graph includes the
structural encoding domain, generated IDs, complete normalized member names,
bounds and child representations. It excludes Rust type names, module paths and
the record's own `MemoryContract::VERSION`. Substituting a name that collides in
the 32-bit ID alone does not preserve the structural contract. The deterministic
fingerprint is reproducible across processes and builds. It is a compact compatibility identifier, not a
cryptographic integrity check or proof that collisions cannot occur. Schema
introspection exposes the fingerprint and sorted field/variant contracts; a
boundary revision is available separately through `MemoryContract::VERSION`.
Production tooling must also review frozen schema manifests and semantic revision
changes; structural equality does not prove equal application meaning.
The derive currently expects the dependency name `cdk_rsx_store`; renamed Cargo
dependencies need an `extern crate renamed_dependency as cdk_rsx_store` alias.

Decoding requires the exact fingerprint, expected field count, canonical order,
known unique tags and bounded field lengths. It rejects missing required fields,
unknown fields, duplicate tags, trailing bytes and truncation. Optional values use
an explicit `Option<T>` field; a missing field does not silently become `None`.
This strict persisted-memory format is separate from an additive network protocol.

`Codec::MAX_SIZE` is an upper bound. Compile-time validation checks the static
framing domain and collection constraints. Each concrete `MemoryContract` derive
eagerly validates its own complete boundary, including an unused child type;
module handles validate their own fixed representation without recursively
re-entering the child boundary's `VALIDATE`. Constructors and collection APIs
also force their concrete contracts. Invalid Map key/value bounds or fixed
array declarations therefore fail compilation rather than waiting for a canister
call. All record fields must themselves implement `Codec`; schema bounds include
nested codecs. The provided bounded strings count
UTF-8 bytes and validate UTF-8 during decode. Bounded bytes and strings serialize
their contents, never the native `Vec` or `String` object representation.

Available building blocks are unsigned and signed fixed-width integers, booleans,
unit, fixed arrays of `FixedCodec` elements, `Option`, tuples of one to four fields,
`BoundedBytes<N>`, `BoundedString<N>`, `BoundedVec<T, N>`, `BoundedNat<N>`,
`BoundedInt<N>`, `ResourceId` and collection handles. Arrays
store contiguous fixed encodings; options use a one-byte discriminator; tuple
elements have individual `u32` length prefixes. Generic derived records include
their concrete field codec schemas in their fingerprint.

Native pointers, references, `usize`, `String`, `Vec`, closures and trait objects
have no blanket codec. Rust rejects them when checking the derived implementation.
Transient application values can still use ordinary Rust types; convert bounded
data at the persistence boundary. `BoundedVec` uses a count and per-element
length prefixes, visits references recursively and enforces its element count.
Large collections belong behind persistent handles rather than in one inline
vector. `BoundedNat<N>`/`BoundedInt<N>` admit at most N magnitude bytes, with
canonical shortest little-endian encoding and a unique signed zero; N=32 gives
a 256-bit magnitude. They provide checked addition/subtraction and machine-value
conversion, not an unbounded Motoko integer replacement.

The canister SDK `cdk-rsx` enables Store's `principal` feature, so a persisted
`cdk_rsx::Principal` works with ordinary canister dependencies. Store remains
independent: a standalone Store-only crate opts in with
`cdk-rsx-store = { path = ".../cdk-rsx-store", features = ["principal"] }`.
The codec uses the ecosystem's actual `ic_principal::Principal`: a fixed 30-byte
encoding containing its length and 29 zero-padded bytes. Decode checks
length/padding and preserves upstream equality/ordering. No Principal wrapper
or handwritten codec is needed. The isolated
[feature regression](../tools/check-authoring.py) checks both dependency paths.

Principal declares a 30-byte `OBJECT_SIZE`, so generated getters/setters can
project it directly beside variable fields. Object-backed sequences also use
30-byte slots. Its canonical encoding remains unchanged. `FIXED_SIZE` stays
unadvertised: selecting that optional capability would also change ordered-key
profiles, whose broader performance screens rejected the tested fanout changes.
Direct Principal Map and Hash profiles therefore keep their existing representation.
Composed object capabilities still propagate through records, arrays and options.
This is an
object-layout change for records and sequences containing Principal; compiled
object contracts detect it, with no reader for earlier prototype layouts.

Enums derive variant IDs by the same build-time name algorithm. Each variant is a unit or
has one payload implementing `Codec`; a payload may be another derived struct or
a bounded tuple. For named variant fields, declare a tagged payload struct.

```rust
#[derive(cdk_rsx_store::Persistent)]
enum Phase {
    Ready,
    Failed(cdk_rsx_store::codec::BoundedString<256>),
}
```

An enum encoding contains its `u64` fingerprint, a dense zero-based `u32` wire
ordinal, `u32` payload length and the payload bytes. Variants are assigned ordinals
in ascending logical-ID order during code generation. Introspection exposes the
name-derived logical ID in `VariantSchema::tag`; this is not the wire ordinal.
The exact schema is checked before the ordinal is interpreted. Unit variants have
zero payload bytes. Unknown ordinals and nonempty unit payloads are errors.
Variant declaration order does not affect the schema; names, payload schemas and
unit/payload distinction do. Adding a variant can change ordinals and changes the
persisted schema, requiring the same explicit
migration decision as adding a record field. This is deliberately not wire-protocol
compatibility machinery.

Concrete modules support recursive owned types, including a folder with
`children: Map<u64, MemoryHandle>` whose opaque handle wraps `ModuleRef<Folder>`.
Mutually recursive concrete modules use the same ordinary derives and handles.
Generic fields may participate through a concrete anchor; arbitrary recursive
generic declarations without such an anchor are not a supported authoring pattern.
No schema registry, handwritten type IDs or extra application wrapper is required.

Type recursion does not authorize resource cycles. Allocated folders and their
collections form an acyclic graph beneath the actor root. Saved aliases retain
shared children; moving a subtree within one write scope preserves it, and final
detachment retires descendants unless other saved attachments remain. Recursive
types cannot prove a finite ownership depth, so publication uses the bounded
dynamic checks described below.
The standalone [recursive Folder contract](../tests/fixtures/recursive-folders/src/folder/memory/v1.rs),
[module operations](../tests/fixtures/recursive-folders/src/folder/mod.rs) and
[V2 conversion](../tests/fixtures/recursive-folders/src/folder/memory/v2.rs)
show this pattern with subtree moves, detachment and shared documents. Their
executed qualification is recorded separately in [verification](verification.md).

[NodeStore and NodeId](nodes.md) remain useful for a different lifetime model:
logical node IDs do not retain their targets, links may be cyclic, and the store
owns all nodes until explicit removal or store retirement. This does not introduce
cyclic resource ownership or a native-heap garbage collector.
`rebuild_nodes`/`rebuild_nodes_with` preserve the store namespace during typed
conversion; `NodeId::rebind` changes a link's phantom type while preserving that
logical identity.

## Compiled object layouts

`Codec::OBJECT_SIZE: Option<usize>`, `OBJECT_PREFIX_SIZE`, `OBJECT_MAX_SIZE`,
`OBJECT_ALIGN` and `OBJECT_CONTRACT` declare an explicit persistent object ABI
separate from canonical `FIXED_SIZE`, `MAX_SIZE` and `CONTRACT`.
`encode_object` writes an exact fixed-size byte slice;
`encode_object_variable` writes variable object bytes, and `decode_object` reads
either representation. The default fixed object representation uses a codec's
existing fixed encoding; derives and built-in composite types supply layouts
where their object and canonical encodings differ. This is not Rust's native
ABI, and changing it requires a corresponding object-contract change.

A fixed record has no per-field tag/length framing. Fields follow the same
canonical generated-ID order, with compile-time offsets and alignments of 1, 2,
4 or 8 bytes. Complete writes zero padding; readers do not treat padding as
application state. Fixed options and enums use a four-byte discriminator and an
aligned reserved payload. Small `BoundedString<N>` and `BoundedBytes<N>` with
`N <= 256` reserve `4 + N` bytes: a little-endian `u32` length and byte capacity.
They still validate length and UTF-8 where applicable. The reserve size is a
physical-layout policy, included in the representation identity.

Every field must have an object width for a record to be fixed. ABI 2 represents
a mixed record with a fixed prefix containing its fixed fields and offset/length
descriptors, followed by packed canonical variable-field tails in the same
allocation. A larger bounded string/byte value or variable vector therefore
does not prevent narrow access to neighboring fixed fields. Variable tails use
their actual encoded lengths rather than reserving `MAX_SIZE`. Their getters
and setters still decode/repack the whole object, and growth can replace the
allocation while preserving its resource identity. Use Blob or collection
handles when large values need independent identity or mutation.

Cell and module records use object encodings when available. Small sequence slots
use them up to the sequence's 64-byte inline threshold; other sequence values
retain canonical encodings. Map key/value bytes remain canonical. These are
current storage choices, not compatibility readers. Hash singleton pairs use
object encodings when fixed key/value widths total at most sixteen bytes and
both reference depths are known zero, including ordinary derived records.
Promoted collision chains retain that same object representation. Eligible Hash
contracts include the object schemas and full recursive object contracts; other
profiles keep canonical entries. Radix also uses fixed object values through
sixteen bytes with known zero references, including their object contract in
its collection identity; other values remain canonical. Hashing still follows
`StableHash`'s declared projection, independently of entry storage. Hash and Bloom
contracts also include the canonical key graph because the
default hash consumes canonical bytes, even when Hash stores object slots.
Bloom retains no key references, so that schema dependency does not increase
its ownership reference depth. Build checks validate layout bounds/alignment
and force a memory boundary's object contract.
Runtime still checks the installed representation and input-dependent values.

`MemoryContract` generates field getters and `set_<field>(value)` methods with
the original field's visibility. Getters require `Access`; setters require
`MutAccess`. A fixed-field getter admits the saved object, then exposes only the
selected range, including fields in a mixed prefix. Retained reads lend the
range; cold stable reads of fixed objects may fuse the allocation header and a
bounded prefix ending at that field into a private copy. Warm and far-field
reads stay narrow. A fixed-field setter writes its slot and the resource revision.
Reference-bearing fields additionally compare their old/new reference
multiplicities, retaining new edges before publication and releasing removed
edges afterward; other fields' attachments remain counted. Variable-field
access uses the complete object. Full-record `get`/`edit` remain available.
`binding::MemoryField` lets a collection getter return its own scoped view
rather than an unscoped mutable handle.

## References and custom structures

`visit_references` exposes durable resource edges to the storage layer. Derives
recursively visit their fields in canonical order. `ResourceId` visits itself;
collection handles delegate to their resource identity. This records references,
not native pointers. Physical `BlockId` addresses intentionally have no public
codec: they belong inside the implementation of a collection, with its allocation
and reclamation rules.

`Codec::REFERENCE_DEPTH` is an optional compile-time acyclicity contract computed
through a separate reference graph. Scalars have depth zero; derived records take
the maximum of their members; typed resource handles add a level to their
contents. Recursive ownership paths return `None`; acyclic described paths retain
their finite rank. Ranked constructors persist the depth.
Publishing a reference checks actual descriptor depths locally and requires a
strict decrease from ranked sources. Recursive owned types, opaque `ResourceId`
fields and custom codecs can have unknown depth and use the exact reverse-ancestry fallback. That fallback runs
only for unranked-to-unranked edges that lack a direct safe proof, with a limit of
1,024 distinct visited resources, including the source, and 4,096 reverse edges
per publication; exhaustion rejects the
mutation. A custom codec
must never claim a finite depth inconsistent with its visited references.

An R-tree or another custom structure can implement `Codec` for its typed durable
handle, call the common allocation API for nodes and define its own explicit node
layout. It need not encode every node as a derived tagged record. A custom codec
must preserve deterministic bytes, truthful bounds, exact decode validation,
reference visitation and schema changes whenever interpretation changes. Custom
codec code is trusted implementation code; the derive cannot prove these properties.

Use `codec::to_bytes(value)` to stage and bound-check an owned encoding before
writing, `codec::EncodedBytes::from_value(value)` for owned collection workspaces
with inline encodings up to 32 bytes, or `codec::with_encoded(value, callback)`
to consume staged bytes without
requiring ownership. The latter uses stack storage for codecs declaring a fixed
representation of at most 128 bytes, and a bounded owned buffer otherwise.
The low-level `encode` method may append before returning an error. Persistent
mutation must never depend on partially encoded output. Derived encoders append
directly into one output buffer, backpatch field lengths and restore its original
length on failure. They avoid one temporary allocation per scalar or nested field.
Custom codecs must honor the append-only rule and must not modify existing output.

## Performance boundary

IDs, canonical order, schema fingerprints and enum ordinals are generated or
constant-evaluated during the build. Encoding and decoding do not hash names,
search strings or sort fields. Record decoding compares generated integer
constants in a known order; enum dispatch uses dense integer ordinals. Compared
with manual numbering, record framing and enum header sizes are unchanged.
There is no promised speed for every workload: payload copying, bounded record
encoding and backing-memory access still have their own costs.

Generated object offsets remove record framing scans for fixed fields, including
mixed records. Stable projection copies the selected range or the bounded cold
prefix described above; retained projection lends the selected range. Fixed-field
setters avoid whole-record encoding and account for their own changed edges.
Variable-field access retains whole-object costs. Collection nodes can use
private layouts and the common memory
interface without representing every node as an application record. Final-artifact
IC measurements are required to establish the effect on complete workloads;
byte counts and source-level simplicity alone do not establish instruction speed.

Tests freeze a byte fixture, exercise generic nested reference visitation, reject
all fixture truncations and corrupted tags/counts/lengths, check bounds and verify
that reordering preserves bytes while renaming changes the schema. Tests include
two names with the same 32-bit ID in separately compiled singleton schemas;
their schema fingerprints differ and cross-decoding fails. Rustdoc compile-fail
examples reject native strings, pointers, platform-sized integers and colliding
generated IDs. Macro tests check raw identifiers, dense enum wire ordinals,
absence of runtime name hashing, obsolete-attribute rejection and unsupported
shapes. Separate memory-contract checks cover inferred revisions and structural
equality across distinct Rust names, paths and memory revisions. See the
[design rationale](../research/structural-schemas.md).
