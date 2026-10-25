# Selected stable instruction-cost improvements

The goal is fewer complete metered instructions, approaching native retained
RRT. Fewer layers are useful only when they reduce that cost. Stable-specific
buffering, metadata and batching remain when their savings exceed their costs.

Selected main source 2718742cd50e5e5ee940e5bc4bbf55438b95c82f, canonical Wasm b230329b62bbe742f5362a390f09ccb228d09a46ab40ab5ee795d23fc7f8e0fa, passes complete unchanged
Heavy16 and all five composed application lifecycle checks. Results include
ordinary certified publication/maintenance; they exclude observer queries,
aborted DTS entries and scheduler-only accounting. Page fees are included.

| Complete Heavy16 | Instructions | Rounds | Fleet heap / stable capacity |
| --- | ---: | ---: | ---: |
| Starting stable control | 1,132,909,046,630 | 179 | 269,484,032 / 324,927,488 B |
| Selected stable | 745,060,274,341 | 123 | 269,484,032 / 288,620,544 B |
| Qualified retained control | 105,264,735,031 | 49 | 269,484,032 / 0 B |

Stable uses **34.2348% fewer instructions** than this round's starting
control, but still **7.0780 times** the qualified retained control. This
is not stable/retained parity. Selected stable admission-to-completion latency
p50/p95/max is 53.4/67.2/69.6 s.
Capacity is grown logical memory, not live allocation or resident RAM.

All variants use 16 canisters, 18,000 admitted roots plus 1,200 children,
594,000 visits, 202,800 attempts, 180,000 endpoint messages, 360,000 frames,
27,600 blocks and 1,024 verified typed block samples. All seven workflow JSON
inputs and public Wire contracts match. There are zero traps, rejects or
reoffered frames. The fixed 500M cooperative budget remains; finalization may
exceed it slightly, so this is not a hard 500M per-message limit.

This workload primarily exercises workflows, coordination and transport; its
reducers use counter-style business state. It does not measure multi-gigabyte
business ledgers or establish performance for every collection workload.

## Selected changes

- One transient decoded module record per Store frame, published once when dirty.
  Every guard still takes the real module loan. Retirement/conversion consumes
  its current buffered value; forgotten guards reject before publication.
- Typed nonowning snapshots and owning-edge identities replace Codec round trips
  and encoded comparisons. Actual sharing and displaced-edge retirement remain.
- Byte slices materialize once; exact durable Reactor request bodies are shared.
  Cold payload/shared-record caches use transient Box pointers, reducing large
  native temporary moves without persisting a pointer or cache.
- Queue prefix windows/retirement and Vec moves reuse bounded provider reads.
  Takt's small sparse live-node sets use sorted stable Vecs with one initial row.
  Collection row field reads avoid decoding unrelated row fields; the first
  buffered module access still decodes its complete record. Normal liveness/
  extent checks remain. Collections choose their windows; the arena does not prefetch.
- Encoding and fused arena reads initialize only the actual bounded workspace
  prefix, before forming initialized slices. Neither lends an uninitialized tail.
- Reactor receive edits a peer once per bounded batch. System counter checks
  remain per fresh frame, and loans end before scheduler/wake/user callbacks.
  Actual wasm64 low/partial-budget tests verify prefixes and unchanged suffixes.
- Empty stable module records receive a distinct initialized minimum allocation.
  This fixes NULL-key cache aliasing. Nonempty constructor bytes are unchanged;
  Cell already had this invariant and needs no production change.

## Selection and evidence limits

Individual savings are not additive. Each lane report preserves its exact paired
control. Full-4KiB-zero encoding and compact packed descriptors were rejected on
instructions. The small node-only parent-edit helper won 0.50% in its combined
worktree, but lost 0.12435% against A in the actual main checkout before the empty
record fix. Its production code and tests were removed. The two B artifacts have
identical normalized source/configuration but different bytes; the cause of their
performance difference was not isolated. Final selection uses the actual main
binary, not the more favorable worktree result.

Selected SDK Store/Stable/Collections tests pass 142 tests/doctests across
22 cohorts, with zero failed/ignored. The selected non-helper RRts code
passed 182 native tests plus five doctests before the final empty-record change;
its nonempty behavior is covered again by this actual workload/lifecycle.
The new empty-record branch has focused native regression/source-review evidence,
including simultaneous independent guards, same-owner exclusion, retirement,
conversion, reuse, zero padding and reopen. No actual-IC zero-record endpoint is
claimed. Dependency test cohorts overlap; these are not a unique workspace total.

The frame-buffering SDK additionally passes twelve earlier actual-IC artifacts:
SDK3, root4, stable10k7, million-row sliced conversion1 and fresh restoration
digests. The million conversion uses 3,198,604,082 bracketed /3,219,517,694 complete
post-upgrade instructions in two default install slices, with unchanged
331,643,072-byte frontier and exact subsequent KEEP. Those frozen probe contracts
are separate from the selected Fourcans binary and its five lifecycle checks.
General pending asynchronous upgrades, compiler changes and heap independence
are not qualified. Retained kernel anchors remain an intentional requirement.

Retained regression control 5d5fb059 uses 105,264,735,031 instructions /49 rounds,
+0.00277673% versus 105,261,812,195, with unchanged latency/memory and lifecycle5.
This measures shared frame support at its frozen source, not a new complete
native-RRT build after every stable-only change.

Heap page tracking contributes 49,298,000,000 instructions to the selected total.
The remainder includes stable page fees, API/copy charges, codecs and other Wasm;
it must not be called pure computation. The older detailed diagnostic perturbs
its own turn cost by 24.84%, so its category percentages are not transferred to
this uninstrumented result. The next source-backed opportunity is narrower Map
key/value spans plus an operation-scoped validated read capability; see
[next-layout.md](next-layout.md), not a promised speedup or unchecked byte API.

## Reproduction

Source the pinned ver1/tools/env.sh. Build with rrts/tools/build.py --app fourcans
and a fresh output, locked offline dependencies and checksum freshness. Run
rrt/tools/run-heavy.py against the selected manifest with shared pinned API42653.
It fixes the original 16-canister/rate1000/30-round/600ms/1024-item/500M-budget/
4096-concurrency/40-callback/1.9MB/same-topology/complete-tracing flags and verifies
before/after sources. Use the existing typed fourcans-lifecycle.mjs for lifecycle5.
Pinned PocketIC16.1.0 SHA1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c,
client0.16.1 and core6.1.0. Raw artifacts/traces stay gitignored under
rrt/tmp/stable-round3/selected; the compact receipt pins exact commands/artifacts.

Source/build/trace hashes and measurements were independently audited by the IC
research lane. All mutation, ownership, late-trap rollback, startup admission and
upgrade guarantees remain scoped to the recorded tests. No allocator-wide cache,
local journal, legacy reader, omitted workload or relaxed limit was introduced.
