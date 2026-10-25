# Takt native retained conversion

The matched placement experiment moved the existing encoded collections into
retained memory. It did not turn execution records into native objects. The current
implementation uses native retained records and collections explicitly.
The encoded-on-retained path is not an acceptable substitute or compatibility
mode for this conversion.

## Encoded baseline work per transition

In the archived encoded baseline, `EngineView::execution` reads the workflow module, looks up its execution map and
decodes an `Execution<D,E>` cell. `node_at` looks up and decodes `Node<D,E>`.
`save_node` and `save_execution` encode replacement records. The original input
is embedded in the execution; current progress is embedded in the node; a task
also embeds its prepared input and optional reply. These immutable values can
therefore be decoded, cloned and encoded again while only queue, phase, wake or
counter fields change. A placement change leaves all that work intact.

Shared runtime admission and logical/physical counters also use encoded module
record edits. Ready/call queues, wake indexes, saved transport addresses and
branch-result maps use the common encoded collections. Optional compact tracing
adds its own ring, but the matched default throughput workloads have tracing
off, so tracing does not explain their main cost.

## Implemented native representation

| Owner or index | Native representation and operations |
|---|---|
| Workflow module | Native scalar settings/counters and owning collection handles; retain opaque module identity and scoped services |
| Execution index | Ordered `Map<u64, Cell<Execution<D,E>>>`; get, put, remove, bounded range |
| Node index | Ordered `Map<u32, Cell<Node<D,E>>>`; small owning cell handles in tree slots |
| Original/current/prepared payload | Immutable native `Cell<D>` shared by execution/node/task while unchanged; a new returned value creates a new cell |
| Task outcome | Small tagged success/error reference, preserving exact uncertainty and operation identity |
| Branch results | `Map<u32, Cell<StoredOutcome<D,E>>>`; read only when joining |
| Ready/native/coordinated work | Native `Deque<Work>` with push-back, pop-front and emptiness |
| Wake deadlines | Native ordered `Map<WakeKey, Wake::Slot>` with first/pop-first/remove and startup range reconstruction |
| Physical attempts | Native `Map<CallIdentity, ()>` with exact-key remove |
| Reactor coordination | Native `Map<u64, Binding::Slot>`; Binding contains visit key, expected principal and owning addressed transport identity |
| Optional trace | Native bounded ring of compact event slots; no history allocation when disabled; rich visit records remain staged |

Map keys and values must not contain inline 16–64 KiB payloads. Tree slots hold
small native IDs/records or owning cell handles. Direct scoped cell access reads
or changes metadata without a canonical codec pass. A collection reader/writer
borrow must end before another Store allocation or service operation; ordinary
engine code must not retain an arena borrow across a dispatch, callback or await.

The same `D` handle may appear in multiple persistent owners. Store ownership
must count those attachments, including handles inside native enums and nested
records. A transient handle copy does not become another root. Removing the last
attachment retires its descendants through the shared Store lifecycle.

## Value shapes and build-time contracts

The foundation now extends `Retained` with complete compiled layout/reference
graphs and tracked owning edges. Fixed records can include typed collection,
module and cell handles. `Native` lowers application records, enums, Option,
principals, bounded text/bytes and bounded vectors into pointer-free native slots.
A generated private child module owns all slot fields and enum unions, preventing
safe application code from changing a tag without initializing its payload.
Normal reads trust the admitted initialized-slot invariant; serialized upgrade
continuations validate tags and invalid bit patterns at that cold boundary.

Native `Cell<T>` stores `T::Slot` directly. Its handle has the usual Codec and
MemoryField/Bindings integration, so the root/module declaration and application
scope remain unchanged. A rejected edit closure makes no persistent changes;
publishing failures rely on IC rollback. The native identity fingerprint includes
ResourceId field offsets, and payload graphs include every typed descendant.

Foundation qualification: five native tests cover 64 KiB dynamic payloads,
reopening, generic/enum layouts, recursive native child cells, duplicate owning
edges and rejected edits. Two compiler-negative documentation tests reject
same-module writes to generated enum tags and record slot fields. These foundation checks are native-host results. The actual Takt Wasm lifecycle
qualification is recorded separately below. Takt now uses native cells/collections throughout its
execution and coordination state. Its final native host suite passes 39 tests:
32 engine semantics, three coordination, one migration preflight, two immutable
payload-sharing regressions and one 60 KiB payload case. The log is
`rrt/tmp/takt-native-qualified-tests.log`. This host run is not a throughput measurement. The current native IC fixture has
also been rebuilt and qualified, as recorded below.

The concrete workload carriers use small bounds: Fourcans topic bytes are at
most 256 bytes and block-reference lists at most 32 integers. Native bounded
byte/text/vector slots can preserve those convenient shapes and their
Candid wire while avoiding ordinary allocator pointers. The saved remote request
can be up to 64 KiB and should instead own a native byte resource. Native payload
cells must support larger types without forcing their maximum size into every
tree node. General persisted `std::String` or `std::Vec` pointers are not needed
to make these workloads direct.

Native ABI fingerprints must cover field offsets, discriminants, active payload
layouts, nested handles and owning-edge traversal. Typed root compatibility and
explicit V1→V2 upgrade plans remain mandatory. Reading a native object must not
silently reinterpret the bytes using a new layout. These are build-time/native
contract requirements, not per-transition full-graph scans.

## Qualification and migration

The previously qualified encoded artifacts and their source receipts remain
immutable comparison evidence. Native conversion changes the prototype memory
contract; it does not need an encoded compatibility mode. Fresh installs use the native contract. The
[current native IC receipt](qualification/takt-native-ic.json) now records 13
passing lifecycle checks on four canonical Wasm64 artifacts: typed pending-wait
KEEP upgrade with `u64`→`u128` data conversion, absolute deadlines, history and
namespace preservation, unresolved-address pin, root-contract rejection with
atomic preservation of the old program, same-version definition blocking and
original-definition recovery, early reply with a live physical handler,
independent callback trap cleanup, and no-reply completion becoming Unknown.
The [build receipt](qualification/takt-native-build-receipt.json) pins the shared
320-file source graph; V1/V2 artifacts are 2,583,946/3,121,477 bytes. This focused
suite does not establish the complete source migration matrix, rich historical
traces, revision archives or workload throughput.

Rich trace/archive additions are staged separately while this foundation takes
priority. They must use the native structures too; publishing another encoded
diagnostic subsystem before the conversion would create unnecessary rework.

Performance qualification should first keep the original generated JSON and
workload counts unchanged. Measure complete endpoint and scheduler-turn costs,
including final root publication, and separately attribute record access,
collection operations, Candid transport and retirement. After the direct native
representation works, profile whether separate task cells or batched metadata
edits improve it further. No instruction share is assigned here without those
measurements.

A borrowed native payload cannot be held while an application handler dispatches
another service through the same Store. The current retained arena borrow is
exclusive with such allocation/mutation. For the first conversion, copy the small
native payload value out of its cell and end that borrow before invoking typed
Operations. Scalar and fixed fields are native copies; dynamic fields are lifted into
temporary owned values when typed application Operations need them. They are not
passed through the persistent Codec. Queue/counter/phase-only transitions do not
load those payloads. Unchanged input/current/task values share native Cell handles;
a wait wakeup reuses its saved payload without lifting it, and consuming a saved
reply keeps the same payload Cell through terminal publication. Instrumented
60 KiB tests verify both paths. A newly returned application value is lowered
once; dynamic fields in that new value can still require native allocation. A later disjoint-borrow API would need an explicit shared Store design; an
unsafe pointer kept across a handler is not an acceptable shortcut.

## Small nested collection allocation

The native B-tree now grows its first node pool with 1, 2, 4, … nodes. A
u32/Cell node initially occupies 544 bytes, avoiding the old 32–64 KiB minimum
segment for the small map inside each execution. This improvement belongs to
the shared collection layer and is covered by its allocation tests; Takt retains
the ordered node map for the first native baseline.

Takt can also choose structures according to their actual contract: node and
physical-attempt lookup need exact keys, not sorted order, and can use native
HashMap; snapshot output can sort its at-most-128 node IDs. Parallel results are
indexed by a fixed branch ordinal and can use a native vector of optional outcome
handles. Execution paging, earliest wakes and oldest retained results genuinely
need ordered indexes. These are candidate choices to qualify with the real
workload, not claimed measured improvements.


## Native migration preflight

The typed planner first reads immutable source payloads and builds transient
conversion results. It creates native target cells, vectors, maps, wake entries
and counters only after all validation succeeds. Completed parallel branch
errors now receive the same destination error-size check as terminal and carried
task errors. A regression rejects a tighter error bound with unchanged Store
resource statistics, then resumes the untouched original workflow. The test
drains earlier bounded retirement before comparing statistics so ordinary scope
maintenance cannot be mistaken for migration allocation.

The root owns the final handle replacement; source history and execution
resources are not mutated through UpgradeContext. The native-host suite covers
actual typed root installation, preserved absolute waits and history, exact old
request identities, external-address pins and reordered parallel results.
