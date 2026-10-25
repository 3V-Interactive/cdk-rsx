# Allocator metadata hot/cold variant

Base: frozen inline-cache candidate
`650d05ba78004b93d2db6baa7f3afd921524dec1`.
Branch: `experiment/db-layout-metadata-hot-cold-20261021`.
Worktree: `rrt/tmp/db-layout-20261021/worktrees/metadata-hot-cold`.
The original metadata worktree and source remain unchanged by this lane.

## Trigger and evidence

The parent reports that the original candidate passes complete Heavy16 at
536,259,108,689 instructions / 91 rounds, versus 551,179,449,765 / 93 for the
control, a 2.707% instruction reduction. It remains a viable component.

Its separate populated-map probe exposes a footprint tradeoff. The exact
219 committed update calls in the control and metadata `results.json` and
`trace.json.gz` report:

| Metric | Control | Inline cache | Delta |
| --- | ---: | ---: | ---: |
| Complete instructions | 492,812,972 | 506,601,290 | +13,788,318 |
| Exported heap page instructions | 333,600,000 | 347,280,000 | +13,680,000 |
| Heap accessed-region events | 2,348 | 2,417 | +69 |
| Heap dirty-region events | 1,822 | 1,924 | +102 |

The heap fee increase accounts for 99.21% of the instruction delta. No-op costs
and heap capacity match. The first lookup adds 160,076 instructions, of which
160,000 are exported heap fees. Its dirty ranges include heap regions `[50,53)`
instead of the control's `[50,52)`. These observations support a placement/touch
hypothesis; the trace does not attribute an address to an allocator field, and
does not prove which source operation causes the extra dirty region.

Raw parent evidence lives in the main checkout under
`rrt/tmp/db-layout-20261021/{control-probe-v2,metadata-probe}/`.
Control Wasm: `4c358c0d5931d09889ffbef327fd51bb123bc0a3b8496a4e4b182090aa4cff37`.
Inline Wasm: `e608c24f7ad2341b9b8a1acc85714e5bb055462b5721e8e5c84581bdf863ce8d`.

## One alternative

Move the 1,288-byte decoded allocator to a lazy `Box`. Keep only its optional
pointer and one dirty `u64` in Arena. The mask replaces the two flags formerly
inside the decoded cache: bits 0–52 identify changed classes, bit 63 identifies
the frontier/generation pair. Publication returns on a zero mask before touching
the cold cache. The native provider is 328 bytes versus 304 for its WorkingSet,
so the cache contributes only 24 bytes to the hot provider.

Format and open leave the cache absent. Open returns to its original 80-byte
fixed-anchor read. The first allocator/high-water access reads the 1,352-byte
used anchor and creates the box. Ordinary frames that only read or update
existing rows do not materialize allocator metadata. A clean box can survive
writable frames; query/unwind discard drops it and clears the hot mask together.
Provider extraction still rejects an active frame and drops all cache backing.

This retains the original candidate's publication ordering, exact generation
authority, LIFO reuse, stale-handle checks, ownership, bounds and stable authority.
Unscoped allocator mutations still publish synchronously. There is no stable
format or public API change, journal, migration or business-state heap authority.
No RRT/RRts behavior, work, retry or scheduling policy changes.

The extra allocation, indirection and eventual box release are real costs. With
one cache slot, the initial 100-allocation/34-free frame now fills the anchor
twice (initial lazy decode and final publication) instead of once, and still
writes it once. Subsequent allocation frames may reuse the clean decoded cache.
This variant is not assumed to improve complete work until measured.

## Focused verification

Both full `ver1` and `rrts` locked offline Cargo metadata resolutions pass.
All 59 stable native tests and four compile-fail doctests pass, plus the same
54 selected stable Collections/Store tests used for the original candidate.
The two new unit tests verify that existing-row frames never instantiate the
allocator cache, the provider stays compact, and query/discard clears the box
and hot mask together before committed frontier/free-list/generation reload.
Existing generation-exhaustion, mixed resize/reopen, stale-handle, bounds,
partial-persistence abort, frame finalization and backing-release tests pass.

Commands match [the original note](metadata.md#reproduction), using pinned
`ver1/tools/env.sh`, `CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target` and
the exclusive `native-b.lock`. Stable test build: 0.93 s. Consumer build: 7.02 s;
consumer tests: 7.85 s. Raw logs and dependency JSON are in the main checkout's
`rrt/tmp/db-layout-20261021/metadata-hot-cold/`.

The IC source review found no correctness blocker. It also identifies another
cost to measure: if lazy materialization follows open in the same execution,
open's 80-byte read has already touched the logical 4 KiB anchor page. The later
1,352-byte read may therefore use the native stable path. Stable API/page costs
must be counted alongside box allocation and heap placement.

No Wasm build or workload run was performed by this lane. The parent owns the
populated-probe comparison and Heavy16/lifecycle qualification.
