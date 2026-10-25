# IC review: 1 GiB runtime heap

2026-10-18. Read-only review of baseline `73c0d814` and the selected profile,
including the final actual qualification below. SDK source is
wasm64 only. This changes transient capacity, not Rust heap persistence.

## Layout and startup

Reserve a 1-GiB runtime address interval beginning at `STATIC_LIMIT = 2 MiB`,
followed by retained storage, within the existing 6-GiB linear-memory maximum.
Keep the 32-KiB codec partition at the same beginning for locality. Allocator
headers, rounding, the compact partition and the protected bootstrap reduce
usable ordinary capacity; a full 1-GiB individual allocation is not promised.

The existing immutable bootstrap is at 16 MiB. Enlarging the runtime interval
must not let ordinary allocations overwrite it. The selected design has two
ordinary arenas: low general storage ends at 16 MiB and high general storage
starts 64 bytes afterward. Each arena owns its own terminal extent. The upper
arena is initialized only on its first allocation; even its header stays
untouched while unused. Free/realloc route by origin, and failed same-arena
growth can copy into the other general arena without resetting any ownership.

The derived 288-bin / five-word bitmap and split initialization were reviewed.
Compile-time capacity and bitmap bounds cover u32 tags and u8 summary shifts.
Each arena retains the original allocation/free/coalescing algorithm. Native
sparse tests cover high offsets and preserve the bootstrap gap through ordinary
allocation, cross-arena realloc, failure, free/reuse and reconstruction.

On KEEP, the wrapper must read and compare the fixed bootstrap before any reset
or Rust startup. A changed retained base and bumped `PLATFORM_FORMAT` reject old
geometry at the old readable address. No legacy conversion is needed. Reset only
the bounded static/stack interval `[0, STATIC_LIMIT)` and replay validated data;
reset allocator roots with those statics. Old runtime payloads may remain
unreachable. Reconstructed allocator headers must establish all metadata it reads;
ordinary allocation returns uninitialized storage and zeroed allocation must
explicitly initialize its requested bytes. Never infer that reused memory is
zero because newly grown Wasm pages are zero.

The integrated source was reviewed with the bootstrap/data split: all retained
payload addressing and maximum length now start exactly at 1026 MiB, while
anchor initialization, length updates and guard loads use 16 MiB. CodecHeap
translates the reserved offset into disjoint lower/upper ranges. Guard ordering,
static data bounds and the two-MiB reset agree with this design. No source
boundary blocker was found.

The initial rejected design used a permanent allocated block around the anchor.
Its leading free extent became an interior-bin block, so splitting it updated
the permanent block's predecessor size at `16 MiB - 4`. Source review identified
this new far metadata write before measurement. The selected split arenas remove
that path and restore the low arena's original terminal geometry. The rejected
screen is retained separately; keeping allocation beginnings unchanged was not
itself evidence of unchanged locality or instruction cost.

## Pinned IC constraints

The local read-only IC checkout is `/srv/shared/ic`, revision
`60344996b38c27481445fb45b8f4372cb2673768`; it does not contain the PocketIC
release revision. Local code locates implementation paths; the links below pin
actual PocketIC 16 revision `fc21803c3c3a8dd452b3b58b959751c41fecb89c`
(server SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`).

- The default canister `wasm_memory_limit` is
  [3 GiB](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/execution_environment.rs#L155).
  A 6-GiB declared maximum does not raise that setting. A retained base just
  above 1 GiB leaves about 2 GiB below the default limit; accessing more requires
  suitable canister settings and subnet capacity.
- [`try_grow_wasm_memory`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L3341)
  accounts the complete growth size and checks effective memory limits, subnet
  memory and cycle/reservation constraints. Sparse untouched pages avoid eager
  guest writes, not linear-memory size accounting. Opening retained storage at
  the high boundary necessarily exposes at least that much logical main memory.
- Application limits are
  [40B instructions/update, 5B/query, 300B/install and 2B/slice](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L16).
  The same file sets memory overhead to 5,000 per 4-KiB OS page. Deterministic
  tracking groups these into 64-KiB regions and charges access and first dirtying
  to the execution counter. Covering every byte of 1 GiB can therefore consume
  billions of instructions; reserving it does not imply accessing every byte.
- Bulk memory operations have
  [byte-length metering before the operation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L1193).
  One huge fill/copy should not be treated as a cooperative application chunking
  mechanism. Populate and verify large data in bounded earlier committed calls.
- The configured
  [1-GiB dirty-page threshold](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/embedders.rs#L75)
  triggers a separate-slice copying optimization
  [after successful execution](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L655).
  It is not a 1-GiB hard main-memory limit. The 2-GiB ordinary and 8-GiB upgrade
  access/dirty bounds in that configuration specifically govern stable memory.

KEEP also has an earlier IC compatibility check:
[`Hypervisor::validate_wasm_memory`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/hypervisor.rs#L292)
requires preserved logical memory to be at least the new module's declared
minimum. A small old-profile canister therefore fails with a contract violation
before entering the new bootstrap guard. That proves IC rejection, not execution
of our guard. The separate guard test needs an exact old artifact with sufficient
committed sparse memory, then an incompatible-profile trap before clearing and
proof that its old state/module remain usable.

Canister snapshots retain logical size separately from page-map contents
([`PageMemory`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/canister_state/canister_snapshots.rs#L171)).
Snapshot creation clones that map. Page-map
[delta persistence](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/page_map.rs#L512)
writes changed pages, and clean copies clone storage rather than iterating over
the full logical capacity. A sparse one-GiB address span is consequently not
itself a dense one-GiB snapshot payload. Monitor actual allocated disk blocks,
including checkpoint/overlay files, and avoid diagnostic full-heap exports.

## Required actual evidence

Keep matched complete-wrapper app comparisons separate from capacity testing.
Report the larger main-memory reservation as capacity, not live heap bytes or
a leak; do not subtract a state-dependent no-op. Startup must show no full-GiB
fill/scan in source and actual small-call/upgrade instruction behavior.

The focused IC fixture should cover fully initialized 100-MiB owned data in
bounded calls, async suspension with the established explicit peer gate,
competing allocations, compact/general query discard and late-trap rollback,
realloc/copy with complete content checks, and free/reuse. A separate sparse
800–900-MiB raw or `MaybeUninit` allocation tests high bins/offsets without an
uninitialized `Vec<u8>` or an eager GiB fill. Check zeroed allocation after reuse
and KEEP. Use changed actual V1/V2 Wasms, preserve root state, rebuild transient
ownership and prove fresh writes. An exact old-geometry artifact must reject
before clearing, leaving old module/root/transient state and continued writes
usable. No performance, fault-count or lifecycle acceptance is inferred before
those receipts are audited.

## Matched application result

The selected [split packet](bench-split/README.md) passed an independent raw
audit: all 327 source inputs agree before/build/run; all 12 original/observed
artifact and receipt files match recorded lengths and SHA-256; all 432 measured
intervals / 3,852 business calls have exact observer sum/count/no-op deltas,
matched actions, outcomes, setup and affected state. Size-100
original-versus-observed identity and owned-server cleanup also pass.

Against the previous selected codec32 artifacts, complete-endpoint instructions
summed across all actual measured calls change from 6,328,895,406 to
6,329,334,894 (+0.00694415%). This weights a 32-call sequence by all 32 calls;
it is not the unweighted sum of per-call row means. The largest individual
case mean increase is +0.03002418%, or 344 instructions, stable checkout at
size 100. The independent upstream control is exactly unchanged. Three trials
repeat the same distributed inputs. Reported main-memory capacity increases
by 1,059,061,760 bytes for the new geometry; that is not live allocation size.

The [initial rejected packet](bench-initial-rejected/README.md) retains the
permanent-block design and its larger regressions. It was not silently replaced
inside the measured archive. The selected app matrix establishes small-call
performance for these typed workloads; it does not itself qualify large live
allocations or upgrades. Capacity/lifecycle receipts are separate below.

## Final actual IC qualification

The [qualification packet](qualification-final/qualification.json) and
[runtime result](qualification-final/runtime-heap.json) pass independent audit.
All 35 host/artifact input hashes and 386 source entries agree before/build/run
and match current files. Three current actual Wasm artifacts match their hashes;
both async revisions declare memory64, the 6-GiB maximum, format 2, fixed
16-MiB bootstrap, 1026-MiB retained base and two-MiB reset. The re-run
[codec lifecycle](qualification-final/codec.json) uses those same async hashes.

The runtime fixture fully initializes and verifies 100 MiB through bounded
committed updates, holds it across an explicitly gated real callback, tests
competing allocation/query/trap rollback, and forces a move to 120-MiB capacity.
All original bytes and the later filled tail are verified. After changed-binary
KEEP, transient ownership is empty and the retained root survives. A zeroed
100-MiB allocation reuses the actual old dirty address range and every byte is
checked. Release/reuse and a second KEEP preserve the bootstrap.

The 900-MiB allocation test keeps Vec length zero, initializing and reading only
its first/last spare-capacity cells through volatile operations. It records
943,718,400 bytes of capacity and checksum `0xAB9E`. This proves allocation and
high endpoint access, not 900 MiB of initialized data. A separate current-profile
raw adapter fixture verifies sparse absolute and backend-relative 4-GiB boundary
markers (absolute address 5,370,871,931), rollback, KEEP and fresh writes; its
physical capacity is 5,370,937,344. It does not populate that range densely.

Two exact archived controls distinguish rejection layers. The small old async
image fails the IC minimum-memory precondition; old module/root/live pin/capacity
and continued writes survive. An old raw-memory image already grown sparsely
above 4 GiB passes that size precondition and traps at the incompatible fixed
bootstrap, retaining its module, root/live heap, high marker, capacity and
continued writes. That old raw module has no pre-upgrade hook, so this is not an
old-hook trap mistaken for the new guard. No old image was modified or migrated.

The [native receipt](native-final.json) separately records 1,517 Rust test
executions in 275 groups, including repeated configurations, zero failures and
three ignored tests, plus its listed tooling/compile gates. Native checks do not
replace the actual IC results above. No remaining IC, source-safety or
measurement blocker was found for the selected split profile within these
explicit qualification limits.
