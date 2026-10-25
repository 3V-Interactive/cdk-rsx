# Adapting mosup's memory-file convention to Rust

This note preserves the Motoko source investigation that informed the Rust
convention. It is not an audit of the current neighboring repositories. Current
Rust authoring and lifecycle rules are in [convention.md](../../convention.md).

Read-only source inspection identified three useful parts of that model:

1. A version owns the complete stored types and construction, while transient
   implementation code imports them.
2. A tiny facade selects one whole current namespace rather than duplicating
   declarations or listing every type individually.
3. A successor can use the previous version's types for explicit conversion;
   changing the facade itself never migrates stored state.

The mosup implementation in `takt/.mops/mosup@0.1.1/src/lib.mo` constructs a
target shell from the source and clears the source afterward. Its
`mo/mo_dules/mymod/memory/v2.mo` example imports the V1 contract for conversion.
The shop listing facade in
`takt/examples/fourcans/shop/rechain/reducers/listings/memory/lib.mo` selects
`V2.Mem`, and the owning reducer imports that namespace. Reactor's
`src/memory/v1.mo` owns its persisted library state; Rechain Reader V2 explicitly
anticipates a successor importing it to upgrade.

The Takt documentation inspected for this investigation was stricter in some places about keeping
conversions outside version files, while its memory comments and evolution
example permit previous-version representation conversions. For this Rust
design the user's requested convention resolves that choice: V2 may import
same-owner V1 types and own the complete typed memory conversion. The current
`UpgradePlan` layer supplies persisted traversal, activation and cleanup; version
files declare the conversion rather than implementing that lifecycle. Workflow/business policy,
remote-effect certainty and scheduling remain with the host. No Motoko
repository was changed.

Rust's `memory/mod.rs` can select `pub use v2 as current`. Application code imports
that namespace; V2 imports its exact V1 source and names its own target. These are compile-time
module bindings with no runtime overhead. Structural codecs and saved resource
identities remain unchanged when files/types move without representation changes.
Pure file moves preserve those identities; introducing a composed root
is an explicit new root representation, not just a path change. The shop also
exercises a child representation change: inventory V2 adds a
listing flag, converts stock Cells to add reservation state, and retains the
description handles. Root V2 adopts unchanged settings and adds stable pricing.

The existing kernel catalog/migration protocol supplies the durable equivalent
of the shell switch: construct and validate the replacement, activate its root
and generation atomically, then reclaim old resources in bounded steps. Dropping
a transient Rust handle does not change saved references. Removing the final
persistent attachment of an actor-owned resource schedules retirement at
write-scope finalization; the library maintains the retention graph and bounded
reclamation. Large map conversions resume in
batches through library-owned operations declared by the destination version; they are not hidden
in a constructor that scans all data. There is no standalone upgrade module or
separate transition file. Fresh installs call only the current constructor.

## Implemented application composition: one attached actor root

The later design choice, now implemented by the application examples, separates
logical memory modules from catalog roots. The actor root has its own `root/`
module and `root/memory/mod.rs`, `v1.rs` and a `v2.rs` when needed.
One actor root holds child memory records/handles and scalars. Its constructor
calls each selected child constructor in the same write scope. A child may be
instantiated repeatedly without naming or registering it. The current derive
uses structural codecs without per-type family/version annotations; each complete
boundary derives `MemoryContract` to infer its revision and validate its contract. Registration occurs
only when an application explicitly calls the `Module` catalog API. See the
later [structural-schema findings](structural-schemas.md).

Source inspection confirms the existing codecs support ordinary nested records
and typed `Cell`/`Map` handles under one kernel owner. `MigrationWrite` implements
`StoreWrite`, allowing a root conversion to pass its existing capability to child
helpers. Inline children require no separate descriptor. The hybrid layer adds
`ModuleRef` when a child record needs independent storage placement and revision
checks. Child updates inherit their saved placement within the same write scope.
Logical business isolation still comes from private services and typed views
rather than a separate kernel owner for each child.

Frozen actor versions must import exact frozen child versions. A child `current`
alias is appropriate for live composition, but would silently mutate an old
parent contract if used in its persisted field types. Child schema changes
propagate through enclosing records and typed collection handles. Changed map
value codecs require explicit reconstruction; exact unchanged handles can be
adopted. Merely changing a Rust alias cannot reinterpret persisted bytes.

The shop upgrade uses one composed root plan with one final activation. A changed
child owns its typed converter and declares map replacements with `rebuild_map`;
the root supplies the shared `UpgradeContext` and replaces the inventory child
through `upgrade_module`, retaining its placement. The library persists task metadata
and traversal progress. Children do not begin nested Store write scopes or catalog
migrations. Ordinary writes through the actor root, including unchanged siblings,
remain frozen during resumable copying. Source resources stay immutable until
cutover; the migration cleanup requests deferred disposal of the obsolete root
graph and superseded resources while preserving live aliases. Small conversions can
instead execute and publish in one write scope through the same plan; rollback
belongs to the IC execution boundary, not a Store journal.

The typed helper supports dynamically discovered map-contained child work,
tracked constructors and Cell conversion. Persistent frames resume active
ancestry; an identity map preserves shared replacements across entries and
reopen. Map continuation keys have a compile-time 512-byte bound. Root/entry
conversion functions must remain bounded, but there is no global 128-declaration
table. Custom collection traversal and domain validation still use the low-level
engine. The shop root delegates inventory conversion, preserves settings/name,
and adds pricing without an application-written cursor or second full-map scan.
Root V1 is intentionally deployed by the default shop binary; revision-two selects
V2 and completes conversion and cleanup inside the generated installation hook.
There is no public maintenance phase in the ordinary Shop API. See
[upgrade authoring](upgrade-authoring.md).

Workflow and world each have an outer V1 root pinning their exact child contract;
quickstart owns its map directly in `root/memory/v1.rs`. The IC backend fixture
intentionally keeps independent counter/scores roots. Existing benchmark and IC
artifacts remain evidence for their recorded source snapshots, not new
measurements of the application refactor.

During the original investigation the Muck skill was consulted, but the installed
executable could not run. Those findings came from direct source inspection, not
a successful Muck convention check. Rust validation uses compilation and the executable
example/migration tests.

See [the adopted convention](../docs/memory-conventions.md) and
[the current whitepaper](../design/kernel.md).
