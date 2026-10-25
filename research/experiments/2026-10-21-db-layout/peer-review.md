# Source review of prefix and allocator metadata candidates

Reviewed `9570bd50` (selected prefix + inline metadata), `be3435f8` (prefix +
hot/cold metadata), and `a44164db` (fanout + prefix + hot/cold metadata) against
MAIN `8aa6f759`. No correctness blocker was identified. This is a source review;
actual IC rollback, upgrade/KEEP and protected persistent-heap RRT measurements
remain separate qualification gates.

* **Publication and retirement:** Store's `Context::finish` checks all loans,
  drains pending owners, then publishes buffered module records. Only after
  that closure returns does `using` call Arena finalization. Both metadata
  candidates publish dirty frontier/generation and bins before the final
  WorkingSet flush. Late retirements therefore update the same frame's metadata.
  Persistence failures abort; ordinary returned errors still finalize. Dirty
  eviction before final publication continues to rely on IC message rollback,
  with complete image restoration required of native failure hosts.
* **Generations and bounds:** generation overflow is checked before bin/growth
  mutation; every successful allocation receives the next global generation.
  Free reuse replaces its header, and normal access still validates live state,
  generation, class/capacity and logical length. Root persistence changes bytes
  56–72, disjoint from cached allocator fields. No new ownership table or opaque
  native pointer enters stable bytes.
* **Queries and teardown:** read frames always discard without flushing.
  Discard invalidates the inline decoded state, or drops the cold box and clears
  its hot mask together. Extraction still rejects active frames and releases
  WorkingSet backing. The cache introduces no TLS root or service attachment;
  provider destruction releases its fields when generated APP shutdown drops
  the Store before KEEP. Inline metadata has no extra backing allocation.
* **Packed prefixes:** header count is checked before calculating offsets.
  Live keys, values and branch children fit the fixed maximum node allocation;
  decoding and retirement ignore spare bytes. A point edit holds the mutable
  Map borrow plus its frame loan while using a count-dependent value offset,
  excluding structural changes before publication. The selected candidate
  changes neither fanout nor the Map carrier size. The fanout add-on retains
  odd capacity, a three-key large-codec minimum and a maximum capacity of 125.
* **Interpretation contract:** packed prefixes and changed fanout are
  incompatible Map interpretations. Existing source policy pins cover them in
  current root admission. Treat selection as the new prototype contract; do
  not add an old-format reader or silently reopen old bytes under a stale
  caller-supplied contract.

The persistent heap engine's collection algorithms are unchanged. Nevertheless,
Collections exports its stable module unconditionally and Store depends on the
stable crate, so these crates still compile for native targets and RRT. The
`COLLECTIONS_POLICY` build input includes stable `map.rs` and enters native RRT
root admission. Native RRT attaches no stable Arena, but artifact/catalog bytes
and code placement can change. Source isolation alone cannot establish exact
protected Heavy16 instruction equality; retain that actual artifact check.

Useful focused tests cover batched anchor publication across eviction/reopen,
discard and read-only rejection, exhausted generations, stale reuse, resize,
partial-persistence abort, packed live rows with inert spare bytes, corrupt node
headers, provider-pin release before retirement, split/rotation/merge/reopen,
owning transformations and Store orphan/module finalization.

Final SDK verification ran on actual MAIN with the six production/test files
byte-identical to `9570bd5066a10478bff68038bb03f0f7c6da761f`. All **158 native
tests and 30 doctests pass**, with zero failures or ignored tests. All 245 checked
SDK source/config files match their before-run hashes. The pinned native build
took 5.85 seconds; reported test execution totalled 8.30 seconds, with 14.66
seconds elapsed for the complete Cargo invocation. Logs and receipts are in
`rrt/tmp/db-layout-20261021/metadata/selected-main-sdk*`. No source code or tests
were edited for this final verification.

A small additional RRts common-library screen passes all nine tests, covering
stable carrier/cache ownership, reopen/retirement and source-policy rejection.
Its combined 447 SDK/RRts source/config hashes are unchanged. No broader RRts
suite or workload was rerun by this review lane.
