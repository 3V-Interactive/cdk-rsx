# Generator lane notes

- No SDK changes made in this lane. Native generator and build scripts use the
  pinned Rust compiler; runtime payloads must use Store-owned memory contracts.
- Motoko imports and structural record subtyping do not translate literally to
  Rust nominal types. Keep wire, actor and memory ownership separate, with typed
  boundary conversions when the Rust records differ. Target module aliases are
  provided separately from the format-1 graph.
- Upstream Takt has no LICENSE file or package license statement in the inspected
  commit. Provenance is recorded; publishing copied schema/fixtures needs the
  upstream license clarified. This does not block work in the shared prototype.

## Friction discovered while compiling real generated code

- Generic Takt memory needed generic `MemoryContract` / `Bindings` support. The
  coordinating SDK lane added it; this lane does not carry handwritten codec or
  persistence substitutes.
- SDK graph identity had to distinguish generic instantiations. During the shared
  edit, adding `Codec: 'static` exposed missing bounds in Collections' retained
  and NodeId trait roots. Reported to the SDK owner; the owner corrected them.
  Builds that raced those source edits are not qualification evidence.
- Persistent derive currently requires an enum case to be unit or have one typed
  payload. Reactor's interim named-field variant failed compilation and was
  reported to its owner. Wrapping a case in a Persistent record preserves the
  codec contract; do not handwrite an alternate serialized state as a workaround.
- Generic Rust operation providers cannot infer associated Input/Output equalities
  from arbitrary downstream functions. Supplementary compile-time operation port
  tags are needed when a source prebuilt operation has a multi-stage carrier.
  The generated trait checks them; they are not persisted or consulted at runtime.

### Heavy benchmark port boundaries

The seven original `examples/reactor/fourcans` JSON documents were copied without
editing their workflows. Each Rust workflow owns its complete frozen `memory/v1`
payloads. Numeric counters/timestamps have explicit u64 bounds; peers continue
using the original Candid Nat/Int forms. The scheduled child Request delegates
Candid to a frozen wire representation and checks numeric and collection bounds
when decoding. Prepared request storage moved out of application payloads into
the Takt task, so newly admitted child wire requests cannot import a prepared
operation. This change removes duplicate persistent transport plumbing.

Workflow Operations borrow a Services interface implemented by the host's scoped
view. It exposes only typed dispatch, immutable transport context, peer admission
and a shared coordinator. It does not expose business reducer memory. Each
RemoteOperation declares the actual source participant safety; the generator
rejects stronger or inconsistent safety at compilation.

The original benchmark attaches optional per-participant `Performance.Metrics`
to remote replies. The current Rust core Reply does not carry that optional
measurement annotation. Functional replies preserve the same wire shape, but
measurement aggregation needs the benchmark host/telemetry layer; it must not be
claimed as source-equivalent telemetry until wired and tested.

The heavy host delegates inspection to the shared engine inspector, with independent
generated query profiles rather than executable Operations. Its original Catalog
and seven-workflow envelope remain host composition. The integrated full host passes six native tests. The generator profile/graph
tests also pass; full historical visits, instruction scopes and revision archive
storage remain a separate engine task. Exporting the full request/response schema
is not a claim that those histories already exist.

A seven-workflow composite Persistent handle triggered rustc's "constant
evaluation is taking a long time" warning while compiling nested generic codec
graph metadata. It compiled and native tests passed; reported to the SDK owner as
a build-time developer-experience issue, not measured runtime overhead.

Rust checks callback signatures, memory privacy and scope lifetimes, but has no
built-in effect system equivalent to the source's Muck conventions. Validating a
JSON Capabilities declaration does not prove that an arbitrary Rust Read/Transform
handler or size estimator is pure. A provider already holding MutAccess could
perform a write in such a callback. The ported examples keep pure rules separate
and expose reducer mutation only through dispatch. A future authoring lint or
capability-specific binding design could enforce more; no purity proof is claimed.

### Additional source-derived grammar evidence

Four exact programs from the source's seeded generation grammar (seeds 1–4,
23/42/57/40 states) compile as Rust. Thirteen jobs match the source JavaScript
arithmetic oracle for result totals, local commit counts, remote retry attempts
and waits. The fixture executes generated definitions and owned futures with a
controlled participant response. It does not exercise a real remote wire,
Store recovery, timers or IC scheduling; those remain integration evidence.
Generated bytes are reproduced from JSON and every node has source-map coverage.

Compiler diagnostics currently point to generated Rust in Cargo OUT_DIR. The
sibling `.rs.map.json` maps every generated line to its JSON pointer, but the
build pipeline does not yet rewrite rustc diagnostics through that map. Schema
and semantic validation already report JSON pointers directly. This is a tooling
UX gap, not absence of Rust type checking.

## Native-retained integration

Workflow carriers now derive `Persistent, Native`; the existing `Definition`
associated-type bounds enforce both at compilation. The generator still owns no
memory schema. Fourcans uses native constructors without a storage-placement
feature; its original seven JSON graphs and wire DTOs remain unchanged. The
29-test generator suite passes against the converted engine, including the
unchanged positive and compiler-negative fixtures. All six current native
Fourcans tests also pass after graph-domain/compositional-contract fixes. The
release descriptor then exposed another expensive foreign generic contract
instantiation in Takt memory decoding. Only this benchmark crate allows the
compiler's long-const-evaluation lint so the requested artifact can finish; all
hashing and contract/bounds checks still execute, with no runtime change. Its
source receipt records the workaround. The general SDK authoring/build-cost
issue remains open; see `contract-consteval-build-cost.md` for exact evidence.

During native migration conversion, a pre-existing validation omission was
found: completed parallel branch application errors were copied without checking
the destination error-size bound. Terminal and carried-task errors already had
that check. The conversion now validates the completed branch too, before any
persistent allocation. A dedicated integration regression rejects a tightened
bound, compares Store allocation statistics and resumes the original workflow.
The regression passes in the final 39-test native Takt run. Its allocation
baseline first drains unrelated retirement left by admission/branch completion,
then compares all Store allocation statistics around the rejected preflight.
Actual-artifact upgrade qualification remains separate.
