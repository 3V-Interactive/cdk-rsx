# Round 7: compact immutable admission

Baseline: `cf3cede10a7d253714afdfe66b6c6769ceaaffb4`, ordinary benchmark run
[`2026-10-17-055802`](../../archive/benchmarks/results/2026-10-17-055802/merged/summary.csv).
This shared Store change was selected after source review, 115 passing native
executions and the standalone ordinary screen
[`2026-10-17-113939`](../../archive/benchmarks/results/2026-10-17-113939/merged/summary.csv).
That one-trial screen covers all 13 families at three sizes and both placements,
separately from the Hash and sequence algorithm changes. Repeated combined
performance and lifecycle qualification remain pending.

## Remaining cost and selected mechanism

At 100,000 records the ordinary Map `len` body is 95,279 retained or 96,296 stable
instructions; its inner operation is 10,389 or 11,083. That approximately 85,000
instruction difference includes actor admission, scope/cache setup and teardown,
the SDK lease and transient memory traffic. It is not a measured bill for
redundant validation alone.

A normal immutable actor call admits the catalog first, then the child module
and collection. Read's descriptor cache has one inline entry; subsequent distinct
resources use its existing BTreeMap. Every cached value in the baseline retains the
complete mutable `Descriptor`, including allocator lists, graph links and lifecycle
bookkeeping that an immutable Read never consumes.

Only four fields are used after Read admission: `ResourceMeta`, placement, inbound
reference count and compiled reference depth. The candidate retains these in a
private `ReadDescriptor`. It still loads and decodes the full persisted descriptor
and executes the same Store identity, resource incarnation, owner, active-state
and placement checks before constructing that value. Write continues to use the
complete Descriptor because its state can change.

The matched ordinary Wasms confirm the smaller transient representation. Cache
copy widths change from 280 to 112 bytes, and corresponding tail copies from 272
to 104. The emitted descriptor BTree leaf allocation falls from 3,448 to 1,600
bytes; internal nodes fall from 3,544 to 1,696. No persisted descriptor size changes.

| Emitted helper frame | Baseline bytes | Candidate bytes |
| --- | ---: | ---: |
| `Read::meta` | 880 | 560 |
| Block admission | 928 | 640 |
| Bounded block lending | 944 | 640 |
| Fixed-object lending | 800 | 464 |
| Descriptor-cache insertion | 1,552 | 704 |

Independent Map and NodeStore inspections on both placements agree on these
reductions. The smaller representation does not remove every temporary copy:
block admission and bounded reads each contain two static 152-byte cold copies
where the baseline had one; metadata drops from three to one and object lending
from two to zero. These are emitted static sites, not dynamic execution counts.
The hash-checked receipts are under
[`compact-read-map-retained.json`](../2026-10-17-round7/wasm/compact-read-map-retained.json),
with the four-artifact comparison and interpretation in the
[Wasm record](2026-10-17-round7-wasm.md).

The candidate also removes Read's identity check before the cache lookup. The
cache key is the complete `ResourceId`, including Store identity and incarnation;
a hit therefore cannot confuse another namespace or reused slot. The immutable
scope fixes Store and owner and forbids mutation. A miss still calls
`Store::descriptor`, which already performs that same identity check.

No backing read is eliminated or narrowed. No payload cache, new cache policy,
persisted field, schema change, API or application configuration is introduced.
The measured benefit is consistent with smaller transient values and reduced
admission overhead; it does not establish removal of a fixed IC tracking-region
charge. The existing exact-current-root proof
retains its full root identity and placement facts. Cache borrows still end
before arbitrary decoding or callbacks.

## Other findings and boundaries

The previous round's admitted-root proof removed two live-bitmap requests from
both Map and HashMap. Map's measured stable point lookup saved about 80,000 more
instructions than HashMap, consistent with HashMap still reading its module
object and tree root within one 4 KiB source page. No instrumented charge site was
observed. The
[Round 6 IC record](2026-10-17-round6-ic.md) preserves the exact traces and matched
measurements; those addresses are fixture-specific.

Generic root placement is not a trivial alignment hint in the current allocator.
Arena data starts at 512 modulo 4,096. Increasing a buddy allocation's order
aligns relative to that arena, not the physical source page, and does not ensure
that a root avoids bytes read from adjacent allocations. A real isolation policy
would need a representation or geometry change and a measured space tradeoff.
It is not part of this experiment; the new Hash representation may itself change
the relevant read ranges.

The SDK still moves its resident Store out of and back into its TLS option under
the execution lease. Catalog admission occupies Read's first inline cache entry
even when its saved revision matches. These are source observations, not measured
bottlenecks or implemented changes. This round does not add alternate lifetime
paths or bypass current catalog revision checks.

## Frozen experiment

Source is under
[`experiments/2026-10-17-round7/access`](../2026-10-17-round7/access).
The patch SHA256 is
`f90fd23da7fca35271f8a51b0704d481c25a62ff0a1fe3ec20e37a37e96a1212`.
Independent review confirmed full miss validation, complete cache identity,
immutable authority, preserved root facts and unchanged callback borrow scopes.
The focused test and existing authority suite passed 115 native executions,
including cache spill/eviction, foreign namespaces, wrong owners, stale resource
identities, object/root admission and lifecycle checks. The exact source and test
hashes and executable evidence are preserved in the
[candidate receipt](../../archive/artifacts/2026-10-17-round7/access/candidate.json) and
[native execution record](../../archive/artifacts/2026-10-17-round7/access/native-execution.json).

## Standalone result and remaining regressions

The [complete comparison](../../archive/artifacts/2026-10-17-round7/access/comparison/summary.json)
contains 2,940 matched cases, one candidate trial against three frozen baseline
trials. This is an exploratory screen, not established candidate repetition.

| Measured interval | Improved | Unchanged | Regressed |
| --- | ---: | ---: | ---: |
| Body | 1,841 | 1,080 | 19 |
| Inner operation | 1,833 | 1,080 | 27 |

For example, stable Map single lookup at 100,000 entries changes from 115,179 to
112,618 body instructions (−2.2235%), and stable HashMap lookup from 186,180 to
183,855 (−1.2488%). Stable Map `len` changes from 96,296 to 94,538 body instructions
and from 11,083 to 9,852 in the inner operation. These are the measured intervals;
they do not include the entire replicated call or prove that scope cost vanished.

All [27 body-or-inner regressions](../../archive/artifacts/2026-10-17-round7/access/comparison/regressions.csv)
remain visible, including eight cases where the body improves but the inner
operation regresses. The largest body percentage regression is stable NodeStore
`scan-pages-256` at 100,000 entries: 151,882,053 to 152,280,597 (+0.26240%). The
largest inner percentage regression is stable Map `keys_range_rev_seek75_page32`
at 100,000 entries: 106,087 to 106,602 (+0.48545%), while its body improves by 266
instructions. Selection accepts those small measured tradeoffs; it does not
classify them as noise or remove them from the report.

All 177,696 available committed-memory comparisons are unchanged; 324 comparisons
are unavailable. These sampled committed metrics do not measure temporary heap
peaks. The emitted smaller cache allocation is separate evidence of transient
footprint. The selected composition still requires its own repeated benchmark
and lifecycle qualification; this standalone result does not qualify other
algorithm changes or their combination.
