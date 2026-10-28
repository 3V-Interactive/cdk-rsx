# Hylix validated allocation-header cache experiment

2026-10-27. Author: Hylix implementation lane. Isolated commit `545a561d225a730cdaaee9d286a00826a5a175fd`, stacked above optional scalar-admission commit `70c4a54`. The primary SDK, frozen R2 source and its captures were not edited. This lane ran pinned rustfmt directly and git diff --check; no Cargo, rustc, build, server or native/runtime test was executed.

Arena SHA-256: `4b63654dc1d5baaeba927ba3ac7b4ec0bc5422ba0f591b614e849c552c2699a4`.
Arena-prefix fixture SHA-256: `e2965e1f5d6bd16e3d617e01c1431daedd4bf1b5eb132967f44b37bc23bbe772`.

## Why this experiment exists

Root reports complete R2 A+B qualification still regressed RRts: 450.75 billion instructions, about 21.97% above control, 47.4 seconds versus 39 seconds and root p95 37.8 ms versus 28.2 ms. RRT was effectively unchanged apart from 2,941 instructions, with the same page and latency results. These remain root-owned reports for the rejected R2 source, not a performance claim for C or D.

Root reports C passed its focused 82-test cohort, the full SDK cohort (1,009 passed, ten ignored), the fixture gate and dependent RRT/RRts native cohorts. C's matched performance remains separate. D targets repeated admission even after descriptor writeback and scalar admission: a repeated live-block read can otherwise repeat descriptor identity/slot proof and object-header validation.

## Representation and bounded cost

D adds sixteen decoded Header entries keyed by the complete Block, including both offset and generation. Header retains its existing logical length, generation and class fields. A const assertion bounds the two cache arrays together at 2,048 bytes: at most 1,280 bytes for decoded descriptors and the remaining 768 for headers. RefCell controls, dirty mask, allocator and provider controls are separate; the actual target Arena layout and native allocation class remain root qualification work.

The direct index mixes the nonwrapping local counter with a folded protected descriptor ordinal derived from generation. It does not use only low payload-offset bits, which would collapse fixed 512-byte/4-KiB strides into one set. Full Block equality is required after indexing; a matching generation with a different offset is a miss. No HashMap, heap allocation, per-object persistent index or journal is added.

Only arena.rs and the existing arena_prefix test fixture changed. Saved descriptors, allocation headers, Block width, slab/extent layout and generation packing are unchanged. The production source policy changes normally with this implementation; no compatibility or migration path was added.

## Validity proof

The cache memoizes a fully admitted live allocation, rather than trusting an old in-band header. Its induction relies on the existing exclusive Memory contract and the complete Arena mutation surface:

1. A miss still checks the protected descriptor's current active incarnation, exact generation interval, class, slot geometry and capacity, then the complete live object header. Only successful admission installs that Header. The fused read_with miss performs those same checks before installing a cache entry.
2. A successful save_header writes the coherent live header first and only then installs the known Header. Allocation and in-place resize use that path. A failed write traps before publishing a new cached length/class/generation.
3. Only Arena mutates allocation headers. Ordinary payload writes, copies and Plain access validate their logical ranges, which exclude current object and protected descriptor headers. Stable capacity cannot shrink or change through another provider while Arena owns its exclusive capability.
4. Deallocate continues to use uncached allocation(), including canonical descriptor and object-header validation. After successful validation and read-only-mode rejection, it invalidates the exact full Block before changing any header, occupancy, list, slab or extent. Deterministic indexing gives a key only one possible cache slot; invalidation cannot leave another duplicate entry.
5. Every former live Block passes through that invalidation before a slab becomes empty. Therefore coalescing, descriptor retirement/reuse and class reassignment cannot leave a cached token from a former occupant. Reproducing its old header bytes inside a valid new payload cannot resurrect it: its cache entry is gone and a miss returns to protected canonical admission.
6. Counter sealing preserves existing live blocks; exhaustion replaces authority only after those blocks individually retire. Other allocations' counter advances and neighbor/list changes do not alter an existing live block's header or slot geometry.

This proof covers legitimate copied handles. It does not authorize arbitrary raw byte mutation of the provider through another capability. Such mutation violates Memory's existing unsafe exclusive-authority contract. Tests that deliberately corrupt saved bytes do so after extraction and reopen with fresh caches.

## Read, callback and frame behavior

header() serves a full-key hit without descriptor/object-header IO. read_with() validates the requested logical range with payload_address and lends exactly that payload span through WorkingSet.visit. This preserves current bounds, overflow and pin rules; a hit does not expand the callback slice or expose allocation metadata. Misses retain the full protected descriptor and object-header path.

Header lookup returns a Header copy and ends its RefCell loan before provider IO or the visitor. A fused miss installs its Header through a short loan before calling the visitor. Nested reads can replace a colliding entry while an unrelated payload segment remains pinned.

The cache can reflect coherent pending header writes within a writable frame. Successful frame finish flushes descriptor, anchor and object/payload bytes before the actor result returns. Ordinary returned errors retain the same commit behavior as before. Query and unwind discard clear all header entries along with descriptor/allocator caches. Provider extraction consumes Arena and drops the cache; a new open starts empty. A partial mutation failure still traps and requires whole-image IC/native-host restoration, without a local undo mechanism.

## Authored checks

Four private unit tests cover:

- Known-header hits without descriptor/object-header reads; full-key rejection of a manufactured wrong offset; same-class shrink/grow logical bounds and prefix preservation; exact-offset reuse with a different generation; cold misses performing both reads; and read-only resize trapping before the cached length changes.
- Reasonable distribution of fixed 4-KiB allocation keys and descriptors sixteen apart; invalidating an older token without clearing a different live token at the same header-cache index.
- Headers from two former slabs explicitly cached before retirement, then both slabs coalesced and a large valid payload filled with exact old live-header bytes. Old len/read/write/resize/deallocate/copy/read_with calls reject before and after reopen, while the replacement bytes remain unchanged.
- Nested same-index payload visitors with no header-cache loan held across callbacks, query-error discard without writes, and writable-frame unwind clearing pending headers/metadata before complete snapshot restoration.

Descriptor-cache-specific existing measurements now call admitted_class so a new header hit cannot hide the descriptor hit/collision behavior they are intended to test. The arena-prefix full-admission byte-fill case explicitly discards caches before each trial. Its repeated reads still assert no further backing IO, while a cached zero-length read now expects no object-header IO. Corrupt-header tests still reopen an image with empty caches and keep all rejection checks. Existing capped/coalescing, generation sealing, partial-failure, exact copy, high-address and mixed-class models remain required.

## Status

D is committed, formatted, diff-clean and frozen for root native checks, source peer review and canonical performance qualification. The active IC reviewer reported no mutation-surface blocker in the design and received the final commit/hash for coded review. No instruction, latency, page or native-pass result for D is claimed here. No further experiment is authorized before D is measured.

## Completed root-owned native checkpoint

Read the completed root logs after the D freeze:

- `logs/hylix-header-native.log`: 86 passed, zero failed or ignored. SHA-256 `e453877758295559c0504d2a64db3e2642d9ac0f32c2584a2553591a4a30bec2`.
- `logs/sdk-header-final-native.log`: 1,013 passed, zero failed, ten ignored. SHA-256 `6bc98f12f2f443daea544b4a073fe1a16eb7dba91f679c7017343e86d820393d`.

D required no native fixture or compiler fixes after its isolated commit. The IC reviewer completed coded review at the exact D arena hash and reported no blocker, verifying the full key and invalidation order, canonical free admission, save-after-persist installation, complete miss checks, callback-loan release and query/unwind clearing. The pinned review is in `reviews/optimized-source.md`.

The implementation lane only read these test logs; root executed the tests. Complete matching-target lifecycle and performance/capacity qualification remain separate. Source is still frozen with no further experiment or product edit by this lane.
