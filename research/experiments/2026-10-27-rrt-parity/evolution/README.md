# Cold workflow evolution and inspection experiment

Source worktree starts at Newstack `15b4a116`; SDK remains pinned to
`33f54b62b46a6693ff6e193a752e052eaa124884`. Neighboring Motoko Takt was read-only.
This lane ran no Cargo, Wasm build, PocketIC lifecycle or Heavy16 benchmark;
those commands belong to the root execution owner. Source implementation and
qualification must remain distinct.

## Implemented boundary

RRT exposes a typed `migration::Planner<Source, Target>` and owner-local
`memory::check_migration` / `memory::evolve` operations. The preview validates
without changing source state. The installer repeats preparation inside
`Upgrade::convert`, consuming the exact workflow child through the SDK's normal
ownership API. Conversion failure uses the SDK's trapping conversion boundary
and IC rollback; callers preview before teardown for a typed refusal.

The planner supports Ready work before a task exists, entered absolute timed
waits, active parallel joins and terminal successes/failures, including a changed
concrete carrier type. It checks exact source version/signature, typed stage and
result projections, target custom payload bounds, admission/node bounds, parent
links, branch membership and one-to-one branch mappings. Parallel reordering
moves child identities, parent branch indices and completed result slots together.
It preserves execution/node/visit IDs, next-ID allocation, creation/finish/expiry
times, absolute wait deadlines and existing compact event bytes/sequences.
Terminal results keep their original definition identity; running work acquires
the target identity. Runtime admission totals stay unchanged.

Any saved task, uncertainty, native physical handler, Reactor response address or
Ready/entered event wait refuses conversion. In particular a logical timeout does
not make a live physical handler detachable. Refusal leaves the original request,
operation key, replay deadline and blocked outcome on its original definition.
The converter does not execute a handler, prepare a replacement request, read a
clock or reconcile an effect. Planner callbacks must be pure and deterministic.

Generated typed node references carry cold function-free shape/scope metadata.
Handwritten definitions have an explicitly unsafe constructor requiring those
references to describe the exact compiled source. There is no runtime graph walk,
per-step bookkeeping, new persisted field or whole-graph copy on a workflow call.
The converter copies live state once at the cold transition. Previews separately
build and discard a proposed target; no stale prepared target can later overwrite
advanced source work.

## Inspection from existing facts

Inspection attaches a graph only when both its definition version and exact
saved fingerprint match the profile. A same-numbered changed definition is
reported as `DefinitionChanged` for a running snapshot, with no graph attached.
The saved fingerprint is exposed only on the transient engine snapshot.

With tracing off, current node projections remain authoritative and no visits,
progress or attempt history are fabricated. With tracing on, the inspector
projects at most the most recent 128 retained compact events. A visit exists
only when its actual Entered event remains retained; that stored sequence is
its query ID, associated with the full saved key. `key.visit` alone is never
used as a global trace ID. Current details, parent association and status attach
only by exact key. Missing Entered events, missing historical block reasons,
historical step IDs and instruction metrics remain unavailable and the view
stays partial. Historical aggregate progress remains empty because the existing
trace never saved its step association. No execution recording path changed.

`tests/inspection.rs` checks default-off current state, fingerprint mismatch,
real retained Entered association, and truthful omission after ring truncation.
The same query implementation and test source are mirrored in RRts.

## Native execution fixture

`rrt/crates/cdk-rsx-takt/tests/migration.rs` converts an attached
`Workflow<u64, u32>` into `Workflow<u128, u32>` through actual
`Actor::upgrade` / `Upgrade::convert`. It rebinds the target engine after releasing
the old binding, resumes a partially completed parallel join with reordered
branches, and checks its exact final value. It also checks the original twenty-day
absolute wait, converted terminal result and unchanged expiry, monotonic next
execution ID, custom target sizing, oversized/missing-map rejection, physical-call
refusal and both Ready/entered event-wait refusal. This is executable native
coverage, not an admitted Wasm predecessor or a pending-work KEEP claim.

## Explicit remaining limits

The ordinary full-drain KEEP gate and the unchanged-local-work exception remain
unchanged. The library does not add a root catalog predecessor or relax SDK
callback/executor/controller guards. A host must provide a separately admitted
upgrade lifecycle before using this converter during installation; the isolated
fixture below supplies an explicit predecessor for its own cold local graph.

Task carrying with unchanged participant/local contracts, retry counters, saved
replies and uncertainty is not implemented. Such work needs its source runner;
no replacement identity or extended replay window is permitted. Reactor child
bindings still require their own durable reconstruction design. Rich revision
archives and historical graph snapshots are not added. Compact retained events
remain exact and version-keyed, but they contain no historical step IDs, payloads,
block reasons or instruction scopes.

RRts mirrors the storage-independent typed node references and inspection
improvements, not the Nyxus installer. Hylix row ownership conversion needs its
own implementation and qualification. No SDK changes or persistence bypasses
were introduced.

## Qualification owner commands

After integrating the companion Takt associated sizing constants, the root owner
should run focused native Takt migration/inspection and generator tests for both
ports, then matched Heavy16 before making performance claims. Actual Wasm
catalog/KEEP qualification remains separate from these native tests. If that
lifecycle cannot be made concrete without weakening guards, leave the cold
converter as an isolated experiment and retain the proven runtime fixes.

## Isolated two-image IC qualification fixture

`rrt/tests/cold-migration-probe` attempts one concrete actual-IC boundary without
changing library execution or SDK guards. Its second image uses
`#[root(state = App, previous = [root::memory::v1::Memory])]`. The first image
validates and suspends only its own existing local definition. The second admits
its declared source catalog, delegates the workflow child to `memory::evolve`,
binds the target once, validates its target local definition, and only then arms
the shared Reactor controller. There is no custom ABI admission export or task,
producer or remote-effect exception.

The source graph is a timed wait followed by success with u64 data. The target
uses u128, distinct node IDs and graph version two; conversion adds seven to the
carrier while retaining the original absolute wake, and target success doubles
the converted value. A terminal control result is converted independently with
its original finish/expiry. The runner also checks same-target reconstruction
without repeated conversion, undeclared downgrade rejection/rollback, resumed
original timer and fresh target admission. Thirty-day bounded result retention
keeps the terminal control through its twenty-day simulated wait.

Root reported that the initial two-image pair passed five lifecycle checks at
qualification `3b8f4b98` with a runner byte-comparison correction. Review then
found that this pair placed both definitions and future converter source in the
shared root policies. That run did not establish an unknown-future target.

The revised source binds `flows::v1::CONTRACT` only to frozen Root V1 through its
memory dependency and binds graph two only to Root V2. Each graph pins its own
complete source/input mapper and the frozen configuration actually used by the
runtime. Shared root policies are only the SDK's automatic runtime/Collections/
Wire policies. The old image cfg-excludes graph two, root V2 and the converter;
its catalog neither compiles nor hashes them. The new image compiles the exact
frozen Root V1 and source definition to admit that predecessor. No shared
include_str captures host files containing future branches.

This uses existing SDK semantics: store-derive hashes `dependencies` into
`ModuleMemory::CONTRACT`, exposes that value as `CatalogSpec::SEMANTIC`, and the
Store catalog includes those semantics recursively. Root's `previous` admission
uses the predecessor catalog with the unchanged automatic runtime policies.
The `contracts` query and runner compare the actual old catalog/module/definition
digests with the new image's compiled predecessor and require distinct target
digests. The initial passing artifacts do not qualify this revised pair.

No Cargo, canonical build or PocketIC command was run in this lane. The revised
fixture awaits fresh root-owned qualification. This adds no Hylix or attempted-task
capability and does not weaken any runtime, controller or SDK gate.
