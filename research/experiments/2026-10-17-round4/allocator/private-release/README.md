# Reuse admitted private-pool control identities during release

Independent, unmeasured candidate against `c2ae4fa` / full benchmark `032600`.
It is separate from grouped prefix initialization. It adds no cache fields,
allocator format, transaction protocol or collection-specific Store path.

## Repeated work

`Write::release_private` admits the active resource and live slab, checks the
slot geometry/free bitmap, then calls `Store::block_in_storage` for the class
control on every released slot. This repeats the control's live-start read,
64-byte header read and ownership/incarnation decoding. A bounded collection
clear releases many slots from the same few classes.

`Write::pool_control`, used by allocation, already caches checked identities in
`private_pools: InlineCache<(ResourceId, stride), BlockId>`. The candidate reuses
exact matches in that existing scope-local cache. A release still admits its
active resource and slab and checks the current free bit before looking up the
control. No mutable control fields, slab state or free bitmap is cached.

## Lifetime proof

- The cache key includes the complete Store/resource identity and serial. Its
  value is the complete control BlockId, including incarnation. A stride match
  alone never authorizes a different control.
- `release_private` begins with current active-descriptor admission. Retirement
  rejects before a cache lookup; descriptor reuse changes its serial.
- Public block writes, public freeing and root installation reject promoted
  pool control blocks. The existing promotion tests exercise those boundaries.
- Shrinking a live pool releases only excess empty `POOL_SLAB` backings. Class
  controls remain live throughout the resource's active lifetime. Reclamation
  may free controls only after resource retirement, which blocks slot release.
- Allocation may add other classes, but cannot replace an existing class control.
  Cache eviction loses a reusable fact; it does not make another control valid.
  No callback or persistent mutation intervenes between active admission and use.

## Cold admission and initialization

A cache miss validates the independent live-start bit, then reads the 64-byte
header and 16-byte immutable magic/stride prefix together. Before interpreting
that prefix it checks incarnation, resource, control flag and exact 64-byte
payload length. These extra class checks are necessary to populate the same
cache used by allocation; a mere control flag would not establish its class.

The 80-byte preflight is within the grown minimum 256-byte backing extent;
a const assertion pins this bound. Reading the preflight does not expose bytes
as a public allocation. Only the checked control's initialized prefix is then
interpreted. The fused read avoids introducing a separate overlapping stable
read to establish the class. It does not establish an unconditional IC mapping
saving: preceding source-page and scratch history still matters.

A warm class hit avoids two backing reads (live byte and header). A cold release
reads 16 additional control bytes and performs class validation/cache insertion;
single-slot deletion can therefore cost more. Neither allocation geometry nor
committed memory statistics should change. Complete body, inner operation,
lookup controls and allocation/free mixes need actual IC measurement.

## Tests and measurement

`source.patch` and `tests.patch` are independently frozen with manifests. Pinned
formatting and patch applicability passed. No native/IC execution is claimed by
this authoring lane.

New unit tests cover exact control identity/class rejection, unchanged bitmap
on rejected controls, repeated release, retirement and descriptor reuse within
the same Write scope. The backing-access diagnostic in `group_allocation`
compares cold and warm class release without changing the production API.
Its counts are not IC instructions. Existing pool tests cover full/partial/empty
slabs, reuse, reclamation order, control promotion and public-access rejection.

Suggested native gate: Store unit tests plus `private_pool`, `group_allocation`,
`storage_access`, `storage_invariants`, `placement`, `storage_limits`, and relevant
collection mutation/reference suites. The ordinary IC screen should include
HashMap/HashSet/RadixMap/Deque/Bloom and Map controls, both placements, sizes 100
and 100,000, complete operation catalogs. Release-heavy cases establish the
intended benefit; cold single deletes and unrelated reads detect overhead.
Final acceptance requires combined three-trial and lifecycle/rollback gates.
