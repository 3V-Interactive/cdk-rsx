# Takt authoring UX: IC and artifact review

Source-review lane, 27 October 2026. Base: factory
`0363af02fc721e1b8fa19994e9f7add22d0a50cc`; SDK selection:
`33f54b62b46a6693ff6e193a752e052eaa124884`.
The assigned worktree is sparse; the existing
[parity report](../../benchmarks/heavy16/bench-2026-10-27-parity.md) was read from
the main checkout. Its source, binary and benchmark qualification remain frozen.
No source edits, Cargo/compiler/build invocations, PocketIC runs, server changes
or IC pricing extrapolations were performed by this lane. This note is the only
owned modification.

## Identity changes need separate accounting

Three independent source fingerprints currently include authoring details:

| Contract | Existing inputs and consumers | Consequence of a UX-only change |
| --- | --- | --- |
| Generated `Definition::SIGNATURE` | Generator `emit.rs::definition_signature` hashes the whole recursively canonicalized JSON document, a separate ordered list of `States` keys, and serialized `RustBindings`. Engine admission stores that signature in executions and checks it on subsequent use. | Changing `$schema`, module values, type aliases, a stage mapping or resolved binding can change the saved definition identity even with identical handler/policy match arms. |
| Fourcans `GRAPH_POLICY` | Each engine's application `build.rs` hashes the raw bytes of all seven JSON documents. Root `admission.rs` includes this policy in `CATALOG.digest`; KEEP compares the result to the saved digest. | Even formatting or schema-link fixes change root admission. The existing guard must continue to reject a different source identity. |
| Application `PayloadContract::CONTRACT` | Each frozen workflow `memory/v1.rs` hashes its whole source with `semantic_source`; both progress and error contracts are dependencies of `Workflow<D,E>` memory. SDK memory derives likewise pin owner source plus explicit dependencies. | Adding an otherwise erased derive changes the payload contract and, transitively, root admission. Equal physical layouts are insufficient to claim unchanged contracts. |

These are fixed-size identity bytes, not a justification for introducing a
metadata table in saved workflow state. Do not retain old digests, add admission
exceptions or weaken source policies to make the new authoring form appear
identical. This unreleased first-version change can deliberately publish fresh
identities and be qualified as a fresh artifact. It does not establish KEEP
compatibility with an older qualified binary.

The definition fingerprint does not hash the bodies of referenced rules or
handlers. Its equality alone cannot establish equal business behavior or safe
local-work KEEP; `LOCAL_UPGRADE_SOURCE` and the root's complete interpretation
dependencies remain separate requirements.

## Precise workload comparison

The existing Heavy16 auditor pins seven complete JSON byte hashes and reports
`byte_identical_workflow_graphs`. The new authoring form may intentionally fail
that test. Updating those hashes alone would lose the proof of unchanged work;
dropping entire `Modules`, `Types` or `Progress` objects would be too broad.

Use the frozen baseline source archive and candidate source archive to produce a
separate, reproducible authoring-transition receipt:

1. Verify baseline bytes against all seven existing pinned SHA-256 values, then
   retain both baseline and candidate raw hashes. Parse strictly, rejecting
   duplicate decoded keys in either document.
2. Assert the exact reviewed replacement at each changed JSON pointer. Expected
   candidates are `$schema`, selected `Modules` values, `Types` aliases and the
   `Progress` object-to-stage-array conversion. Require the complete old/new
   value at each pointer;
   do not accept an arbitrary value just because its pointer is on a list.
3. Compare every remaining field and sequence. Preserve `Workflow` identity and
   version, `FormatVersion`, `StartAt`, all states in their original insertion
   order, state IDs, kinds, ports, edges, handler/rule/operation references,
   child/event contracts, safety, retries, waits, deadlines, storage limits and
   inspection configuration. Ordered choices and branch arrays remain ordered.
   A JSON object comparison that sorts `States` would miss numeric-ID changes.
   If operation ports move from `RustBindings.operation_ports` into explicit
   state `Input`/`Output` fields, allow only the exact additions equal to the
   archived resolved ports, including the old single-stage inference. Normalize
   only those checked additions before the full ordered-state comparison.
   This preserves state semantics, but is not state-source byte identity.
4. Check the carrier proof separately. The handwritten enum retains the same
   variants, payload declarations, explicit representations/discriminants and
   persisted fields. The derived associated types must resolve to exactly those
   original payload types, with the exhaustive carrier witness still compiled.
   Compare the normalized type meaning of a changed alias; do not merely ignore
   `Progress` because the compiler accepts some different carrier.
5. Compare the generated executable definition. Accept only identified imports,
   alias/associated-type spelling, erased witnesses, diagnostics and the exact
   signature substitutions. Handler bodies, numeric arms, task policies,
   preparation/receive paths and state destinations must retain their meaning.
   Preserve source-map changes as diagnostic evidence rather than runtime work.

The auditor can support old and new exact raw hashes while independently
enforcing the frozen business-graph projection, but its output must distinguish
raw byte identity from reviewed authoring equivalence. Keep frozen historical
audits unchanged and do not describe rewritten JSON as byte-identical.

## Runtime and layout review criteria

The proposed carrier derive emits a hidden module containing one trait per
existing variant, each with an associated `Payload`, plus trait implementations
for the existing enum. That design has no fields, values, functions, tags,
allocations or lookup table. Generated ports can retain direct enum construction
and matching. Source inspection of the eventual implementation must confirm:

- No new persistent field, enum case, representation attribute, discriminant,
  payload bound, serialization codec, saved-request field or owner is added.
- No runtime validation parser, registration map, initialization traversal,
  reflection table, per-node metadata clone or clock read is introduced.
- Type/handler/contract witnesses are never called from admission, engine turns,
  callbacks, policy selection or recovery. Their containing constants/functions
  carry no `used`, export or constructor annotation that forces runtime work.
- Proc-macro and author-check dependencies remain host/build dependencies;
  application runtime dependencies do not acquire JSON/schema/compiler tooling.
- RRT Nyxus and RRts Hylix layouts/codecs are checked independently. Identical
  Rust enum spelling is not by itself proof of identical Hylix encoded values.

Adding a derive to the source contract is expected to change semantic hashes;
adding a value to an execution or a new runtime-sized carrier is not.

## Qualification recommendation

Keep source review, compile checks, artifact equivalence and runtime measurement
as four explicit evidence scopes.

First, compile the derive, generator fixtures, all seven generated Fourcans
graphs in both engine families, RRT Chat and every changed host/caller. Include
negative cases for unknown/missing stages, extra carrier variants, wrong payloads,
invalid/repeated operation use, missing or unused bindings, unresolved declared
types/functions and participant safety. Author checks should map diagnostics to
their original JSON pointer and source file without concealing the rustc error.
Freshness checks must still cover same-size input changes with older mtimes,
including registration/binding inputs. A generator-only passing test is not an
application compile or a persistence qualification.

Then build before/after artifacts with the same physical source path, SDK pin,
pinned compiler, canonical transformation, profile, target owner and options.
Retain baseline artifacts, manifests, exact source archives and audits before
mutating the integration checkout. Record full Wasm hashes, executable sections,
generated-code diffs, Wire metadata and physical-memory certificates. Inspect
each changed identity constant and distinguish semantic contract changes from
physical layout changes.

Exact executable-section equality, modulo specifically identified fixed-length
identity-byte substitutions and non-executable metadata, is stronger evidence of
erasure than a short benchmark. Compare code bodies, function/type/import/export
structure, tables/globals/memories, initializers and data as well as the code
section: data size, placement and initialization can affect page work even when
instruction bodies match. Do not normalize arbitrary constants or broadly strip
different code to force equality. If this complete equivalence cannot be proved,
run fresh full matched Heavy16 controls/candidates for each affected engine.

Full runtime qualification retains the previous Heavy16 settings: sixteen
same-subnet canisters, thirty 600 ms arrival rounds, 1,000 roots/s, 500M turn
budget, concurrency 4,096, forty callbacks, and 1,024-item / 1,900,000-byte
batches. Compare complete finished replicated instructions including ordinary
maintenance/page charges, simulated completion and workflow/root latency, exact
completed work and grown Wasm/stable capacity. Retain all raw traces and guards.
Do not turn compiler speed, wall time, stripped-source similarity or an unchanged
SDK pin into an IC instruction/performance claim.

The existing exact-work target is 18,000 roots, 1,200 children, 594,000 steps,
202,800 attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire
items, with 1,024 sampled canonical blocks, certification and empty queues.
Native checks and Heavy16 still do not qualify unrelated archives, every cold
migration or pending-work KEEP boundary. Any such claims need their own tests.

## Implementation review status

Carrier commit `8dd68be4932356c41eeecc11f5c18b0156facc05` passes source review.
The proc-macro crate's expansion emits only traits/associated types and impls;
it leaves the input enum tokens unchanged, preserves generics and where clauses,
and has no executable values, functions or allocations. The runtime crates add
only a macro reexport. Compile fixtures are present; this lane did not run them.
Application source changes and physical-artifact qualification remain separate.

Validation commit `a8c13087f1a3761888fdf488c20f68209ce0075c` passes source review
for runtime erasure and saved-layout boundaries. Source-token indexing, Cargo
execution/diagnostics and descriptors stay in the host generator. Descriptors
bind the source, generated Rust and source map by hash; original rustc rendering
is preserved. New default/coordination checks live in a private uncalled method.
Per-method source pointers now identify originating state/policy references.
Both engines receive identical changes. No runtime owner, state field, policy
branch, timer, callback or participant operation is added.

Review found and resolved a generator issue: two stages may contain the same
payload type even though their associated-type projections have different
spellings. Reused handlers now retain one trait declaration and let Rust check
all actual typed calls, rather than rejecting projection strings. The async
remote-handler path also adds a declared-output type annotation before its
existing successor annotation. This is an ordinary move/type check with no new
effect or allocation. Positive shared-payload/reused-handler compilation and
negative mismatched remote-output compilation remain root execution gates.

Followup `320e47982e3bc6299dfaf6510c4a8ff705eae156` resolves the remaining
concrete source findings. Dispatch associated-error insertion uses the new
source-aware method map correctly. Typed `RemotePlan`, `Reply` and `DispatchPlan`
bindings enforce declared request/output/action types before existing matching,
encoding and successor mapping. A typed endpoint alone did not constrain the
separately encoded arguments of a module-valued request planner; type spellings
used only to request scoped trait signatures could disappear for ordinary
module functions. The fixes add only ordinary type annotations/local bindings,
with no runtime parser, state, effect or allocation path. `Call.Reply` also
receives its own source pointer. Both engines have identical changes. Native
compiler and final-artifact checks remain separate from this source pass.

Registration commit `5d9d674a63e39c16226977bf874ffa8702b6a78d` passes source
review. Resolution and scaffolding stay in the host generator. Registration
retains compiler-tracked `include_str!` content, resolves exact Rust module
bindings and leaves emission to the same generator. Tests compare complete
generated code/maps for manual and conventional bindings. Batch graph/binding/
name checks precede output replacement. Create-only scaffolding preserves every
existing source file and leaves a memory-version authoring TODO; it invents no
schema, field, participant contract or migration. Both engines' new modules
match. This lane did not execute those tests.

The integrated app rewrite, root-added runtime include macro and final artifact
results remain separate root-owned gates. Integration must attach source
descriptors to every supported author-check build path: these commits alone do
not change the old low-level `build()` helper. The removed old-format independent
definition-fingerprint vector should be replaced with a new-shape vector if that
framing guard is retained. The supplied graph comparison procedure must be
applied to the actual integrated rewrite, rather than assumed from lane scope.

One scope limit is deliberate: an import witness for `Types.Operations` checks
path resolution/accessibility without instantiating its possibly generic type
family. Concrete supplied `Ops` still must implement generated `Bindings`.
An import alone does not prove that the declared path occupies the type
namespace or equals that concrete `Ops`; do not claim otherwise. The previous
Chat JSON names `O.Operations` although its operations module has no such item,
so the strengthened resolution check requires an explicit authoring fix there.
