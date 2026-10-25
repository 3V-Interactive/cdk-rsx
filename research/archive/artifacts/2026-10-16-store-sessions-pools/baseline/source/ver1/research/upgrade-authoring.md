# Upgrade authoring: typed composition with managed traversal

A version converter constructs its target record and calls child-owned converters.
The library owns map cursors, continuation records, alias preservation, activation
and reclamation. Source/target schemas and converter implementations are compiled
into the canister; there is no runtime plugin or schema discovery.

`UpgradePlan<S, T>` binds a frozen source/target memory pair to a conversion
function receiving `UpgradeContext` and `&S`. The useful authoring operations are:

| Operation | Purpose |
| --- | --- |
| `read()` | Read-only access to source state |
| `rebuild_map` | Key-preserving pure value conversion |
| `rebuild_map_with` | Per-entry context for changed nested modules/maps/Cells |
| `upgrade_module` | Convert a versioned child while preserving its placement |
| `convert_cell` | Replace a Cell representation and preserve replacement aliases |
| `create` / `create_in` | Construct tracked new resources once, with inherited/explicit placement |
| `rebuild_nodes` / `rebuild_nodes_with` | Convert recursive node values while preserving their namespace |
| `discard` | Request disposal of a detached source resource after activation |

## Persistent work, compiled converters

One engine resource owns root declaration blocks and per-map continuation frames.
A frame records the last completed key and, while descendants are being copied,
the active key, saved target value, operation chain and child-task index. A parent
entry is published after its declared descendants complete. Each copied entry
charges its key/source/target maximum encoding sizes before payload work.

On a later turn, the root converter and only active ancestor entries replay to
recreate transient callbacks. Completed entry contexts are freed; they are not
rescanned or replayed. Saved operations, target record bytes and contracts detect
changed declarations. Constructors themselves run once: replay decodes their
saved return values and reuses their identities.

A persistent Map associates a source ResourceId with its replacement and
source/target contracts. Shared maps, ModuleRefs and Cells convert once even
when encountered in separate entries after reopening. The first conversion
supplies the replacement. Later aliases must request the same contracts and
semantics; conflicting kinds/schemas fail. This mapping is temporary migration
metadata and receives bounded cleanup after activation or abort.

There is no global 128-operation table. The root and each individual entry
converter must nevertheless remain bounded and deterministic. Its local
declarations, constructor work, nesting and allocations must fit one invocation,
the runtime stack and transaction journal. The dynamic number of entries is
handled by saved progress. Map continuation key bounds of 512 encoded bytes are
checked at build time. Logical work budgets are not IC instruction meters for
arbitrary author-written code.

## Creation, source protection and lifetime

`create` supplies a restricted birth capability. It permits reading source state
but mutating only resources born in that constructor invocation. It checks that
all live births are reachable from the returned value through their declared
reference graph; orphan births and caught mutation errors fail the transaction.
No raw capability for writing existing source collections is exposed by the
typed context. The low-level migration API remains trusted maintenance code.

New/rebuilt targets must appear in the returned root or entry through its newly
declared graph. The engine does not scan arbitrary adopted collections merely
to validate a declaration. Source and active target bytes are compared on replay;
that is validation of saved mutable migration progress, not rediscovery of the
application's compiled schema graph.

Cleanup explicitly requests recursive disposal of the obsolete root and replaced
resources. Omitted descendants are reclaimed as their pins disappear. Adopted or
externally shared resources remain live while referenced, and cleanup does not
wait for them to become unshared. Disposal intent is sticky: a later final unpin schedules retirement at command
commit if the resource has not been reattached in that same command. Explicit `discard` handles detached resources not reached
from the old root. This is bounded graph lifetime accounting, not tracing GC.
Abort reclaims tracked target births without disposing the authoritative source.

## Atomic and resumable execution

`plan.apply(source, kernel, budget)` converts and activates in one transaction.
An error, including budget or journal exhaustion, restores source authority and
leaves no persistent job. Backing growth and consumed identity numbers may remain.
The returned target is active; the cleanup handle finishes physical reclamation
in bounded later turns.

`plan.begin` and `job.step` persist larger conversions. Ordinary source-root
writes, including unchanged siblings, remain frozen until activation. Old-schema
reads can remain available if the host supplies those readers. A concrete host
may gate all ordinary methods while upgrading, in an explicitly staged host. The memory engine
adds no executor, callback transport or generic async runtime; the host determines
upgrade eligibility. The normal actor driver runs all steps inside installation.

Shop's V1 binary creates actual V1 data. Its root marker generates lifecycle
hooks; V2 declares `actor_memory!(Memory, from v1::Memory => upgrade)`. The
internal driver converts inventory and stock cells, adopts unchanged blobs and
settings, adds stable pricing and finishes cleanup during installation. Fresh
V2 uses its own constructor. There is no public copy-maintenance phase.

The resumable engine described above remains the implementation mechanism and
an advanced API. Normal root upgrades loop its bounded transactions inside one
IC install; errors trap so the platform rolls back all internal commits. See
[root-as-actor-body](../../research/root-as-actor-body.md) and
[verification](../docs/verification.md) for the execution boundary and tests.
