# Reactor, Rechain and Takt for RSX

This workspace ports the current Motoko libraries to the wasm64 RSX Store. It
keeps one durable actor root, private module memory, typed reducer dispatch,
shared scheduling and workflows generated from the original JSON format.

| Crate | Responsibility |
| --- | --- |
| `cdk-rsx-reactor` | Shared fair scheduler, physical callback permits, durable authenticated batches, subscriptions and retry. |
| `cdk-rsx-rechain` | Typed reducer validation/commit, canonical chain history, replay identities, certification, readers and archives. |
| `cdk-rsx-takt` | Typed workflow executions, waits, parallelism, remote certainty, retention, recovery, coordination and definition migration. |
| `cdk-rsx-takt-generator` | Build-time JSON validation and typed Rust generation; the JSON parser is absent from the canister. |
| `cdk-rsx-dcid` | Existing Rust DCID implementation and shared vectors used by chat. |

Internal messages, Reactor transport and Rechain canonical payloads use the
shared SDK [`cdk-rsx-wire`](../ver1/crates/cdk-rsx-wire/README.md) crate, pinned to
the controlled local fork of `ic-wire 0.4.4`. Public actor interfaces use bounded IC Wire as well; only required external
protocols such as IC management keep Candid. Saved retries retain their exact Wire bytes; the previous
Candid/CandidX internal formats have no reader or fallback. See the
[Wire guide](../ver1/docs/wire.md) for the raw endpoint and public-metadata
boundary. Historical qualification below identifies its original formats and
does not by itself qualify this protocol change.
The [matched Wire heavy-eight result](research/ic-wire-heavy8-2026-10-19.md)
records the frozen RRT conversion and its exact control; the
[boundary audit](research/ic-wire-candid-boundary-audit-2026-10-19.md) separates
that source from later financial-example and private-lifecycle follow-ups.
The historical [combined runtime](research/combined-runtime-selection-2026-10-19.md)
used optimized public Candid and bounded internal Wire decoding. The following
numbers describe that frozen artifact, before the public Wire conversion. Persistent
RRT uses 528.37 billion complete-entry instructions and finishes in 51.6 simulated
seconds; heap-only HRRT uses 149.79 billion and finishes in 31.2 seconds. Matched
Motoko uses 202.44 billion and finishes in 30.0 seconds. HRRT also borrows received
fields and starts eligible coordinated requests immediately. RRT keeps its
existing admission queue: combining the scheduling experiment with the decoder
slowed its completion, despite lower instructions. The report preserves all four
RRT comparisons, latency and memory tradeoffs. HRRT has no persistence or
supported upgrades; these simulated rates are not mainnet throughput predictions.
The preceding [Candid qualification](research/optimized-candid-adoption-2026-10-19.md)
is the control for this selection. Populated SDK operations have identical instruction counts to that control.
The [persistent RRT diagnostic profile](research/post-wire-heavy8-profile-2026-10-19.md)
locates the remaining workflow costs without treating overlapping spans as a
Store-only cost breakdown. The separate
[HRRT sixteen-canister entry profile](research/hrrt-entry-profile-heavy16-2026-10-19.md)
isolates public admission, received batches and outgoing-call callbacks in the
heap runtime; its allocation and disposal costs do not measure Store overhead.

Read the repository [convention](../convention.md), then the
[port architecture](research/port-plan.md) and each library's README. Application
memory lives in `memory/v1.rs` and `memory/mod.rs`; the root only constructs
attachments and binds dependencies. Library drivers own timers, queues and
callback plumbing. Public methods use scoped services; views never cross await.

`reactor::scheduler::Scheduler` is a transient service, rebuilt at startup. Its
driver queues, closures and physical callback permits do not form a persisted
memory module. Reactor's durable queues and saved scheduler settings belong to
`cdk-rsx-reactor/src/memory/v1.rs`; Takt's durable executions and wake deadlines
belong to `cdk-rsx-takt/src/memory/v1.rs`. Both contracts attach to the actor root
through opaque handles. Implementation modules use `memory::current`; frozen
parent memory versions name exact child versions. A new version file is added
for an actual representation change, not merely to give every module a V2.

The current port uses specialized native retained collections. They are ordinary
fields of these same versioned memories, with the same opaque handles, scoped
services, root ownership and checked upgrades. Native maps and queues track
owning values, including child-module handles; variable payloads use native
slots, `Cell` and immutable `Bytes`. There is no application placement feature
that substitutes encoded collections on retained backing. The earlier stable
and encoded-retained artifacts remain frozen benchmark evidence.

Native tests use the same pinned compiler as the SDK. The current core and
converted application packages can be checked with:

```sh
# From the repository root.
source ver1/tools/env.sh
cargo test --manifest-path rrt/Cargo.toml \
  -p cdk-rsx-reactor -p cdk-rsx-rechain -p cdk-rsx-takt \
  -p cdk-rsx-takt-generator -p rrt-chat-canister
```

The complete workspace is not yet qualified. The financial example's native
storage and Wire source conversion is complete, with focused native tests; its
original IC scenarios remain unrun. The seven-workflow benchmark builds and
runs. Contract hashing remains a substantial build cost; the
[selected compile-time SHA implementation](research/const-sha-product-2026-10-19.md)
and parallel native/Wasm stages shorten the experiment loop. Keep these packages
in the workspace and complete their remaining qualification; a selective test
run does not imply that `cargo test --workspace` passes.

Canister artifacts must pass the canonical RSX transformer:

```sh
python3 ver1/tools/build-app.py --manifest-path rrt/examples/chat/Cargo.toml \
  --package rrt-chat-canister --out-dir rrt/tmp/chat-rsx
```

The examples include the sharded chat application, a recorded ledger and reader,
an archive canister, the original basic and multichain Rechain applications, and
a separate Reactor fault/recovery fixture. The financial market token example now
has native-retained and Wire source coverage: two contract, nine market and one
probe test pass within the recorded 42-check focused continuation. Its original
IC scenarios and the other market actors remain incomplete. This does not
establish workspace-wide or full IC qualification. See the
[financial example inventory](research/financial-example-coverage.md) for those
boundaries. Chat keeps
its original `send.takt.json`; `build.rs` binds its module names to Rust memory,
rules and typed operations. Generated files stay in Cargo's output directory.

Implementation and qualification are still in progress. Native-retained core
tests pass for Reactor, Rechain and Takt, and the generator and Chat native-host
suites pass. Fresh actual PocketIC tests now qualify
[Reactor transport/callback/KEEP](research/qualification/reactor-native-ic.json),
[Rechain archive/reader/certification/fleet KEEP](research/qualification/rechain-native-ic.json),
[typed Reader partial acknowledgements and KEEP](research/qualification/rechain-typed-ic.json),
[Takt callback recovery and typed workflow migration](research/qualification/takt-native-ic.json),
and [rich native values and child ownership across upgrades](research/qualification/native-safety-ic.json).
These receipts identify exact source and Wasm inputs. The Takt probe is focused
lifecycle coverage, not the complete source migration-planner matrix. Current
native workload qualification is linked below; preceding encoded-layout receipts
do not qualify the new native layout. The shared Store/Collections host regression run
passes [852 behavior and documentation tests](research/qualification/native-sdk-tests.json).
Remaining example ports are tracked separately. Source test inventories in
[research](research/) distinguish passed cases from remaining parity work. Do
not treat a native test or an accepted JSON file as an actual IC behavior test.

The [chat benchmark](bench/chat-rsx/README.md) preserves the original workload
and checks and can run either implementation. Fresh Motoko controls have passed
on the same pinned PocketIC 16 server. The larger seven-workflow benchmark also
runs through a shared harness. A comparison must match populations, topology,
batching, tracing and full-drain outcomes; historical runs used a different
PocketIC release. [Benchmark findings](research/ic-and-benchmarks.md) explain
those differences and the distinct throughput units. The
[first matched results](research/rsx-motoko-comparison-2026-10-18.md) now include
fully drained 8- and 16-canister stable-placement runs. They expose substantial
performance gaps despite matching outcomes. Retained-placement comparisons use
the saved initial source snapshot so ongoing correctness fixes do not confound
that experiment. The [placement results](research/rsx-placement-comparison-2026-10-18.md)
compare the same encoded collections on stable and retained backing. This is
separate from replacing their representation with native retained collections.
The [native retained results](research/rsx-native-comparison-2026-10-18.md)
record completed Chat controls and fully drained 8- and 16-canister Fourcans
runs, including the prepared-call priority comparison. The high-load native
Chat control reaches its unchanged round cap with pending work; it is recorded
as a failed load point, not completed-work throughput. The
[instruction profile](research/instruction-profile/results-2026-10-18.md)
reports complete execution-entry measurements and detailed internal attribution,
with the instrumentation overhead kept explicit. The living
[Motoko/RSX optimization notes](research/motoko-rsx-optimization-notes.md)
explain which implementation ideas differ, what we are trying and which results
actually support them. The [round-one comparison](research/perf-round1-ic.md)
records improvements and regressions from the current candidate experiments.

The [code-only behavior review](research/behavior-review/README.md) records
correctness and parity findings around event acceptance, unresolved requests,
deadline ordering, scheduling, archives and Readers. The selected combined
implementation includes the reviewed Reactor/Rechain/Takt corrections and passes
the [full matched workloads](research/phase4-ic-results-2026-10-19/README.md),
SDK regression checks and the
[combined Takt lifecycle suite](research/qualification/perf-round1-phase4-takt/README.md).
Subsequent pooled heads, immutable completion sharing, grouped descriptor
reuse and private parallel-outcome pooling are adopted. The
[latest full qualification](research/qualification/takt-join-results-full-ic-2026-10-19/README.md)
records eight-/sixteen-canister Fourcans and populated Chat, with SDK regression
and actual-IC lifecycle evidence. It reuses the unchanged SDK's
[cache/allocator qualification](research/qualification/cache-allocator-full-ic-2026-10-19/README.md), including slower individual SDK cases, and
distinguishes instruction savings from throughput. Motoko parity is not achieved.
Historical trace and revision inspection remain incomplete. This is a development
checkpoint, not a completed port; workload totals and focused lifecycle gates do
not qualify every source behavior or the unfinished financial examples.

The [fresh Motoko baseline](research/motoko-baseline-2026-10-18.md) records the
8- and 16-canister throughput, latency, memory, completion checks and exact
source/artifact provenance for the Rust comparison.
The [populated chat baseline](research/motoko-chat-baseline-2026-10-18.md)
records the separate 100,000-user, 64-canister workload.

RSX issues and adaptations are recorded in `research/notes-*.md`; source
provenance is retained with imported code and fixtures. All temporary artifacts,
server state and build caches remain inside this repository and are gitignored.
