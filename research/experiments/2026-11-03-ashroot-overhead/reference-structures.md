# Reference structures for Ashroot overhead measurements

3 November 2026. Source inspection only; no benchmark or optimization result is
claimed here. Read against Newstack `a055647635638f0fbf2822fb9f9cae0348d824c6`
and SDK `51f050bae1ea43114c95bd21010355bf67163220`.

The reference should answer two questions separately: does Ashroot issue the
necessary structural operations efficiently, and is its chosen representation
itself unnecessarily expensive? A handwritten copy of Ashroot's current sequence
cannot answer the second question.

## What “minimum” means

For a general ordered primary table with four independent non-unique ordered
indexes, inserting a fresh row must publish one primary entry and four derived
entries. That is **five logical insertions**, not five node writes or five known
instruction costs. Tree height, key width, comparisons, node splits, allocator
work, provider access and ownership change their actual costs. An implementation
can combine an existence test and insertion in one search; counting them as two
necessary independent searches would build avoidable overhead into the baseline.

The logical update floor, for the existing separate-index representation, is:

| Case | Necessary logical mutations |
| --- | --- |
| Insert, four present non-unique projections | One primary insertion + four index insertions |
| Replace, all four keys change | One primary replacement + four old-entry removals + four new-entry insertions |
| Replace, one key changes | One primary replacement + one index removal + one index insertion |
| Replace, projections unchanged | One primary replacement; zero index mutations |
| Remove, four present projections | One primary removal + four index removals |
| Missing/duplicate/refused operation | Zero persistent mutations |

Sparse projections contribute only when present. A non-null foreign index is
also a reverse ordered entry, so count it once as an index mutation, plus the
required parent validation. A uniqueness test can be part of the index insertion
search if the representation exposes a safe delayed commit; it is not inherently
a second full traversal. Multiple identical parent facts need only one existence
answer logically, although computing/reusing that fact also costs work.

These are representation-conditioned bounds. A globally optimal dynamic data
structure cannot be established from five method calls: point lookup, ordered
pagination, updates, ownership, density and memory all impose tradeoffs. Publish
the bound, actual primitive counts and measured reference together.

## Three comparable measurements

Use one static schema/case corpus and three explicit measurements:

1. **Structural floor:** a prepared successful operation's necessary collection
   work, including real allocation, encode/decode, disposal and persistent writes.
   Its inputs/state satisfy the named preconditions. It is a component cost, not
   a complete replacement for an adversarial-input database API.
2. **Direct reference:** handwritten, best-known code preserving the complete
   public operation, refusal, bounded-work and ownership contract. Use the best
   available primitive sequence, rather than copying the current adapters.
3. **Ashroot:** the same inputs, projections, output and final state through the
   public API.

Then show `reference − floor` as required validation/contract work plus any
remaining reference limitations, and `Ashroot − reference` as the measured gap.
Do not automatically call either difference pure overhead: page boundaries,
layout and collection history can change interactions. Measure the complete
five-insertion composition as well as its individual primary/index components;
summing five isolated microbenchmarks need not reproduce a combined execution.

The direct reference should initially retain the same owner/module boundary and
physical representation as Ashroot. Add a separate best-structure alternative
when the representation can improve. This keeps a flattened single-module
reference from silently attributing module layout and ownership-admission costs
to generic dispatch alone. A common empty Store/frame endpoint identifies fixed
envelope cost; retain whole-call instructions and page charges as primary data.

The existing [manual probe](../../../tests/canisters/ashroot-probe/src/fleet/manual.rs)
is historical control evidence, not this ideal reference. It shares Ashroot's
planner and clears rows individually. Reusing those choices as the minimum
would hide planner and bulk-clear opportunities.

## Reference algorithms by operation

| Operation family | Best-known direct structure/algorithm to measure |
| --- | --- |
| `len`, `is_empty` | Stored collection count; no row scan or decode |
| Primary presence | One primary key search; Minima additionally validates its live slot identity/header; no row-value codec |
| Point read / `with_row` | One primary search, one selected-row decode where required, mapper only on the requested row |
| Primary range / `scan_keys` | Seek once, advance one cursor; keys-only paths do not fetch Minima payloads or decode unrelated Hylix values |
| Primary `rows` / `visit_rows` | Seek once, advance the primary cursor and map each visited row once; stop on the exact bound/error |
| Secondary `first` / entries / scan | Seek an exact key or range once, then advance the ordered index; no primary join unless requested |
| `index_rows` | One secondary range seek/stream plus one primary row access per returned ID for the current non-covering representation |
| `lookup` | Caller-order point accesses, including duplicate IDs and missing rows; consume the input iterator only as requested |
| Fresh insert | Establish vacancy, validate candidate/unique/FK facts, commit one primary and only present derived entries; no old row-value decode is necessary on a duplicate if key identity decides the refusal |
| Replace/upsert/update factory | Obtain the existing row once, derive old/new keys once, preflight changed facts, commit only changed index entries and one actual replacement |
| Prefix batch | Reuse the gate/resources, apply the scalar contract to each consumed item, preserve exact first failure and caller suffix; do not treat this as all-or-nothing bulk loading |
| Restrict remove | Resolve the root and relevant reverse indexes, refuse on the first relevant dependent under the declared behavior, without persistent mutation |
| Cascade / multi-root delete | Discover each distinct deleted identity once, inspect each admitted incoming edge once, then remove each primary and its projected entries once |
| SetNull | Group edits by affected row, construct/validate the complete candidate once, test final uniqueness across affected and unaffected rows, remove changed old keys before publishing changed new keys |
| `clear_table` | Relationship-aware deletion unless source-known topology proves a whole-table reset equivalent; other tables' references must still obey Restrict/Cascade/SetNull |
| `clear_all` | Preflight counts/limits, retire each complete private primary/index owner; no per-row search, key vector or deletion graph is needed when the whole closed domain disappears |
| `atomic` | The same direct writes plus error-to-trap control; no journal, overlay or second commit pass |
| Reindex/migration | Transfer admissible owners, build target rows/indexes with the best construction algorithm, then validate the complete target graph and retire discarded source owners within one upgrade |

An unchanged projection is not proof that replacing an owning row is a no-op.
The supplied new owner must be installed and the displaced owner retired exactly
once. Measure “unchanged indexes” separately from a proposed identical-scalar-row
elision. The latter needs an applicable equality contract, not an assumption that
all rows are Copy or that equal payload bytes imply interchangeable owners.

For prefix batches, a failed item's owned input is consumed/disposed according
to the existing scalar/batch contract; the remaining iterator suffix stays with
the caller. A single-check bulk algorithm that changes this behavior is a
different API and must have its own case.

Reference conformance must include the less-visible cases: duplicate supplied
delete roots still consume examined-root budget; cycles/diamonds affect each row
once; unchanged foreign projections do not require another parent lookup in an
already consistent database; a new self-reference to the candidate ID is valid
without searching an absent old row. Preserve zero-budget and logical-byte
admission behavior for each API, along with missing-row and stale-slot refusals.
`clear_all` and relationship-aware deletion have different contracts and cannot
be substituted merely because a particular healthy fixture happens to be empty
or have no incoming edges.

## Nyxus: native ordered carriers

Current [native storage](../../../ashroot/src/backend/native.rs) uses SDK Nyxus
Map/Set. The [SDK carrier](https://github.com/Neutrinomic/cdk-rsx/blob/51f050bae1ea43114c95bd21010355bf67163220/ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs)
delegates to `BTreeMap`/`BTreeSet` with the Nyxus allocator and exposes their APIs
through `Deref`/`DerefMut`.

For unconstrained or cross-table-only schemas, a direct reference can split the
primary and index fields, retain a primary `VacantEntry`/`OccupiedEntry`, perform
index and foreign-table preflight, then insert/replace through that entry. This
uses one primary traversal rather than Ashroot's current read followed by put.
The direct reference must use Nyxus allocation and real owning row disposal;
an ordinary heap table is not an admissible persistent control.

There is an important limit: a live mutable entry prevents another read of the
**same primary map**. Self-FKs to another ID, or validation routed back through a
table's live write guard, therefore need a different path. The ordinary
unconstrained entry floor is not automatically a general one-walk checked-write
API. Preserve expected rejection/error precedence as well: eagerly checking a
self-FK before discovering a duplicate can add work and change which error wins.
A general prepared-position facility would need a reviewed synchronous validity
contract; do not introduce unsafe raw-node tokens merely to fit the floor.

For a unique ordered index, compare current `Set<(key, PK)>` with a direct
`Map<key, PK>`. The latter naturally exposes one owner per unique key and an
entry-based conflict/insertion search. Both can present the same sorted
`(key, PK)` read surface for unique keys. This is a representation alternative,
not a coordination-only comparison, and requires an explicit index rebuild when
changing an installed representation. Stage all expected refusals before mutating
any participating index, even when several unique maps have vacant entries.

### Sorted native migration: the pinned library's actual floor

The installed Rust source was inspected directly, rather than assuming current
public documentation matches the pinned compiler. This is Rust
`1.101.0-nightly`, commit `7df81381d027710708209f36b98d11b1c88f8d2e`, in
`nightly-2026-10-15-x86_64-unknown-linux-gnu`. The source prefix is
`cdk-rsx/ver1/.rustup/toolchains/<that-toolchain>/lib/rustlib/src/rust/library/alloc/src/collections/btree/`.

| Source file | SHA-256 | Relevant implementation |
| --- | --- | --- |
| `map.rs` | `005b82b60070cd46e3a3c5639fd3e907bdc533d53ba1a62f5d48716d78f42ff5` | Private sorted builder at 1716; FromIterator at 2559; Extend at 2575; upper bound at 3082; checked cursor insertion at 3570/3712 |
| `navigate.rs` | `3311ef2ffdc820bcbbd205b6cd089de834b658fa40ce0aa32239953c8a0a04e8` | `next_kv` at 387 climbs to ancestors until finding a next item or the root |
| `append.rs` | `5618e623b87728c9f88d80e55f12df282198d8ba1024109510610960b5f607b5` | Private `bulk_push` builds from sorted input and repairs the right border |

There are three materially different paths:

- The ordinary standard-library `BTreeMap<K,V>` FromIterator first collects an
  entire ordinary Vec, stable-sorts it, and invokes a private sorted builder with
  `Global`. Its temporary memory includes all key/value pairs and sort scratch.
  The builder itself is not public. A Global map cannot be relabeled into Nyxus.
- SDK Nyxus `Map::from_iter` uses `Map::new()` then `inner.extend`. The pinned
  generic-allocator Extend loops `insert(k,v)`. It does not use that Vec/sort
  builder, but it repeats ordinary root searches even on sorted input.
- The nightly `btree_cursors` feature exposes a safe mutable end cursor and
  checked `insert_before`. It works with the existing Nyxus allocator via the
  SDK carrier's DerefMut; no new node format, allocator cast or unsafe caller
  operation is necessary.

Ascending primary identities are already supplied by consuming a source native
Map. A candidate for NativeValues can hold the target's end cursor, perform the
same validation and fused index construction as its sink, then append through
that checked cursor. A source-level sketch, inside the existing migration bounds:

```rust,ignore
// Requires the pinned nightly feature(btree_cursors).
let rows = &mut target.rows;
let indexes = &mut target.indexes;
let mut tail = rows.upper_bound_mut::<N::Key>(Unbounded);
for (id, old) in source.rows {
    let row = convert(old)?;
    N::validate(&row)?;
    let delta = N::Indexes::prepare(
        indexes, id, None, Some(&row), &mut |_, _| Ok(true),
    )?;
    N::Indexes::commit(indexes, id, delta);
    tail.insert_before(id, row).map_err(|_| Error::Corrupt)?;
}
drop(tail);
```

This is research code, not a compiled change. Keep source-index retirement before
target growth, the real non-Clone row moves, count/budget checks and the final
complete target-FK pass. The migration mapper and index preparation cannot read
siblings or the partially built target. Thus the row cursor's mutable borrow is
compatible with separately borrowed index fields; this is not the self-FK entry
problem of normal online mutation. On a mapper/validation/insertion error, the
upgrade must trap; native callers discard the failed Store/provider image.
The primary-ID ordering does not imply ordering of score/composite/foreign index
keys. Those indexes still need ordinary insertion or their own sorted build;
sorting/staging projected `(key, PK)` entries has a real memory and instruction
cost. Do not append unsorted projections through the primary cursor argument.

The safe cursor does **not** establish a public linear-time bulk builder. At the
global end, checked insertion compares the previous key once, but also calls
`peek_next`. The latter calls `next_kv`, which follows rightmost ancestor links
all the way to the root to prove absence. It avoids repeated root key searching
and full-input staging, while retaining O(height) navigation per appended row
in this implementation. Splits also retain their ordinary costs. Measure it
against current insertion; do not call it amortized O(1) append overall or remove
the safety check with `insert_before_unchecked` to manufacture that result.

The aspirational structural floor is the pinned library's private sorted
`bulk_push` style: append along a right frontier with bounded tree state, no
full-input staging and no root search per row. The available safe-cursor path is
a practical best-known reference short of exposing such a reviewed allocator-
generic sorted builder. Hylix already has a separate balanced owning builder;
neither native candidate justifies replacing it.

## Hylix: offset B-tree and owning rows

The SDK [Map implementation](https://github.com/Neutrinomic/cdk-rsx/blob/51f050bae1ea43114c95bd21010355bf67163220/ver1/crates/cdk-rsx-collections/src/hylix/map.rs)
has key-only `contains_by`, ordinary get/edit, insert/remove and ordered cursors.
Its insertion path already searches once and retains only the leaf/split suffix;
replacement writes the fixed value in place and returns the displaced owner.
There is no exposed delayed/vacant-entry continuation for Ashroot preflight.

Current scalar Ashroot mutation reads the primary before calling insert again.
Current removal reads old projections and later calls remove, which searches and
decodes the removed owner. Count those traversals and value decodes explicitly.
A direct public-primitives reference may still need two traversals to preserve
all expected-error-before-mutation guarantees. Mark that as an SDK primitive
limitation rather than inflating the analytic floor. A future checked callback
or prepared-entry primitive is justified only by measured savings and a small
ownership/borrow contract; no provider loan may survive into unrelated writes.

Current Hylix `scan_keys` also iterates `(key, value)` ranges, and SDK `keys()`
maps a normal entry iterator. That iterator explicitly decodes the selected value
before yielding its key. A true key cursor would omit those value codecs while
retaining key/header/child validation and lower-bound seeking. Wide and owning
rows should expose this difference in counted tests; nested Blob bodies are not
copied by the existing descriptor decode. Release optimization may eliminate
some inert field loads, so count logical codec calls and measure actual release
instructions independently.

Use `contains_by` for identity-only FK checks. The SDK's existing `contains_key`
retains its ordinary value-read/validation behavior, so using it in the new
reference would deliberately reintroduce a measured avoidable decode. Primary
insert duplicate refusal can likewise use identity alone when that decides the
operation; replacement needs old data for projections and ownership.

Owning Hylix rows must use real branded inputs. Read snapshots have inert Drop
and cannot be adopted as owners. The reference must move unchanged Blob/String
children during conversion and retire displaced/removed owners once, with exact
provider and owner ledgers. Fixed descriptor decoding is not Blob-body copying;
measure both when the chosen operation actually touches a body.

## Minima: distinguish the current hybrid representation

Current [Minima rows](../../../ashroot/src/backend/minima.rs) consist of a retained
Nyxus ordered PK directory and a private `SlotArena<Row>`. Ordered indexes are
also the native ordered family. Thus a fresh insert costs directory work, stable
slot allocation/encoding, and index insertions. Calling it “one stable B-tree
insert” would misdescribe the implementation.

Current replacement preflight reads the directory and row slot; put reads the
directory again and `SlotArena::set` validates the slot header before writing.
Deletion similarly looks up a directory entry, removes the stable slot, then
removes the directory key. A direct reference can retain the resolved slot ID
while preflighting, provided collection/provider/live-generation checks retain
their required guarantees. Count directory traversals, slot-header reads, row
bytes, provider/root checks and workspace acquisitions separately.

The SDK [SlotArena](https://github.com/Neutrinomic/cdk-rsx/blob/51f050bae1ea43114c95bd21010355bf67163220/ver1/crates/cdk-rsx-collections-minima/src/slot_arena.rs)
already has `get_many`: addresses are ordered by slot index and each node group
is read as one span. It is a useful eager bulk reference. It cannot simply
replace lazy `lookup`, whose caller iterator is consumed only on `next()`.
Grouping future IDs can consume the caller suffix early and change first-error
behavior. The SDK grouped visitor also runs while its workspace/provider loan is
held; Ashroot releases those loans before app mappers to permit nested reads.
An explicit bounded slice/bulk operation can sort addresses and restore output
order, but its buffers, sorting and callback behavior must be included in cost.

Dense bounded logical IDs offer a distinct representation candidate: direct
addressing plus a live bitmap can replace the PK B-tree directory. This is only
an alternative for an explicitly admitted bounded key domain. Sparse arbitrary
PKs, ordered pagination, deletion/reuse and generation safety remain obligations.
The current exported frozen sorted/hash collections are not mutable table
controls; rebuilding a frozen structure per write changes the work dramatically.

## Other representation alternatives, with explicit boundaries

- A covering index avoids the primary join for fields already stored in its key
  or payload. It increases write/retirement/storage cost. Compare the same
  returned projection and disclose any duplicated payload and update cost.
- A fixed top-K heap may beat a complete sorted index for a restricted workload,
  but it does not supply arbitrary ordered ranges or cheap replacement of a
  deleted top element. It is not a drop-in full-index baseline.
- Hash lookup can suit point-only schemas; the current native SDK exports no
  HashMap. A retained, admitted hash representation would need its own exact
  ownership/lifecycle proof and ordered directory when existing PK range APIs
  remain required. Ordinary heap HashMap is not a persistent Nyxus substitute.
- For cascade planning, a dense bitmap can outperform a generic ordered visited
  set only when table/ID bounds are part of the admitted schema. Arbitrary keys
  require a valid sparse identity structure; do not compare bounded IDs against
  an unbounded contract or drop cycle/diamond deduplication.
- Bulk construction should exploit sorted streams where supported. Hylix's
  [owning values transform](https://github.com/Neutrinomic/cdk-rsx/blob/51f050bae1ea43114c95bd21010355bf67163220/ver1/crates/cdk-rsx-collections/src/hylix/transform.rs)
  already reads source nodes and writes balanced target nodes once. Replacing it
  with ordinary insertions just to fuse callbacks can lose that advantage.

## What to instrument and optimize first

Keep native instrumentation in a dedicated counted build, outside the production
fast path. Count comparisons/searches, traversed/decoded nodes, value codecs,
primary/index logical mutations, provider calls/bytes, row/body copies, allocation
and exact retirement. Instrumentation must not be the measured release path.
Use the same scenario/oracle to link counted behavior to fresh release IC runs.

The highest-value candidate gaps visible in current source are:

1. Scalar primary read followed by a second write search; duplicate-primary
   checks currently decode an old Hylix/Minima row even when identity suffices.
2. Hylix key-only scans routed through value-decoding entry iterators.
3. Minima's repeated PK-directory and slot resolution between preflight/commit.
4. Unique-index conflict range lookup followed by another insertion search;
   compare a map representation and safe entry continuation.
5. Delete planning scans all child tables' index metadata for every discovered
   row, then erase reads/projections again. Compare source-known incoming
   adjacency routing and compact prepared intent, with its real memory cost.
6. SetNull repeatedly partitions the intent list per table and builds temporary
   affected/key maps. A direct reference can bucket a sorted intent stream once,
   preserving grouped final uniqueness and nullable composition.
7. Migration/index construction uses ordinary target insertions in several
   paths. Compare sorted/balanced construction and direct owner transfer; retain
   final FK validation and single-upgrade atomic publication.

These are hypotheses, not measured recommendations. Promote an optimization only
after exact refusal/ownership/lifecycle oracles pass and the matched release
measurement demonstrates useful savings without shifting cost into hidden setup,
deferred cleanup, another call, skipped validation or retained memory.
