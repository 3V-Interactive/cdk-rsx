# General single-upgrade migration design

Design review before runtime changes, 2 November 2026. This replaces the initial
same-table-order and unchanged-reference restriction. It proposes one synchronous
owner conversion, relying on IC upgrade execution/time slicing and rollback.
There is no application continuation state machine, await, journal or published
partially migrated database.

## Selected model

Describe each target table with `from::<OldTable, _>(mapper)`, `New` or `Seed`.
The actions occur in target table order. Their static type proves the selected
old table belongs to the source database; compile-time metadata rejects using
one old table twice. Old tables not selected by any action are dropped through
their existing owning attachments after successful conversion. New tables start
empty by default; Seed provides a checked TableSink for deterministic owner-local
initialization. Seed rows can satisfy new nonnullable references from converted
rows in the same upgrade. Table types and positions may change, and target order need not match
source order. Primary IDs are preserved by each row mapper.

The target relation graph is independent of the source graph. All target table
rows, validation and unique indexes are built first. Then the library traverses
the complete new owner-local table tuple and validates every target FK against
the new tables. Only after that succeeds does the SDK finish/publish conversion
and retire unused source attachments. New/dropped/retargeted nullable relations,
changed delete policies and table reordering therefore need no old-fact equality
rule. A missing target or duplicate target key traps the complete upgrade.

Each table conversion consumes only its own source memory and the explicit
mapper. Row mappers do not read siblings. Cross-table checking is a separate
integrity-owner phase, delegating through its new child attachment interfaces;
it never opens arbitrary sibling private Data or an independent Store frame.
This distinguishes domain-level final validation from making a child converter's
result depend on the order of sibling conversions.

## Ownership and execution choices

- Reindex moves the unchanged primary representation intact and rebuilds new
  indexes using one streamed row traversal. It does not clone whole rows, collect
  all keys or compare source and target FK facts.
- Recode constructs explicit target inputs from borrowed old rows. It supports
  engine changes and noncloneable rows, but copying a nested payload is explicit
  mapper work. After the streamed pass, the source's actual primary ownership is
  retired exactly once by an engine-specific adapter.
- NativeValues consumes native rows and returns target native rows. Ordinary
  Rust field moves preserve unchanged nested Nyxus allocations without copying.
- HylixValues consumes scoped Owned source rows and returns scoped Owned target
  rows using the same Owners brand. It uses the SDK's `transform::values` to keep
  primary keys/count/order and build balanced target nodes in one pass. Handwritten
  OwnedRecord converters can move unchanged nested fields, retire removed fields
  and construct added fields without cloning or adopting decoded aliases.
- Cross-engine Recode requires the actual target engine's ownership input and
  correctly installed providers. One Resources argument describes the supported
  stable authority, not an implicit transfer between independent allocators.
- Seed validates rows and primary/secondary uniqueness immediately. Its FK
  checks are deferred until all target tables exist. The callback receives no
  raw State or sibling service capability.

All mapper/code/configuration semantics are explicit frozen source inputs. A
mapper may construct its target value and use its owning sink; it may not read
other services, clocks or external state, schedule effects or mutate unrelated
memory. Rust's closure type does not prove that authoring rule.

## Bounds and failure semantics

Validate schema/action shape at compilation. Before consuming any table, sum
source primary lengths using typed owner interfaces. No whole-database key list
is necessary. Bound target row traversals and declared relation-validation work
globally. Bounded reusable reference scratch accounts for temporary key facts;
backend tree-spine/decode workspace and mapper memory remain explicit additional
costs. These limits do not invent a multi-message migration protocol or override
the IC's actual upgrade instruction budget.

Every migration failure traps because the source Detached ticket is consumed.
Returning an ordinary Err would let a caller accidentally lose that ticket.
The IC restores the old program/state on failure; caught native panic requires
discarding or restoring the complete native image. No local rollback is claimed.

Target construction may temporarily own both source and target storage. Reindex
avoids rebuilding primary storage; HylixValues progressively releases old tree
nodes. General Recode can require source-plus-target capacity. Do not promise
constant stable space for an arbitrarily larger target representation.

## Adversarial acceptance

Test added/removed/reordered tables, each field-evolution route, changed FK
target/delete rule, relation addition/removal, missing target after construction,
late unique conflict, nullable values and target cycles. Require duplicate source
selection to fail compilation. Exercise dropping unused native/Hylix/Minima table
owners, source aliases becoming stale, wrong provider rejection and actual
populated upgrade trap rollback. Check nested payload identities and allocation
ledgers for owned-field transfers; compare Hylix bulk transformation against
equivalent pop/insert work before claiming performance. Native checks, actual IC
lifecycle, measured cost and source review remain separate evidence.

## Implementation review and native qualification

The implemented target-ordered mapper list follows this model. Eleven migration
integration tests pass with all engine features enabled. They cover reordered
tables; seeded and empty additions; dropping tables and relationships; changed
nullable facts and delete policy; field additions/removal/type changes; exact
native allocation moves; and a Hylix OwnedRecord conversion with identical
retained Blob descriptor, retirement of the removed field and an empty final
allocation ledger. Missing final targets, duplicate target keys, incomplete or
double row sinks, and global row/edge/scratch limits trap without publishing a
successful target. Boundary checks also cover the combined population of two
Seed actions and reservation of a mapped source's complete population before
mapper entry. These caught-native-panic tests check quarantine, not IC
rollback or an old image's recoverability.

The source review found no additional publication or ownership bypass. Sealed
mapper/actions cannot expose State or table attachment keys. Source selection
is checked statically, and final reference checks use the complete target
closure after conversion. Source aliases are invalidated by the SDK conversion,
not by an application repair phase.

Limits bound source population, target construction, validation visits and library
reference scratch. Seed and mapped-source actions share one target row budget;
excess rows reject before insertion or mapper entry. Final validation independently
checks the complete target population before publication. Mapper code, backend
workspace and allocator metadata remain
outside the logical scratch limit. The selected API preserves one source row's
identity per mapped target row; merge, split and source fanout are deliberately
absent. Actual populated IC upgrade rollback and instruction/memory measurements
remain separate acceptance work.
