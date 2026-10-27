# Type-derived workflow payload metadata

Prototype source base: Newstack `0363af02`. The SDK and neighboring Motoko
repositories are read-only. This lane adds authoring metadata and compiler
fixtures; the integration owner runs builds, compiler tests and IC qualification.

## Authoring and generated interface

The actual frozen memory module remains authoritative:

```rust
#[repr(C, u8)]
#[derive(cdk_rsx_takt::Progress /* plus existing storage derives */)]
pub enum Progress {
    Request(Request) = 0,
    Branch(Branch) = 1,
    Reply(Reply) = 2,
}
```

The derive emits only the following kind of Rust items, beside that enum:

```rust
#[doc(hidden)]
#[allow(non_snake_case)]
pub mod __takt_Progress {
    pub trait Request { type Payload; }
    pub trait Branch { type Payload; }
    pub trait Reply { type Payload; }
}
impl __takt_Progress::Request for Progress { type Payload = Request; }
impl __takt_Progress::Branch for Progress { type Payload = Branch; }
impl __takt_Progress::Reply for Progress { type Payload = Reply; }
```

JSON can therefore list names only:

```json
"Progress": ["Request", "Branch", "Reply"]
```

For `Types.Data = "M.Progress"`, the generator selects a stage payload as
`<Progress as M::__takt_Progress::Request>::Payload`. The selected actual enum
module owns `__takt_<EnumName>`. A facade that reexports only `Progress` does not
also create the helper module; bind `Types.Data` directly to the defining frozen
module. A normal path reexport of the whole version module preserves the helper.
Different enum names receive different helper modules. Raw Rust enum names
produce the ordinary unescaped helper name, while stage traits preserve the
variant's original identifier.

The shared proc-macro crate lives at `rrt/crates/cdk-rsx-takt-derive` and both
runtime crates reexport its `Progress` derive. It emits no path to either runtime
and requires no storage-engine trait. RRts uses the same derive through its
existing `cdk_rsx_takt` dependency alias.

## Compiler responsibilities

The derive rejects non-enums, empty enums, unit variants, tuple variants with
zero or multiple fields, and named-field variants with a diagnostic on the
declaration. Rustc selects active conditional variants before deriving; the
derive does not inspect source files or interpret configuration itself.

Each metadata impl copies the enum's ordinary impl generics and where clause.
Its associated type is the exact variant field type. This supports associated
types, lifetimes and const generics without generic type aliases that fail when
a payload uses only some carrier parameters. Two stages may carry the same
payload type; their traits remain distinct and use exact Rust names rather than
hashes or a registry.

The generator retains its exhaustive match over the JSON stage list. An unknown
stage fails member resolution; a missing JSON stage fails exhaustive matching;
a handler or adapter using the wrong payload fails ordinary Rust type checking.
The derive does not generate ports or graph wiring. Generated ports keep their
existing variant constructor and read-only projection, and JSON remains the
source of the graph.

Operations need graph-owned `Input` and `Output` stage tags, checked against the
operation's Rust associated types. Removing `RustBindings.operation_ports` and
migrating active JSON belongs to the integration/generator lanes. No object-mode
compatibility reader or duplicate handwritten port set is retained.

## Representation and cost

The derive does not change the enum tokens, discriminants, representation,
fields, codecs, stored requests, admission or execution behavior. It emits no
values, functions, allocations, runtime tables or metadata persistence. Traits
and associated-type impls are compile-time items; the existing generated code
continues to operate directly on enum variants. Their monomorphization requires
no new runtime operation. This is a source argument, not measured Wasm size or
instruction evidence.

Current payload contracts hash the complete frozen memory source file. Adding a
derive changes that interpretation digest even with identical layout and
behavior. Integration must record the resulting source identities and obtain
fresh artifact qualification; this prototype makes no upgrade-compatibility or
performance claim. There is no legacy format, schema conversion or memory
upgrade in this change.

## Fixtures and validation ownership

The derive crate's `tests/compiler.rs` exercises concrete enums, explicit
discriminants, repeated payload types, rustc-selected conditional variants,
generic carriers and raw identifiers. Failure fixtures cover unsupported
declarations, absent stages, wrong payloads and an omitted exhaustive-match arm.

No Cargo commands ran in this lane because the integration owner exclusively
owns builds and targets. Run `cargo test -p cdk-rsx-takt-derive` from RRT with the
pinned compiler; initial trybuild stderr normalization belongs to that owner.
Runtime reexports and the generated graph paths also need the integration's
RRT/RRts compile and behavior checks. Locks are updated only by that owner.

## Additional authoring regressions

The derive's `private_owner.rs` pass fixture gives the carrier and its payload
the same `pub(in crate::owner)` visibility, then selects the associated payload
from the owning module. This checks that metadata generation does not require
owners to make their records public.

The generator's handwritten `reused-domain.rs` and graph `reused.takt.json`
exercise one `ops.run` handler used by two local nodes. The first maps
`Request -> Result`, the second maps `Result -> Request`, and a final node
accepts `Request`. The implementation has the first use's concrete signature:
`run(&self, &Context, &u64) -> Known<ResultType, u32>`.

`reused_carrier.rs` sets the independently owned `ResultType` to `u64` and
checks both generated calls and the successful terminal carrier. Distinct stage
names therefore have equal Rust payload types. `reused_carrier_mismatch.rs`
sets only `ResultType` to `u32`; both graph edges still connect matching tags,
but the second actual typed call must reject its argument and result. This
guards against either rejecting equal projection types by their printed names
or accepting unequal reused handler payloads without a compiler check.

These additions contain source inputs and UI fixtures only. The integration
owner generates `reused.rs` and its source map through the normal CLI, registers
the compiler cases and records actual outcomes. This lane did not handwrite
generated Rust or run Cargo.

The separate `reused-remote.takt.json` graph reuses one `ops.send` handler with
`Request` inputs. Its first node declares `Request` output and its second declares
`Result` output, while both successors accept `Request`. The positive fixture
uses equal `u64` payloads and polls the second handler's owned future through its
generated bridge. The negative fixture changes only `ResultType` to `u32`.
Handler input/output and successor inputs remain `u64`, so compilation must
specifically reject the second node's declared output. This covers the emitted
output annotation rather than relying on a failing handler argument or final
constructor. The integration owner generates `reused-remote.rs` and its map,
registers both UI fixtures and records the compiler results.
