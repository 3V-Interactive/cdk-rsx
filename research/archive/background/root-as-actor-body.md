# The Rust root memory module is the actor body

The current root authoring model follows the design direction established on
15 October 2026 and read-only investigation
of [Motoko/mosup](motoko-actor-upgrades.md) and
[IC atomic execution](ic-atomic-upgrade-execution.md).
The generated actor driver is implemented in `ver1/crates/cdk-rsx-store/src/module/actor.rs`.
See [convention](../docs/convention.md) for current application declarations and the
[whitepaper](../docs/ver1/design/kernel.md) for the implementation contract. This note
separates that contract from source-derived IC behavior and qualification limits.

## Application authoring contract

Treat `root/memory/` as the equivalent of the persistent Motoko actor body.
The complete root's versioned record defines the actor's persistent fields.
Child-module memories are values/handles inside that record, including children
stored dynamically in maps. There is one actor root, with no per-child global
registration or string-family identity.

To add or change memory, the author writes `root/memory/v2.rs`, imports the exact
V1 contract, and constructs V2 from it. The function says where old values go,
which child upgrades to invoke, and which new structures to create. Unchanged
handles are reused; new resources specify retained/stable placement through
their constructor or inherited module scope. A frozen parent pins exact child
versions, while ordinary application code imports the selected current root.

The existing shop converter already expresses this core authoring shape in
[root/memory/v2.rs](../../../ver1/canisters/shop/src/root/memory/v2.rs):

```rust
pub(crate) fn upgrade(cx: &mut UpgradeContext<'_>, previous: &v1::Memory)
    -> Result<Memory>
{
    Ok(Memory {
        branches: branches::upgrade(cx, previous.branches)?,
        inventory: inventory::upgrade(cx, previous.inventory)?,
        settings: previous.settings,
        pricing: cx.create_in(Storage::Stable,
            |tx| pricing::new(tx, Storage::Stable))?,
    })
}
```

This is actual current API, not a proposed macro syntax. The author supplies
the target record; the library manages identities, aliases, storage allocation
and retirement. Each changed child version owns its own conversion. Fresh
installation should call the current root's `new` directly, rather than running
all historical constructors and migrations.

The normal authoring model hides IC exports, work-loop state, source-plan
fingerprints and lifecycle dispatch behind generated/library integration.
Changing the current root selection links the new root and its declared source
conversion. It does not infer arbitrary semantic transformations. Build tooling
validates static contracts and generates that integration; a source-version
check against the actual root belongs at the upgrade boundary.

## Normal execution completes conversion inside installation

For a conversion that fits the IC's entire upgrade budget, the generated
`canister_post_upgrade` restores/checks the expected source, invokes the
root's typed conversion and returns only after publishing the complete new root.
The IC can pause and resume that synchronous Wasm computation across rounds.
No custom async executor or application-visible migration phase is necessary.
Any failure traps the installation, so the old code and application state
remain usable.

This corrects an overly strong inference in our earlier design: large enough to
need more than one execution slice does not mean large enough to require
separate application maintenance messages. DTS's total budget and a per-slice
budget are different. Explicit resumable migration remains a separate mode for
work exceeding the whole upgrade's limits or for intentionally staged policies;
it should not define every application's everyday authoring experience.

Activation and physical reclamation are separate engine phases. Ordinary
installation finishes both before returning. Shared objects adopted into V2
remain alive. Store uses explicit reference/disposal accounting, not general
Rust garbage collection. Typed migration cleanup binds the compiled source,
target and plan identities, but does not decode old application payloads or
invoke the converter. The generic resource reclaimer likewise needs no old
application decoder.

## Implemented actor lifecycle

The actor places `#[cdk_rsx::root(...)]` on `pub mod memory;` in `root/mod.rs`.
It selects `memory::current` and generates initialization, pre-upgrade,
post-upgrade, allocator integration and scoped `root::read`/`root::with` access.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

The driver loops the bounded migration engine inside one synchronous
installation: eight copy items and 64 KiB of logical encoding work per internal
step, followed by physical reclamation in sixteen-unit write scopes. These
scopes finalize ownership and access; Store has no undo journal or savepoint. The generated
hook returns only after conversion, activation, job cleanup and reclamation
complete. Any error traps installation; the IC rolls back earlier successful
internal scopes together with executable replacement. Native callers that
merely return `Err` do not have this enclosing rollback guarantee.

IC deterministic time slicing can suspend this synchronous work across rounds.
Other replicated calls wait until installation succeeds or fails; nonreplicated
queries may observe the older certified snapshot. No partial conversion is
published. Internal scopes do not replenish the finite whole-install
instruction budget. Source-plus-target storage, per-item work and the fixed
1-GiB runtime allocator remain limits. Exceeding installation
limits fails the upgrade; there is no automatic public staged fallback. An
install-only write mode is unnecessary for local rollback: IC execution already
provides the atomic boundary. Task and alias metadata still support conversion.

Upgrade requires `wasm_memory_persistence = keep` even for stable-heavy graphs,
because roots and allocator metadata are retained. The generated pre-upgrade
hook checks physical callback and executor quiescence. New startup reconstructs
transient services and optional runtime registrations after activating memory.
No application-authored lifecycle hooks or durable Rust futures are required.

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
`Module::update` performs up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.

## Root contract checking

`Codec::CONTRACT` and `OBJECT_CONTRACT` are 32-byte, domain-separated SHA-256
identities computed during compilation for wire and object representations.
Derives and typed collection handles recursively incorporate names, bounds,
reference depth and child contracts; `ModuleRef` includes its child revision.
The 104-byte root catalog checks `OBJECT_CONTRACT` beside compact
`SCHEMA` and explicit revision. Binding compares compiled constants with saved
bytes; no runtime schema hashing or object-graph scan occurs. This is a strong
digest, not mathematical collision freedom or proof of handwritten codec
correctness. Custom codecs, raw resource IDs and fixed library layouts remain
trusted declarations. Custom composites must propagate their child contracts.
Object resources also carry compact `OBJECT_SCHEMA`; migration alias checks
use their compiled schema identities. These checks remain distinct from the
root catalog's full object-contract digest.

## Qualification boundary

The test-only actor fixture converts a retained map and stable Cell, drops an
obsolete stable Blob, and burns more than 4.1 billion instructions inside a map
item converter after earlier internal steps. The harness observes paused
installation and queued updates, then checks the completed root. A late trap
after activation and cleanup must restore both physical arenas byte-for-byte
and the old executable. Fresh V2, same-version replacement, retry and wrong
source are separate checks. Executed results are recorded in
[verification](../docs/ver1/docs/verification.md).

Replica checkpoint restart is source-derived behavior; the ordinary DTS probe
does not establish restart behavior or full-scale memory limits. Current executed
qualification is recorded in the linked verification report, separately from
the pinned replica and Motoko investigations.
