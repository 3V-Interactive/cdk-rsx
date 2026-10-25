# Collection crate split: independent architecture review

Date: 2026-10-16. Baseline: `dac7bd2`. This review reads the implementation,
qualification logs, source freezes and executed-artifact evidence.

**Source review, correctness qualification and measured performance audit pass.**
The split removes the Store's dependency on built-in
collection algorithms while preserving their common allocation, ownership and
scope machinery. No instruction regression appears in the measured workloads;
this is not a universal performance guarantee for future collections or upgrades.

## Dependency boundary

`cdk-rsx-collections` depends on `cdk-rsx-store`. Its Map, Set, Deque, HistoryRing,
AppendLog, Blob, NodeStore and RTree use the same public storage interfaces that
an independent collection crate receives. No algorithm-specific registry,
runtime plugin loading or second allocator was added.

The [Store object primitive](../../../ver1/crates/cdk-rsx-store/src/object.rs) owns the
typed record implementation used by roots and child modules. The external
[Cell](../../../ver1/crates/cdk-rsx-collections/src/cell.rs) is a transparent typed
facade over that engine and forwards its complete codec, object representation
and reference contract. This is one implementation shared by module records and
ordinary mutable values, rather than two copies or a reverse crate dependency.

I compared all six moved algorithm modules against the baseline. Their changes
are import paths, formatting and documentation links; their algorithms, stored
layouts and constant profiles are unchanged. Collection-specific views and
upgrade helpers moved with their types. Old Store collection exports are removed
rather than retained as compatibility aliases.

## Scoped access and author trust

[CollectionAccess](../../../ver1/crates/cdk-rsx-store/src/binding.rs) retains the exact
sealed `Access` capability. It adds no allocation, owning persistent reference,
long-lived Store borrow or mutation transaction. The collections crate owns its
view type, so Rust's prohibition on downstream inherent implementations does not
require extension traits in ordinary application methods.

`MemoryField::Projection` remains the open typed projection interface. Derives
do not inspect a closed list of collection names. The external collection views
keep their author capability private and publish ordinary typed operations.

The actual safety boundaries remain intact:

- Only a query capability constructs `ImmutableScope`; update scopes return
  `None` before and after mutations. The proof contains the exact captured
  capability, not a boolean that can authorize another reader.
- Write methods require `MutAccess`. Read-only views cannot acquire a writer.
- Operation closures cannot return a borrowed Store reader or writer. Payload
  borrowing remains bounded by the existing Store byte-access callbacks.
- The Map query cursor retains admitted read reuse, while update and raw cursors
  still revalidate resource liveness, ownership and revision between steps.
- Unchecked private-slot access remains explicitly unsafe, with its existing
  admission, bounds, ownership and liveness requirements.

The author bridge is deliberately a trusted infrastructure API. It is not a
sandbox against an application that deliberately implements `Binding`, `Codec`
or low-level storage code. Its constructor needs no `unsafe` marker merely to
enforce application organization: ordinary service encapsulation is supplied by
private fields and typed views. The public documentation now states this limit.

Meaningful negative examples were added for read-only mutation and escaping
reader/writer borrows; existing immutable-proof forgery examples remain. A
runtime test exercises query proof availability and update proof rejection
through the new author interface.

## Generic conversions and upgrade bookkeeping

[CollectionConversion](../../../ver1/crates/cdk-rsx-store/src/module/upgrade.rs)
provides a statically compiled adapter for source/target identities, bounded
cursor traversal, value reads, insertion and completion validation. The Store
continues to own alias reuse, placement, nested continuations, work budgets,
cutover and retirement. The normal collection operation path does not enter this
upgrade engine.

The built-in Map and NodeStore conversion helpers now live in
[the collections crate](../../../ver1/crates/cdk-rsx-collections/src/upgrade.rs).
Collection adapters must preserve traversal order, reject duplicate insertion,
maintain reference multiplicities and truthfully implement their codec bounds.
These are trusted implementation obligations, not runtime discovery.

Review found one static-validation gap in the initial generic adapter: only its
cursor width was forced at compile time. This was corrected. Source, target,
cursor, old value and new value codecs are now explicitly validated and their
contracts materialized; the per-entry work bound is computed in a const context.

The engine's former Map dependency is replaced by a private compressed binary
radix index in [engine.rs](../../../ver1/crates/cdk-rsx-store/src/module/upgrade/engine.rs).
It indexes all 32 encoded bytes of `ResourceId`, including Store namespace, slot
and serial. Strictly increasing branch positions bound paths to 256 decisions
and reject branch cycles. Leaf replacement changes only its alias payload;
all header/node blocks belong to the upgrade engine and retire with it. Alias
identities deliberately do not retain their resources. The internal engine
schema changes with the header layout; no old-format reader remains.

I reviewed first-differing-bit insertion, parent link replacement, branch/tag
decoding, full-identity equality and ownership of allocated nodes. The focused
tests cover shuffled insertion/reopening, replacement without allocation,
namespace/slot/serial distinctions, a worst-case 256-branch path, corrupt links
and tags, and bounded engine reclamation without retaining source/target objects.
The reclamation fixture warms and fully reclaims an empty engine before measuring
its baseline. After the tested engine retires, allocated bytes/blocks, live and
retired resources, private slots/bytes and pool reservation must exactly return
to that baseline; its stale identity rejects access and source/target objects
remain readable. No unexplained allowance replaces the original cleanup check.

## Independent collection example

[The custom collection crate](../../../ver1/examples/custom-collections/src/lib.rs)
depends only on Store. Its checked-block Stack owns its codec and scoped view,
visits every saved handle occurrence, and uses ordinary retain/release accounting.
It does not wrap a built-in collection or require a Store source edit.

Its conversion adapter visits the source stack newest-first and appends to the
target tail, preserving order with bounded work per entry. Its continuation
contains an ordinal and checked source-block identity, not a borrowed pointer.
This demonstrates a traversal different from Map's key seeking while reusing the
same generic conversion engine.

The five native tests and compile-fail doctest passed, covering nested references,
duplicate aliases, detachment and reclamation, both memory placements, partial
conversion/reopening and shared source conversion. The small linked Stack is an
authoring example and makes no throughput claim; it was not separately deployed
as an IC canister.

## Executed correctness qualification

The [final qualification record](../../archive/artifacts/2026-10-16-collection-crate-split/qualification/qualification.md)
and [execution provenance](../../archive/artifacts/2026-10-16-collection-crate-split/qualification/execution-provenance.json)
pass independent audit:

- Logs contain 565 workspace passes, four Shop V1 passes, 131 Store passes without
  derive and 156 Collections passes without derive: 856 overlapping executions,
  zero failures and three ignored documentation examples.
- Static controls contain 81 rejected invalid programs and five valid controls.
  Wasm64 authoring contains three rejected programs and one valid control.
- All 13 freshly built application/qualification Wasms passed PocketIC, including
  nested conversion, preserved aliases, mixed object/pool mutations, asynchronous
  callback recovery and rollback of both Store arenas.
- Actor conversion consumed 4,104,318,284 instructions over three IC rounds. The
  queued update waited for publication, a query during the paused upgrade observed
  the old snapshot, and the late-failure case restored both arenas and the old
  executable. Retained byte equality covers the exposed Store image, not the
  entire Wasm runtime prefix or unused address capacity.
- The final 274-input qualification freeze and 379-input benchmark freeze match
  their source archives and live files. All 272 common input hashes agree. Both
  263-entry application/IC build guards match before and after compilation and
  agree with the final qualification freeze.
- All 51 artifact hashes embedded in the executed reports match the archived and
  live artifacts. Four embedded harness hashes match source. All 85 provenance
  records, covering 82 distinct paths including the runner binaries, PocketIC,
  reports, logs and archives, match their recorded sizes and hashes.

The only late source cleanup moved an unused `UpgradeCollections` import into an
existing V2-only module. I verified the exact single-file difference. Superseded
freezes and prepared artifacts remain labeled; the final qualification logs and
all executed Wasms use the new freeze, so earlier successful tests are not added
to the final counts.

## Measured performance and limits

The [published benchmark report](../../archive/benchmarks/reports/bench-2026-10-16-201108.md) passes an independent
numeric and artifact audit. All 42 displayed before/after pairs, per-family case
counts, percentages and report links agree with the raw evidence.

- Fresh cohorts contain 846 collection observations, 552 populated-Map
  observations, 36 mixed-record observations and 84 allocation/reuse gate calls:
  1,518 measured calls. That total includes Map comparators and 42 fresh baseline
  gate calls. Six mixed-record lifecycle checks are additional.
- Every measured case has three identical instruction-counter trials. The main
  comparison contains 390 RSX groups: 270 unchanged and 120 slightly cheaper.
  The largest reduction is 0.24775215%; there is no measured instruction increase.
  The other 88 main groups are comparator controls. Fourteen matched gate groups
  are reported separately and also have no increase.
- All 394 main groups with memory snapshots preserve their measured state,
  allocation counters and capacity. The 84 search groups without per-call memory
  evidence are explicitly marked unmeasured; their results/counts still agree.
  Gate snapshots also agree, including the same 4,096-byte slab-growth boundary.
- All 22 candidate Wasms were rebuilt, differ from their old binaries and were
  executed. The baseline's 359 source inputs match commit `dac7bd2`; 126 preserved
  baseline inputs and six result references hash-match. The final 379-source
  freeze, 118 compiler dependencies, enclosing benchmark inputs, Map inputs and
  gate evidence hashes were verified against executed artifacts.

During audit, the comparison script initially assumed all Map search rows carried
the same operation and memory fields as point-operation rows. This was corrected
before publication: unmeasured memory remains explicit, and one timed search
invocation is distinguished from entries examined. No absent measurement was
treated as zero memory change.

A crate boundary does not inherently add a storage read, allocation, copy,
runtime dispatch or reference ledger operation. The author bridge and normal
collection paths remain generic; release builds already use ThinLTO. The Cell
facade forwards to the same object engine. Private pools, bounded read windows,
placement groups and batch publication remain available to external authors.

Source reasoning alone does not prove identical optimized Wasm or instruction
counts. The recorded matched Map, sequence, other-collection and mixed-record
measurements qualify these particular artifacts, including small operations and
reuse boundaries. New private upgrade bookkeeping also passed the full upgrade
suite; that correctness result does not imply performance parity.

The alias index is a deliberate representation change, not a mechanically moved
algorithm. For `N` distinct converted identities it has `N` leaves and `N - 1`
branches. Each 96-byte payload currently occupies a 256-byte checked allocation,
so its nodes approach 512 bytes per identity, excluding other engine state. This
is a source-derived temporary-memory bound, not a measured comparison with the
previous Map-backed index. The exact reclamation test covers cleanup, but ordinary
collection benchmarks do not establish upgrade instruction or peak-memory parity.

The review did not run builds or modify production source. Execution logs,
artifact provenance and the final performance comparison belong under
[the split qualification artifacts](../../archive/artifacts/2026-10-16-collection-crate-split/README.md).
