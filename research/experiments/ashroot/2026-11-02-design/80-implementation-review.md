# Implementation integrity review

Source review, 2 November 2026. This reviews the initial uncommitted Ashroot
implementation against SDK `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`.
It records findings and source fixes, not completed runtime qualification.
Root owns compilation, concrete catalog diagnosis and actual IC checks; this
review lane ran no builds or tests.

## Findings addressed

- **Lifecycle ownership:** the selected database memory privately owns the
  complete table-attachment tuple. Applications have no individual table key,
  raw ModuleRef, mutable State or ticket. Strong references stay within that
  database. Whole-domain retirement removes both sides together, so per-table
  nonempty Drop fences are unnecessary. This supersedes that initial proposal
  in `50-selected-design.md`; see `70-closed-ownership.md`.
- **Row immutability:** a borrowed `&Row` is insufficient for arbitrary Hylix
  data: `SharedCell::edit(&self)` can mutate under a write frame, including via
  aliases retained before insertion. `TableSpec` is now unsafe and explicitly
  certifies shared immutability, alias discipline and pure deterministic declared
  projections/validation. A truthful unsafe implementation is the trust boundary;
  `NyxusData`/`HylixValue`, Freeze or Sync alone would not establish it.
- **Primary extrema:** exact index ranges use `PrimaryKey::MIN/MAX`. Incorrect
  bounds can hide uniqueness conflicts or dependents. `PrimaryKey` is now unsafe
  in addition to the existing canonical resource-free Key contract.
- **Mutation closure:** built-in writes require an unforgeable Permit, private
  state and the database gate. No public mutable row, entry, index or clear
  shortcut was found. Custom Backend is already unsafe. Index Definition/Indexes
  currently live in a private module; exporting unrestricted implementations
  later would require sealing or an explicit unsafe integrity contract.
- **Clear bounds:** complete-domain clear originally collected all keys before
  testing the byte limit. It now derives a row cap from bytes before collection,
  accounting a conservative second key-record payload for table-local staging.
- **Physical reflection:** generic State fields with unresolved associated
  projections were replaced by a concrete `StoredState<Rows, IndexState>` carrier
  behind the State alias. Retained child groups now contain only
  `ChildSlot<ConcreteTableMemory>` and their tail; the schema phantom was removed.
  Transient Head dispatch recovers schemas through TableMemory. Concrete catalog
  acceptance is still a separate gate and was under diagnosis during this review.

The bounded deletion planner counts duplicate incoming entries and examined root
seeds as work, deduplicates planned identities, rejects dangling reverse entries,
and terminates defensively on cycles. Strict Restrict blocks an existing source
even if it is also planned for deletion. Its byte limit explicitly measures the
logical payload of plan plus visited row records, excluding allocator/node slack.
This strict relation policy supersedes the earlier proposed final-set policy in
`10-integrity-safety.md`.

## Migration review and fixes

Reviewed `src/migration.rs` uses closed, slot-wise child conversion. It preserves
each primary ID, requires exactly one target row from Recode, and compares sorted
outgoing `(target position, delete rule, key)` facts. Sparse absent foreign values
produce no fact; ordinary nonforeign indexes produce no FK fact. Separately,
`same_relations` compares declared per-slot relation multiplicity/targets/rules,
so a nullable relation is not silently dropped merely because every current row
has None. Schema CHECK verifies each table/index position and target type before
conversion. Per-row fact equality is an integrity check, not proof that two
application business concepts have identical meaning.

Reindex moves unchanged primary storage and rebuilds target indexes. Recode
constructs target-owned rows and removes source-owned rows after each successful
sink write. Hylix inputs must use actual Owned values, not inert decoded aliases.
`RowStorage::get` now lends the existing mutable Context to its callback, allowing
a mapper to reuse an initialized Minima workspace for target writes rather than
reborrow the same NodeBuffer through another RefCell loan.

Concrete migration fixes were applied in this lane:

1. Before reading source table storage, check source database health and match
   any retained Minima root against the supplied provider. A mismatched provider
   must not interpret source arena descriptors.
2. Construct target RootData from the verified Resources. Returning old RootData
   unchanged would omit a durable provider-root anchor when introducing Minima
   into a previously native database. Root metadata publication still occurs
   inside the existing checked owner conversion.
3. Public migrate now returns its target ticket directly and traps every error,
   including private preflight refusals. An ordinary Err could previously consume
   the source ticket and let a caller accidentally retire the database by
   swallowing that error. Native callers must discard/restore the failed complete
   Store snapshot; caught panic does not implement rollback.
4. Relation-shape compatibility is a forced const check, using fixed per-slot
   target/rule count matrices. Declared graph-shape errors no longer allocate a
   runtime comparison Vec or wait until conversion to reject.
5. Preflight charges every row's declared foreign projections across the whole
   database against Limits.edges, including sparse None projections. This is a
   conservative validation-work budget, rather than counting only present FK
   values or resetting the budget independently per table.

Global key collection also now caps rows using twice the RowId payload before
allocation, matching clear's conservative table-staging accounting. The global
collection verifies the whole database row count before any table is taken;
per-table mapper limits are not a substitute for that global check.

## Remaining constraints to resolve or document

- **Migration byte terminology:** current migration checks bound key-collection
  payload. Per-row old/new FK-fact Vecs, fixed index tuples, backend decode scratch
  and mapper allocations are additional. Either include library scratch in the
  budget, use bounded stack facts where appropriate, or document the narrower
  key-payload meaning. Arbitrary mapper memory/instruction use is not proved by
  a row-count limit.
- **Native late flush:** database begin/finish poisoning covers faults while a
  Database commit runs. Store frame-record/provider publication can fail later,
  after finish cleared the database flag. A caught outer-frame failure therefore
  cannot automatically be described as quarantined. Actual IC trap rollback is
  stronger; native callers need whole-snapshot restore or an explicit outer-frame
  quarantine contract for those failures.
- **Declared code during commit:** deletion recomputes stored rows' projections
  in Head::erase after graph planning. Correctness depends on the unsafe schema's
  pure deterministic projection contract. Do not describe this as running no
  projection code during commit. Any unexpected error there traps.
- **Cross-engine providers:** one migration Resources value supplies the stable
  authority. Reusing an old Minima root is supported by identity validation;
  copying between independent stable authorities is not implied.
- **Source recipes:** schema POLICY must capture the actual row/helper/order/null/
  configuration meaning. Private keys do not compensate for incomplete semantic
  recipes. Physical/encoded child recipes must be checked in concrete catalogs,
  especially opaque Minima fields and manual stable codecs.

## Decisive remaining tests

| Area | Required case |
| --- | --- |
| Public safety | Safe TableSpec/PrimaryKey implementations fail; raw state/permit/key/row-borrow escape fails |
| Nullable migration | None remains None; Some preserves target/rule/key; changing a present fact rejects |
| Graph migration | Compile-fail altered per-slot target/rule/multiplicity; equivalent renamed index order remains supported |
| Global bounds | Two tables individually fit but combined exceed rows/bytes/declared-FK work; exact boundary succeeds; None still counts |
| Migration failure ownership | Preflight refusal traps the complete parent conversion; no ordinary Err loses its consumed ticket |
| Provider identity | Wrong/missing old Minima provider rejects; native-to-Minima saves/reopens its root |
| Context reuse | Minima-to-Minima recode reuses one buffer without nested mutable provider loans |
| Sink correctness | Mapper stores zero/two rows or changes FK; target uniqueness conflict on a late row |
| Ownership | Reindex preserves primary allocations; Hylix recode retires every discarded owner exactly once |
| Failure boundary | Mid-conversion and late-frame faults separately; native poison/restore differs from IC rollback |
| Actual lifecycle | Populated two-image KEEP, wrong contract, rejected downgrade, trap rollback and fresh post-restore operations |

The existing key/planner/native test sources are useful evidence inputs. No
passing catalog, test count, target lifecycle or cost/size claim is made here.
