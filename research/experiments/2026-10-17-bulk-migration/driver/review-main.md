# Integrated source review

Read-only review of SDK source `5f90975`, compared with baseline `1eadee2`, on
18 October 2026. Main had advanced to `926dda8` during review, with no committed
`ver1` difference from `5f90975`; documentation/artifact work was also in progress.
No main file was edited, no build or test was run, and no final numerical
performance or unfinished qualification prose is approved by this review.

No source correctness blocker found within the following scope.

## Map and Set propagation

- `MapConversion` uses `SortedWriter`; `Map::copied` uses the same writer;
  `Set::copied` delegates to Map copying; whole Set union/intersection/difference
  use an ordered merge and that writer. Scoped methods delegate to these paths
  while retaining their existing placement behavior. Arbitrary-order construction,
  extension, key-changing transforms and writes into an existing paged target
  retain ordinary insertion, where sorted/unique output cannot be assumed.
- Every writer caller establishes strictly increasing output through its frozen
  source scan or key-only ordered merge. Equal Set keys select the receiver's
  representative once; source handles and reference-bearing keys retain normal
  ownership multiplicity. The writer remains crate-private, with no unchecked
  public sorted-input API.
- The writer retains new edges before buffering, uses existing allocation/save
  primitives, materializes the real full leaf before splitting, preserves the
  allocate-before-free payload growth sequence, and reloads locations after a
  repack. Right-spine splits retain the left ID, propagate the promoted separator,
  and carry the new right branch into the active spine. Finish writes the leaf,
  dirty branches and metadata before the engine saves its cursor/frame.
- Existing test sources cover empty sessions, compact/split boundaries, odd/wide
  geometry, heterogeneous payloads, exact addresses/capacity histories, public
  copies from nonascending sources, Set representative/reference behavior,
  reopens, and later growth/removal/refill. This review reads those tests; it
  does not substitute for their execution on the final source.

## Hash conversion and public batches

- The unchecked `UNIQUE=true` grouped path is private to a newly created,
  key-preserving conversion target. Frozen source traversal emits each saved key
  once. Alias reuse shares that one task/target rather than scheduling a second
  insertion stream. This proof depends on the existing engine's immutable source,
  private target and truthful frozen `StableHash` contract; public arbitrary input
  uses `UNIQUE=false` or the established inline point path.
- Source-entry locations live only in the current session. Reopening persists a
  logical key, reconstructs the scan after that key and rereads an active entry
  with `Entry=None`. The session's cached hash belongs to the current `next` item;
  active replay without such an item recomputes its stable hash. A budget-exhausted
  lookahead is discarded with the session and does not advance the saved cursor.
- `RebuildCollection::copy` invokes `finish` before either frame publication or
  completion validation. Thus a final partial 64-entry batch is persisted before
  its continuation. Nested output buffering and bookkeeping release occur in the
  same Store write scope: deferred finalization runs after the grouped flush has
  retained child targets. The explicit grouped-parent/nested-alias test covers
  this ordering, while collision conversion tests cover reopen with budgets 1/67.
- Public `extend_batch` owns its array before the bound writer borrow and checks
  its 64-entry count at compilation. Public duplicate handling preserves the first
  stored key representative and final Map value; Set duplicates publish no change
  and preserve cursor validity. Collision chains, in-place/growing replacement
  and reference retain-before-release use the existing representation/primitives.

## Store boundary and cleanup

The Store production diff is confined to allocation-group trim traversal. It
uses the existing invariant that group-local fragments stay below 64 KiB,
preserves descending class/list order, and never changes live allocation or
normal free/refill policy. No collection type or dependency, collection-specific
Store capability, persistent format, journal or runtime migration mode is added.
The earlier consuming prototypes are absent from the integrated SDK.

The public Map/module prose accurately distinguishes sorted key-preserving
operations from arbitrary-order helpers. The committed `5f90975` Hash guide
does not yet describe the new batch API; main's in-progress guide already has
the owned-array/count/duplicate description, so no duplicate edit is requested.

One nonblocking efficiency opportunity remains in `hash_map/bulk.rs`:
`GroupedWriter::finish` calls `flush`, which replaces its last pending Vec with
a newly allocated `Vec::with_capacity(64)` that is immediately dropped. A
replacement is useful for mid-session full batches, but not final flush. Empty
sessions also eagerly reserve a buffer. This is bounded installation-only work,
not ordinary point-operation overhead or a correctness defect. Removing it would
change source/heap history and requires a separately checked candidate; it is
not a reason to mutate the source underneath final qualification.

Approval limits: this is a source and authoring-contract review of the listed
paths. It does not establish final instruction costs, backing/heap footprints,
actual IC rollback, untested custom codecs/adapters or the validity of future
performance documentation.
