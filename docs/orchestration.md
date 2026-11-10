# Reactor, Rechain and Takt

Reactor, Rechain and Takt are separate crates in the
[CDK workspace](../cdk-rsx/ver1/Cargo.toml). They compose Nyxus memory through Store.
Use [conventions](../cdk-rsx/ver1/crates/cdk-rsx-store/docs/authoring.md) for memory/service authoring,
[engines](engines.md) for storage behavior and [upgrades](../cdk-rsx/ver1/crates/cdk-rsx-store/docs/upgrades.md) for
admitted lifecycle boundaries.

| Library | Responsibility |
| --- | --- |
| [Reactor](../cdk-rsx/ver1/crates/cdk-rsx-reactor/README.md) | Durable ordered delivery, response addresses, fair scheduling and callback permits |
| [Rechain](../cdk-rsx/ver1/crates/cdk-rsx-rechain/README.md) | Typed reducers, history, replay identities, certification and archive primitives |
| [Takt](../cdk-rsx/ver1/crates/cdk-rsx-takt/README.md) | Workflow graphs, saved requests, coordination, uncertainty and call accounting |
| [Takt generator](../cdk-rsx/ver1/crates/cdk-rsx-takt-generator/README.md) | JSON validation, typed Rust generation and source maps |
| Takt derive | Compile-time progress payload metadata, reexported by Takt |
| [DCID](../cdk-rsx/ver1/crates/cdk-rsx-dcid/README.md) | Canonical principal/object identifier helpers |

Reactor owns the orchestration `Error` and `Result` types; Takt reexports them
for workflow APIs. Takt owns `PayloadSize`, which measures logical admission
size independently of serialization, allocation capacity and retained sharing.
Applications implement it for their workflow data and error types.

Workflow JSON owns generated code; handwritten versioned memory owns payloads.
See [Takt authoring](../cdk-rsx/ver1/crates/cdk-rsx-takt/docs/authoring.md) for generation, build registration,
compiler diagnostics and scaffolding. Crate-local native tests stay beside the
libraries. The [RRT benchmark](../benches/rrt/README.md) owns Heavy16's canister,
host workload, typed action verifier and build/run/audit tools. Its seven graphs
are under [canister/src/workflows](../benches/rrt/canister/src/workflows).
[Chat](../tests/canisters/rrt-chat/README.md),
[basic Rechain](../tests/canisters/rrt-rechain-basic/README.md) and lifecycle
probes are standalone test fixtures; generic host support belongs to
[tests/pocketic](../tests/pocketic/README.md).

By default, public application endpoints and internal messages use the shared Wire contracts.
RRT also offers an explicit compiled Tripwire transport (`tripwire`) and the
Fourcans workload contracts (`tripwire-workload`). Reactor's optional
`tripwire_codec` module provides the bounded value-message traits, scalar frames
and principal helpers used by Takt, Rechain and applications. Its
`tripwire-workload` feature is independent of Reactor's `tripwire` transport
feature. Wire remains the default.
Build all communicating peers with the same contracts. This prototype mode is
fresh-install only: there is no old queue/history decoder, and a physical memory
signature does not infer the meaning of arbitrary saved byte buffers. Resolve
work before changing its byte contract; use a distinct contract for incompatible
live routes. See [the SDK Tripwire guide](../cdk-rsx/ver1/crates/cdk-rsx-tripwire/docs/guide.md)
for selective IC reads and explicit borrowing of existing heap bytes.

Tripwire receive stores accepted fields in bounded retained packet chunks.
Queued byte/text spans own those bytes; synchronous handlers borrow nested
fields directly through dispatch. Known children use generated `Nested` fields
and bounded record arrays use `List`; tagged protocols open the selected child's
exact source window. Child builders write into the final parent allocation.
Opaque route payloads and specialized packed Reactor rows retain their explicit
readers. Packed Reactor batches select one little-endian width for each of
sequence, reader generation and response/request ID. Sequence and ID support
1/2/4/8-byte widths and the reader supports 1/2/4 bytes; a single checked batch
byte owns those choices. Full integer domains, exact principal tails, expiry
fields and cumulative payload ends remain available. Consumed entries release their owners, while
pending retries retain exact bytes. A small surviving span pins its whole chunk;
copy small business fields that need an independent long lifetime. Takt progress
remains native typed state. See the
[shared Nyxus collections](../cdk-rsx/ver1/crates/cdk-rsx-collections/docs/guide.md).

Receive validates packed-row geometry and dynamic fields before creating a
private validated view. Iteration reads compiler-derived scalar positions from
that view without reopening each fixed header. Takt publishes existing native
execution/node rows through borrowed field commits; displaced owners drop after
the row guards release. Creation still uses ordinary insertion. Neither change
alters stored row fields or application workflow authoring.

The Tripwire peer endpoint uses one fresh-install outer envelope containing
version, segment count, codec and the complete inner byte length. It sends either
the exact inner bytes or one independent LZ4 block, selecting compression only
when it reduces payload length. LZ4 comes from the reusable
[compression workspace](../cdk-rsx/ver1/crates/compression/README.md). Raw mode belongs to this same current envelope;
there is no earlier-format reader or codec negotiation. Every communicating peer
must install the same contract. Existing receive authorization and version checks
precede decompression. The original length is bounded at 2,000,000 bytes before
allocation, and the decompressed header must agree with the admitted outer
header. For IC sources, compressed input and decoded output occupy disjoint
spans in one bounded ordinary allocation. Already-owned slice sources keep their
borrowed input and allocate only decoded output. The workspace stays inside
synchronous receive; accepted fields still copy into the bounded retained chunks
above. No queued field retains the whole temporary decoded packet. Application
payloads and saved operation bytes remain exact.

The IC controller lazily reuses time within each synchronous scheduler turn:
IC time is constant during that invocation. Later turns, callbacks and resumed
async work get a fresh closure. The general scheduler keeps its injectable clock,
and instruction-budget counters continue to read progressing execution cost.

Saved retry bytes and operation identities remain unchanged across transport
retries. A timeout does not cancel a physical call or authorize a replacement
effect. See [Wire](../cdk-rsx/ver1/crates/cdk-rsx-wire/docs/guide.md) and [status](status.md) for protocol and support limits.

## History replay and archives

[Rechain](../cdk-rsx/ver1/crates/cdk-rsx-rechain/README.md) provides optional
Reader, archive Store and transfer Coordinator owners. The Reader binds a saved
cursor to one source and chain, traverses bounded archive redirects, checks the
contiguous hash chain and advances only the application's acknowledged prefix.
Archive transfers persist exact retry bytes and release local history only after
validating the accepted prefix. Count retention and explicit prefix targets are
maintenance operations; local-only producers attach no archive owner.

Hosts provision and register archives, run calls under shared Reactor permits,
and supply polling/backoff and maintenance scheduling. Automatic archive
creation, funding, monitoring/upgrades and age/byte retention triggers are not
implemented. These primitives do not establish a complete archive-fleet
lifecycle. `memory::configure` separately supports admission-limit/catalog
changes before the actor's one Rechain Runtime binding, preserving history.

## Workflow evolution and upgrade boundaries

Full business/transport drain remains the default, including the RRT benchmark
root. Nyxus RRT's existing source-pinned unchanged-local-work KEEP exception is
documented in [SDK upgrades](../cdk-rsx/ver1/crates/cdk-rsx-store/docs/upgrades.md).
These boundaries do not restore live physical handlers from retained Wasm memory.

[Reactor](../cdk-rsx/ver1/crates/cdk-rsx-reactor/README.md) exposes an explicit
future-reader upgrade profile: the host drains business work, checks
`assert_reader_upgrade_ready`, then uses `ic::shutdown_for_reader_upgrade`.
Only unblocked inbox frames requiring a newer reader may remain; physical calls,
outgoing work, addresses, watches, subscriptions and publications still block
the profile. Cold restoration binds a nondecreasing installed generation and
calls `restore_reader(now)` before starting the controller. It preserves bytes,
sequence prefixes and original due times. Reader generations gate installed
capabilities; they do not convert incompatible positional Wire schemas. This
Reactor generation is independent of Rechain's block Reader. The
[reader-upgrade fixture](../tests/canisters/rrt-reader-upgrade-probe/README.md)
qualifies this boundary separately from Heavy16.

Nyxus Takt also exposes a cold
[`migration::Planner<Source, Target>`](../cdk-rsx/ver1/crates/cdk-rsx-takt/src/migration.rs)
with owner-local
[`memory::check_migration` / `memory::evolve`](../cdk-rsx/ver1/crates/cdk-rsx-takt/src/memory/mod.rs).
Typed conversions support Ready work before a task exists, absolute timed waits,
active parallel joins and retained terminal results, including a changed data
carrier. Target bounds and the complete source state are checked before
installation. Saved tasks, uncertainty, physical handlers and unresolved response
or event addresses reject conversion; Ready and entered event waits remain on
their original definition. Conversion runs no handler, clock or participant
effect and creates no replacement request identity.

The [native fixture](../cdk-rsx/ver1/crates/cdk-rsx-takt/tests/migration.rs) covers
conversion and join resumption. The [two-image IC fixture](../tests/canisters/rrt-cold-migration-probe/README.md)
demonstrates an admitted carrier/definition change with an absolute wait and
terminal results. Each frozen root version includes only its own definition's
complete interpretation contract in memory `dependencies`; V2 declares V1 as
its predecessor. V1 needs no future graph or converter. Keep version-specific
contracts out of shared root `policies`, which also apply to predecessors.
The installed source must already permit safe local-work teardown; the target
previews/converts its owner before binding the new definition and controller.
No SDK admission, callback or physical-drain guard is relaxed.
Native conversion, actual KEEP and full Motoko feature coverage remain distinct claims.

## Hash contracts

Rechain blocks and transaction replay fingerprints use the optimized
[`blake3` 1.8.7 vendor](../cdk-rsx/ver1/crates/crypto/vendor/blake3/) with `pure`, `zeroize`
and `wasm32_simd` enabled. Current RRT Rechain advertises
`blake3-header-body-v3`: its body commitment hashes
`b"rechain/body-commitment/v3\0" || opening[32] || payload-length-u64-le || payload`,
and its public block hash hashes `b"rechain/header-chain/v3\0" || canonical-Wire-header || body-commitment`.
The header commits deployment, index, parent, trusted commit time and hook policy.
Original reads disclose the body and opening; redacted/restricted reads retain
its original commitment. Chain-declared record/read hooks and a private native
blinding key support omitted secret fields, access control and delayed reveal.
See the [RRT Rechain contract](../cdk-rsx/ver1/crates/cdk-rsx-rechain/README.md).
Transaction identities use the `rechain:idempotency:blake3:v1` domain and keep
their framed caller, metadata and selected identity bytes.

The Takt generator uses the same BLAKE3 implementation for definition signatures,
preserving its `cdk-rsx-takt-definition-v1\0` domain, canonical JSON, original
state order and Rust bindings. RRT benchmark semantic graph policies also use
BLAKE3 with their existing `cdk-rsx-semantic-source\0` frame. Generated code comes
from JSON through the generator; these fingerprints own no workflow schema.
Reactor hashes no application values and retains its exact saved transport bytes.

This fresh development contract resets application hash identities. Install fresh
canisters for the transition; no compatibility reader or memory migration is
provided. Retries within an installation still reuse their original bytes,
identities and deadlines. IC certified-tree hashing remains protocol-mandated
SHA-256. Management module hashes and source/artifact integrity receipts retain
their SHA-256 contracts. The host independently verifies block BLAKE3 using pinned
`@noble/hashes` 1.8.0 and reconstructs IC certificate trees with the IC agent.
The current RRT verifier obtains canonical header bytes from the selected
artifact's generated Wire schema. The [V3 Heavy16 qualification](../research/benchmarks/heavy16/bench-2026-10-29-rechain-record-hooks.md)
records +3.22% replicated instructions with unchanged exact work, simulated
latency, calls and grown capacity. It qualifies the ordinary identity/public
record path; high-volume private hooks and application acceptance remain separate.
The [qualification record](../research/experiments/2026-10-26-takt-reactor-blake3/qualification/README.md)
keeps source, native and actual IC evidence distinct.

## Composed certification

RRT Rechain owns the canister's certified root. An application that also certifies
HTTP responses registers its complete labeled subtree with
`cdk_rsx_rechain::ic::set_application_root`. For HTTP certification this subtree
already contains the `http_expr` label, which sorts before `rechain`. Rechain
publishes their fork as one root whenever either branch changes; applications
must not call `certified_data_set` independently.

`ic::application_witness` checks the supplied witness against the registered
application digest and adds the current pruned Rechain sibling. Tip certificates
add the pruned application sibling to their own witness. Both authenticate the
same root while preserving the existing labeled lookup paths. Updating the
application branch does not flush tips deferred by Rechain's adaptive publisher.

The application digest is a transient registration. Restore the durable public
snapshot and register its subtree after Rechain startup on init/restore, before
serving queries. Canisters without an application branch retain their Rechain
root alone. HTTP request bounds, response certification, cache policy and public
snapshot freshness belong to the application; composition grants no write or
financial authority.

## Physical delivery and acknowledgements

The Reactor IC driver reports two independent values to `Host::finish`:
an optional decoded Reactor acknowledgement and `PhysicalDisposition`.
`ReplyReceived` includes replies rejected locally for byte size or ACK framing;
`NotDispatched` identifies cycle preflight or `call_perform` failure;
`DefiniteReject` identifies a genuine known reject response. Those events can
retire a host's delivery reservation without acknowledging a logical frame.
The existing transport finish path retains and retries any unacknowledged bytes.

`UnknownOrAbandoned` covers `SYS_UNKNOWN`, unclassified reject codes and guard
drop. It retains the conservative possible-late-delivery premise even though
the IC gives the caller at most one response callback. Callback completion is
not proof that an unknown request or callee effect cannot occur later.
`retires_delivery_debt` is a positive whitelist; business success, accepted
prefixes and financial idempotency still come from their own contracts.

The CDK distinguishes cleanup-generated `CallRejected` placeholders from
genuine rejection callbacks through `is_cleanup()`. Code/message matching must
not turn a trapped callback's synthetic error into a confirmed remote reject.
The existing guard/drop and fresh Store-frame boundaries remain in effect;
neither a view nor a memory guard crosses the awaited call. This metadata is
transient and does not change retained messages or their Wire format.

## Build and qualify

The [RRT benchmark guide](../benches/rrt/README.md) owns Heavy16 build, run,
audit and composed lifecycle commands. The [factory test guide](testing.md)
owns native/tooling checks and standalone IC fixtures. Use the canonical
[SDK builder](building.md) directly for fixture Wasm.

Run library tests from the repository root:

```sh
source tools/env.sh
cargo test --manifest-path cdk-rsx/ver1/Cargo.toml --workspace --offline --locked
```

Keep native checks, actual install/KEEP/rollback and performance qualification
separate. Source relocation requires fresh artifacts and does not qualify
unchanged performance. Use [benchmark records](../research/benchmarks/README.md)
for recorded results and source identities, and [profiling](profiling.md) for
measurement rules. Historical reports retain their original implementation
names and paths.
