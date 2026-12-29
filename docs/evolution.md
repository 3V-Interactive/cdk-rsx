# Application evolution and canister upgrades

For the 0.1.5 SDK update, start with the
[app migration guide](../cdk-rsx/crates/cdk-rsx/docs/migrating-0.1.5.md).

Decide which releases and deployed state the application supports before
planning a migration. An application can change its public Wire schema, one
memory owner, a table schema, or the build underneath the whole root. Each
change has its own compatibility checks.

## Decide the application phase

**Prototype is the default for a new app.** Keep the normal owner layout,
including `memory/v1.rs`, and replace superseded declarations, Wire formats,
table schemas, and tests as the design changes. Reinstall disposable local
canisters when retained data or its contract can be discarded. Add a
predecessor, compatibility reader, or converter only for a supported release
or an explicit evolution exercise.

**Never reinstall one canister of a live fleet.** Its peers retain requests,
receipts and operation identities that the reinstalled member would lose.
Upgrade members in place. If the intent is to discard all state, stop the
fleet and reset it as a whole.

**The developer decides when the app enters production.** Confirm the
production status of an actual deployment on ICP before choosing a
compatibility or reinstall path. While the status is unclear, preserve its
state and ask the user. Authorization for changes to a live canister is a
separate decision.

**Freeze the supported baseline at release.** Archive the installed prepared
Wasm and its build and source receipts, exact owner declarations and
interpretation inputs, and the shipped Wire descriptor, generated client and
its runtime files. Record which installed releases, clients and peers still
have support. Design later changes from those real baselines.

For an evolution experiment, tell the agent which case is under test.
Simulate the production decision locally by freezing a V1 artifact and
client, installing and populating V1, and then changing the supported V2
contract. Keep that compatibility obligation within the experiment.
[App trial method](../research/experiments/2026-11-28-ai-agent-app-trials/app-trials.md#trial-method)

## Five dimensions

| Dimension | What must stay compatible | How to evolve it |
| --- | --- | --- |
| **Public IC Wire interfaces** | The request and reply bytes that supported clients and peers can read, including fixed core fields and published tags. | Use the IC Wire evolution rules for tagged optional additions and other declared compatible changes. Exercise the supported old and new readers against real replies with new data present. [Wire evolution](../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md) |
| **Versioned module memory** | Each supported owner's complete `memory/vN.rs` contract, the exact child versions it owns, and the source and configuration that determine persisted meaning. | Reopen unchanged owners. Give changed owners a new version and a typed conversion. Keep frozen declarations pinned to exact child versions and let active services use `memory::current`. [Store authoring](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#owner-folders-and-versions) · [Owner conversion](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#convert-within-each-owner) |
| **Installed canister and retained memory** | The saved root catalog must match the prepared successor's current catalog or one of its exact declared predecessors. | Use the canonical prepared Wasm and an admitted enhanced orthogonal persistence KEEP upgrade. Test a populated source, admission, conversion if needed, and rollback on rejection. [Installed check](#what-the-installed-upgrade-checks) · [Store upgrade rules](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) |
| **SDK, runtime and Rust** | The compiler, SDK, and runtime must agree on the representations and semantics used to read and write retained memory. | Use pinned builds. For a different fingerprint that preserves the invariant, use the existing build-time qualification workflow on the exact pair. Its approved identities cover selected implementation fingerprints. Actual layout and declared owner meaning remain checked. [Build compatibility](compatibility.md) |
| **Ashroot tables and indexes** | The owned row, primary key, index, relationship, and backend contracts of the installed database. | Reopen an identical schema during KEEP. For a changed schema, have the owner use `Reindex` to move compatible primary storage and rebuild indexes, or `Recode` to convert rows or engines. Validate relationships on the complete target before publication. [Ashroot migrations](../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#versions-and-migrations) |

A Wire-only response addition can leave the memory catalog unchanged. Adding
an Ashroot index can require an owner conversion while the old Wire client
keeps working. A Rust or SDK change can alter the compiler or implementation
class even when both app contracts are unchanged. Check each affected
dimension. If an owner retains interpreted Wire bytes, include the relevant
Wire and schema contract in that owner's persisted meaning.
[Persisted interpretation inputs](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#contract-admission)

## Pending work and history

An app that retains workflows, peer messages, or a verifiable log also
freezes the contracts those owners use to resume and replay work.

| Contract | What to check |
| --- | --- |
| Takt definitions and execution state | Rebind supported installed definitions and route new work to the new one, or convert explicitly supported states. Preserve execution IDs and deadlines. [Workflow evolution](../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md) |
| Reactor delivery and reader capability | Check the durable addresses, saved retry bytes, and physical callback boundary independently of the peer DTO schema. [Reactor upgrade guidance](../cdk-rsx/crates/cdk-rsx-reactor/README.md#author-bounded-replies-and-events) |
| Rechain records and projections | Verify the same original history and certified tip across archive boundaries. Exercise older projections with actual new fields and kinds. [Record family evolution](../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md) |

For an [action dispatched from Takt](orchestration.md#dispatch-an-action-from-takt),
test both boundaries together. Resume an eligible execution with its
original identity and show that an already accepted action cannot append
again. Replay old record bytes through the supported rule versions from
the agreed initial state. Compare business selectors and indexes, varying
local preferences. Prepared plans live for one synchronous turn. A change
to the plan alone does not describe the compatibility of stored rows,
record bytes or workflow progress.

## What the installed upgrade checks

An application has one typed Store root. Its owning child slots and child
maps describe the attached persistent module tree. The canonical SDK builds
a SHA-256 root catalog digest from that closure. It represents actual target
layouts and ownership edges, retained carrier and codec contracts, frozen
declarations and interpretation inputs, compiler and kernel policies, and
the selected root policies. It is a fingerprint of the storage contract.
[Catalog implementation](../cdk-rsx/crates/cdk-rsx-store/src/catalog.rs)

1. The old canister runs its upgrade checks and clean teardown. Use the
   root's lifecycle callbacks to enforce its supported pending-work boundary
   and physical callback quiescence. Controllers can call the generated
   `set_dispatch_paused(true)` on the installed image and wait for its SDK
   callbacks to retire while the canister stays Running. Owner-specific
   admission still runs before teardown.
   With `wasm_memory_persistence: opt keep`, the IC stages the new code and
   retains Wasm main memory along with stable memory.
   [Dispatch control](../cdk-rsx/crates/cdk-rsx/docs/dispatch.md) ·
   [Lifecycle and pending work](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#lifecycle-and-pending-work)
2. The prepared successor checks the fixed bootstrap and the clean-teardown
   marker, then resets and replays its statics. Its generated admission hook
   reads the saved digest from the fixed metadata and compares it with
   its compiled catalogs. This happens before Store opens saved application
   pointers. No match traps with `root catalog rejected`.
   [Startup transformer](../cdk-rsx/crates/cdk-rsx-wasm/src/lib.rs) ·
   [Generated root admission](../cdk-rsx/crates/cdk-rsx-macros/src/root.rs)
3. After admission, restore reopens the current root or selects the admitted
   predecessor and calls the typed converter. `Store::root_contract()` returns
   the retained root module's semantic contract tag and lets the application
   select the source version during this step. Owners convert only their
   own data or delegate opaque children to their owners.
   The generated root opens dispatch before invoking restore. Restore rebinds
   transient services after conversion.
   [Versioned restore example](../tests/canisters/ashroot-probe/src/root/mod.rs#L54)
4. After restore finishes and installs the target app, the generated root
   publishes the target catalog digest. The IC commits the upgrade as a
   whole. A failed KEEP preserves the old module, retained state, and dispatch
   pause. Use `set_dispatch_paused(false)` to resume manually if abandoning
   the upgrade. A downgrade needs the exact saved catalog and a supported path.
   [Installed admission and rollback probe](../tests/canisters/root-authoring-probe/README.md)

`previous` lists exact predecessor root types. The successor compiles their
catalogs using its selected compiler and root policies. Keep the supported
old owner files and their interpretation inputs, so the compiled expected
source matches what was actually installed. The declaration admits an image
for restore. The owner converter performs the transformation.
[Predecessor declaration](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#contract-admission)

## SDK, runtime and Rust

Start with the same pinned compiler, target, profile and real build roots.
Even physical path remaps can change the compiler identity. When an
implementation change preserves the persisted invariant, the existing
qualifier verifies the artifact pair, runs native and installed lifecycle
checks in quarantine, and lets a reviewer approve exact implementation
identities. The compiled root still checks the retained contract at
startup. Owner versions support application conversions. A different
allocator, Store directory or native heap invariant needs a separate
migration design. Memory32 and memory64 use different KEEP profiles.
[Compiler and runtime qualification](compatibility.md) ·
[Kernel and allocator boundary](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#kernel-and-allocator-freeze-boundary)
