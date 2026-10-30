# Retained packet geometry — 30 October 2026

This lane starts from harness `4287cf9c` and SDK
`74b4e6c93212dd927525aeb70a293509b557fb8d` in complete, independent Git
worktrees at `playground/tripwire-opt-20261030/packets` and its `cdk-rsx/`.
Only the SDK compiler and Cargo registry caches are symlinked. The SDK source
remains unchanged.

The first candidate changes the ordinary retained payload chunk bound from
65,520 bytes to 4,048 bytes on wasm64. This is an allocation and lifetime
hypothesis, not a measured performance claim. It leaves the existing byte
carrier, append-only builder, frame descriptors and transport behavior intact.

## Actual allocator geometry

`SharedSlice<u8>` has a two-native-word allocation header, 16 bytes on wasm64.
Nyxus small allocations require a layout no larger than 16,384 bytes and
alignment no greater than 32 bytes. Allocations above that limit use complete
64 KiB page runs. The existing 65,520-byte payload plus owner header therefore
uses a complete page.
The actual existing capacity is `min(remaining_payload, 65_520)`, so packets
below the small-allocation threshold already use small slabs. Outer argument
sizes alone do not show which original chunks used direct page runs.

`platform/src/transient.rs` also reserves a 32-byte header in each small slab
span. Its size classes have a special stride immediately below powers of two;
`span_bytes` includes that header before rounding to the next power of two.

| Payload bytes | Complete shared allocation | Class stride | Slab span | Slots |
| --- | ---: | ---: | ---: | ---: |
| 4,048 | 4,064 | 4,064 | 8,192 | 2 |
| 4,080 | 4,096 | 4,096 | 16,384 | 3 |
| 16,336 | 16,352 | 16,352 | 16,384 | 1 |
| 16,368 | 16,384 | 16,384 | 32,768 | 1 |

The selected first bound is `4 * 1024 - 32 - 2 * size_of::<usize>()`.
Capacity still uses the smaller validated remaining payload size when possible.
A frame larger than the ordinary bound receives an exact-size allocation,
and a following empty frame cannot pin that jumbo owner. No frame is split.

Smaller slabs can share a Nyxus 64 KiB page with frame/origin/map metadata,
and completed portions can become reusable before the slowest frame in a large
packet completes. Conversely, smaller chunks allocate more shared owners and
may scatter differently. Allocation count, requested bytes, grown capacity and
charged first-touch regions are separate quantities.

The frozen selected Heavy16 trace has 2,428 `reactor_receive` requests and
28,724,008 argument bytes after subtracting the 15-byte method name from each
captured charged transmission size. Argument byte minimum/p50/p95/maximum is
72 / 11,518 / 28,905 / 45,223. Of these requests, 988 arguments are at most
4,048 bytes and 1,721 are at most 16,336 bytes. Arguments also contain descriptor
rows and headers, so these are only upper bounds on retained payload sizes;
they are not the actual allocation distribution. In particular, at least 988
receive calls already fit inside the first candidate's payload bound.
The source is the frozen `ae002304` selected run's raw trace shards under
`/dev/shm/tripwire-typed-heavy-20261030/inline2-results/`; transmission rows were
deduplicated by `(canister_id, sequence_number)`, and their summed argument
bytes match the published selected-run ledger.

The IC reviewer confirmed the actual class arithmetic. The frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`
charges 80,000 instructions for first access and another 80,000 for first dirty
per aligned 64 KiB region per physical execution. An 8 KiB slab span is not a
separate charged region. Complete matched Heavy16 results must select or reject
the candidate.

## Preserved boundaries

Only `CHUNK_BYTES` and its explanatory comment change. Authentication,
validated row geometry, per-frame prefix admission, instruction checks,
immutable exact bytes, shared rooted ownership, reader gates, retries,
physical callback accounting and queue/drop behavior use their original code.
The packet builder still copies bytes only after that frame's normal admission
check. Its unused capacity remains initialized zeros. No normal-heap owner,
journal, compatibility path, scalar-width restriction or new feature is added.

Existing native tests already cover exact ordinary/jumbo chunk boundaries,
empty spans, owner release as queued frames are consumed, all payload variants,
and unauthorized/duplicate/budget-rejected payloads remaining unread. These
tests will be rerun with the new bound once this lane owns the shared target.

## Status

- Source: one transport constant/comment change; SDK unchanged.
- Frozen candidate: harness `1e523c3a4157117ced1e14b09c94435d43e65766`.
- `git diff --check`: passed.
- Changed transport module `rustfmt --check`: passed.
- Independent IC/ownership source review: passed. The reviewer checked the
  exact one-constant diff, copy-after-admission ordering, append/publication
  checks, jumbo-frame isolation and actual 4,064-byte stride arithmetic.
- Locked offline full dependency metadata: passed.
- Reactor with Tripwire: all 60 unit tests and five documentation tests passed
  on the frozen source, including chunk owner/drop, refusal, reader restoration
  and exact retry-byte tests. See [receipt](native-gate.json),
  [log](native-reactor-tripwire.log) and [exact patch](candidate-4048.patch).
- Shared target lease returned directly to the encoding lane after the gate;
  this lane started no canonical build or server.
- Canonical build and complete Heavy16: **REJECTED** by the root-owned matched
  run: 83,294,601,418 instructions, an increase of 599,091,409 (+0.7245%);
  included page instructions rose by 605,920,000 and charged cycles by
  1,198,182,818. Work, traffic, calls, latency and grown memory matched exactly.
  Receive added 219,360,000 page instructions and transport replies added
  392,400,000. See the [independent comparison](../review/packets-matched-comparison.json).
- Failed measured layout: the 4,048-byte candidate remains frozen at `1e523c3a`.
  The 4,080/16,368 alternatives were rejected
  as inefficient span geometry before implementation; neither is a measured run.

No 16,336-byte follow-up was run after the smaller chunk's page regression.
The separate [split-owner experiment](../packets-owner/README.md) instead keeps
the baseline chunk bound and tests ownership placement. Inline payloads would
enlarge current field descriptors and incoming map entries and require a new
carrier contract; no inline carrier was added without evidence that its
extra representation work would pay for itself.
