# Takt JSON generator: source contract and Rust implementation

Source inspected read-only: `/srv/shared/code/takt` at
`b7d4291088472309775676a0e7ffaa1da9ce421d`. Its `convention.md`, `guide.md`,
generator, schema and tests define format 1. This is not Amazon States Language.

The generator owns structural/graph validation, typed adapters, connections,
inspection callbacks and source maps. The application owns its complete frozen
`memory/v1.rs` carrier. Takt owns scheduling, durability, recovery and migration;
Reactor owns shared turns, timers and transport. Generated code does not duplicate
these mechanisms.

Version-owned workflow records and enums derive `Persistent, Native`. Persistent
supplies their bounded codec/signature; Native lowers values into an explicit
retained slot for Takt's owning native Cells, including options, enum tags and
out-of-line byte/vector handles. The generator never creates or owns that
schema. JSON, transport Candid and stage ownership remain unchanged. Definition's
associated type bounds reject a carrier missing the required Native contract at
build time; no runtime codec fallback is selected.

## Compilation boundary

The native Cargo build dependency and CLI embed the original schema unchanged.
Strict parsing rejects duplicate decoded keys, comments, trailing commas and
extra documents. Semantic checks cover declared destinations, reachability,
branch isolation, termination, inspector edge bounds, symbol ownership and memory
ownership. The captured source corpus contains 69 validation cases and all 22
registered workflow documents, with source paths and hashes.

Supplementary `RustBindings` map the source's module aliases to Rust module paths.
The original Motoko import strings remain in JSON; they are not Rust source
expressions. Dotted symbols become direct paths or concrete Operations methods.
No runtime string registry, generic JSON payload, serialized function pointer or
unchecked cast is introduced.

Generated `Workflow<Ops>` implements `Definition`. Its `Bindings` trait uses
concrete payloads and GAT adapter types, allowing Operations to contain scoped
RSX service views. `ports::*` refer to the owner's enum. An exhaustive match proves
the exact carrier; concrete assignments prove success, choice, catch, wait,
branch/merge and terminal connections. Equal payload types can move between
stage variants without introducing extra visits. The JSON order supplies compact
node IDs; definition upgrades must explicitly account for changed order.

Prebuilt operations with several possible carrier stages require supplementary
`operation_ports` input/output tag names. These bind existing tags and are checked
by rustc, not looked up at runtime. This is the Rust counterpart of Motoko's
structural inference of an operation object's concrete ports.

## Implemented recipes

All eleven source node kinds emit Rust: Remote, Local, Read, Transform, Choice,
Wait, AwaitEvent, Parallel, Succeed, Fail and ScheduleWorkflow.

- Local/Read/Transform accept ordinary handlers or typed prebuilt operations.
  Local Rechain Dispatch recipes preserve synchronous dispatch/result commitment;
  Done/Reject preflight paths do not dispatch. Storage failures trap the message,
  while typed application rejection remains a workflow result.
- Remote accepts prebuilt operations, saved-request Call recipes and an owned
  asynchronous Handler. Native Call endpoints include a compile-time method-kind
  assertion. Reactor Call endpoints preserve invariant request/reply types and
  freeze reader version, caller, expiry and priority. Engine retries reuse the
  exact saved request bytes.
- A JSON async Handler receives owned context/input and returns a static future
  of a typed Reply. Generated code maps the carrier and invokes the engine's
  reply sink. The existing CDK driver polls outside the Store scope; scoped views
  cannot escape. The lower-level Definition API also supports early reply with
  later awaits while the physical lease stays occupied. No second executor is
  introduced.
- ScheduleWorkflow uses the shared typed coordinator and engine-issued next
  event address. `client::CLIENT` and generated `receive` preserve source wire
  input, full transport authorization, topic projection and optional wire-to-memory
  mapping. The coordinator registers the subscription before child admission.
  Hosts do not maintain extra child queues or launch caches.
- AwaitEvent generates both early producer authentication and typed event
  decoding. Waiting and not-yet-entered visits use the same expected producer.

Named/default policies, ordered retry overrides, deadlines, exhaustion, Catch,
custom pure size estimators and tracing configuration all emit typed bindings.
Unknown/Timeout match source retry rules; Capacity does not. Catch handles only
known application errors. A participant contract is a module constant, validated
at compile time; a prebuilt Remote adapter's required `SAFETY` constant must agree.
This does not prove a remote participant actually implements its stated contract.

Typed `nodes::*` descriptors, policy identity and declared branch membership/index
hooks support the separate migration planner. Policy identity hashes the relevant
JSON declarations; it is not a hash of arbitrary referenced Rust function bodies.
The engine also compares actual task policy and applies explicit migration rules.

## Inspection and remaining boundaries

Generated `Profile<Ops>` implements the shared inspector contract separately
from executable `Workflow<Ops>`. Module-level callbacks need no provider: queries
use `generated::profile()`. Optional query dependencies implement an independent
`InspectionBindings` trait. This allows an immutable Store access capability
without constructing business Operations that require mutation access.

The profile exports exact function-free state/edge descriptors, including policy,
branch returns and remote execution metadata. It supplies typed authorization,
redaction, status, error summaries and archive policy to the shared engine router.
The profile distinguishes an absent archive authorizer from an explicit denial;
the contract permits CurrentOwner fallback only when the callback is absent.
Rich historical visits and revision archive storage remain engine work, not
semantics supplied merely by exporting their wire DTOs. Opaque prebuilt transport preparation
is never executed to discover metadata. Fourcans delegates all per-workflow
inspection to this router; its host keeps only the seven-workflow aggregate and
Catalog routing. Profile ID/version constants keep ordinary status and execution
pages from constructing graph metadata. Full inspector execution evidence remains
separately listed below.

Each generated definition embeds a build-time SHA256 fingerprint of canonical
source JSON, the ordered state names that assign node IDs, and Rust target bindings.
Whitespace and ordinary property ordering do not alter it; node order, graph/policy
and target carrier bindings do. Recovery and migration compare the saved digest;
there is no runtime graph hashing. This protects declared definition structure,
not arbitrary changes inside a referenced Rust callback implementation.

Arbitrary source state names, including Unicode, remain exact graph identities.
Generated migration accessors use a readable unique Rust identifier where possible
and `n<index>` otherwise. The fallback namespace is reserved to avoid collisions;
source authors do not have to rename graph states for the Rust target.

Target-specific restrictions remain explicit: prebuilt adapters are injected as
`ops.method`, participant contracts are module constants, and nested Ops member
paths require an explicit method. These preserve static typing; unsupported target
bindings fail generation instead of losing semantics. Runtime widths are bounded
by the Rust engine (u32 definition IDs and u64 timestamps/counters).

## Application qualification

The seven heavy `examples/reactor/fourcans` JSON graphs are copied unchanged.
Each workflow owns frozen payloads, rules and concrete Operations. Native tests
execute their generated graphs and verify original effect counts, twelve-branch
fanout, relay hops, even-job maintenance priority, child event linkage and original
Nat/Int wire types. Ledger tests independently compare Rust canonical bytes/hashes
with freshly generated Motoko blocks. Real transport, timers and throughput still
need the shared PocketIC integration; native graph execution is not that evidence.

The generator fixtures compile control, prebuilt, Call, Dispatch, policy,
coordination and async Handler recipes against the actual engine. They are
regenerated byte-for-byte from JSON. Compiler-negative probes reject incompatible
carriers/edges and asynchronous Store-scope escapes. Passing format validation
alone is never presented as executing all source applications or recovery paths.

## Qualification inventory

This table describes evidence from this lane, rather than inferring execution from
accepted JSON or emitted source. Logs live under ignored `rrt/tmp/`.

| Surface | Evidence obtained | Boundary still separate |
|---|---|---|
| Format/schema/semantic validation | 69 original source validation cases; all 22 registered original documents accepted; strict malformed/duplicate JSON tests | Acceptance does not execute the documents or their participants |
| Typed control/carrier generation | Three native fixture tests exercise transformations, choices, catch, waits, events, branch returns and merges across distinct tags | Complete source compiler suite is not a one-for-one port |
| Remote operations and policy | Four native tests cover prepared request/preflight handling, authoritative vs unknown replies, policies, estimators and inspection callbacks | Real callback failure/recovery belongs to engine and IC tests |
| Call/Dispatch/prebuilt adapters | Four native tests compile and execute typed native/Reactor Call preparation, synchronous Dispatch and Read/Transform/Local adapters | Native Call construction is not an actual IC inter-canister invocation |
| Child coordination generation | Two native tests compile generated client/receiver and check declared event address/producer mapping | Durable child transport qualification belongs to shared coordinator/IC lane |
| Owned async Handler | Three native tests compile/poll generated futures, preserve outcome certainty and drop the source scope before polling | Existing CDK driver must also be qualified on real Wasm |
| Compile-time rejection | One positive fixture and four negative fixtures: wider carrier, incompatible edge, async scope escape, participant safety mismatch; ordinary trybuild rerun passes | These are specific proofs, not a general effect/purity checker |
| Original seeded grammar | Four unchanged source-generated JSON programs, 162 states and 13 jobs; two native tests compare source arithmetic oracle counts/results and exact regeneration/source maps | Controlled participant responses; no real wire, scheduler, Store recovery or IC timing |
| Original heavy seven workflows | Unchanged JSON with actual Rust payloads/rules/Operations; three workflow tests verify golden effect counts, maintenance audit and Nat/Int scheduled wire | Full host transport/throughput and source inspection tests require PocketIC |
| Heavy host plus ledger | Full host compiles; six native tests pass, including three separately owned ledger tests and independent Motoko canonical bytes/hashes | Passing native tests is not a throughput comparison |
| Inspection profiles and graph export | Three native graph tests cover descriptors, source branch/return ordering and reproducibility; profile test checks independent query bindings; full heavy host compiles and six native tests pass | Rich historical visits, instruction scopes and revision archives remain engine work; full source IC inspection tests remain pending |
| Build-time fingerprint and state names | Fingerprint test verifies whitespace/property-order invariance and graph/node-order/binding changes; generated Unicode/reserved/colliding state-name fixture compiles | Referenced Rust callback bodies are not hashed |
| IC qualification | No IC execution result is claimed by this generator lane | Use the integration lane's artifact-specific reports for successful runs |

The other accepted financial, account and historical migration documents are not
counted as executed examples here. Their concrete participants, frozen schemas,
authorizers, recovery and inspection tests must be ported and executed separately.

Qualification after the native-retained conversion: `cargo test --manifest-path rrt/Cargo.toml -p
cdk-rsx-takt-generator --tests` passed **29 test functions**, including the ordinary
(no snapshot overwrite) compiler suite with one positive and four intended negative
probes. Log: `rrt/tmp/native-generator-tests.log`. These runs include the native
carrier derives, SHA fingerprint, query profiles and arbitrary-state-name changes;
they do not establish IC timing or the pending archive/trace features.

The native-retained integration adds `Native` derives to those same frozen
application carriers and generator fixtures. No JSON graph, generated port,
participant request or workflow policy changed. The earlier six-test full-host
qualification (`rrt/tmp/rechain-codec-tests.log`) predates the native conversion;
the current native-retained full-host rerun now also passes all **six tests**
(`rrt/tmp/native-fourcans-tests.log`). It includes the seven unchanged graph effect
counts, scheduled Nat wire schema, ledger replay/cleanup, and independent Motoko
canonical bytes/hashes. The build took 4m37s after the graph-domain/compositional
contract fix. The canonical native-retained Wasm also passes artifact validation:
5,915,412 bytes, SHA-256
`a8bf76d79aa0394b04b51fce9d721e3caf5eb89f7ddfd57a968b83d7e8f5768b`.
Its 289-input source guard passes (`tmp/fourcans-native-retained/source-receipt.json`),
including the documented benchmark-only const-evaluation allowance. Actual IC
correctness and throughput remain separate qualification gates.
