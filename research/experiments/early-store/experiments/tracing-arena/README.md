# Persistent tracing arena — isolated design experiment

This is research on replacing per-edge retain/release and outgoing ledgers with typed arena access and bounded tracing. It is not a supported Store implementation or a claim of Motoko parity. Production runtime files remain unchanged.

The intended public authoring model preserves opaque module memory, binding services once, ordinary service calls and explicit checked root upgrades. Scoped authority is internal. Private object links do not independently authorize access; a cached module/region anchor is checked at a command boundary. Constructors hold frame-local newborn loans until attachment or scope completion.

The initial mechanism prototype will state its implemented and omitted guarantees separately. Comparisons must include exactly the same logical work and complete cleanup; collection deferred beyond the interval is not a speedup. Retained hot data and a sparsely mapped 500 GiB stable domain are separate measured cases. A pointer-free blob is not scanned byte by byte.

Files: Reactor owns `src/arena.rs` and representation/access tests; SDK owns `src/gc.rs`, `src/trace.rs`, collector tests and this design. They share one allocator and heap. Takt independently evaluates unique module/region ownership as an outer lifetime model; IC and Motoko researchers review collector/barrier/KEEP obligations before shared interfaces are frozen.

## First native mechanism

Packed nonmoving payload chunks,8-byte private generation IDs, qualified module handles, one command's internal anchor admission, and typed read/edit loans replace per-object generic resource descriptors and per-edge counts/tries. The collector uses precise compiled offsets, an epoch, a grey frontier, a resumable pointer-word cursor, a dirty-source publication queue and bounded mark/sweep operations. A write to a partially scanned grey object causes replay before sweep; dirty work during sweep returns to marking before another free. Pointer-free blobs do not scan their payload bytes. Ordinary queries/KEEP have not been implemented by this native crate.

The focused gate passes 18 tests: aliases, unreachable cycles, partial-grey mutation, sweep mutation, stable root-slot removal, newborns, floating garbage needing another cycle, stale reuse, sole arena-bound collector ownership, direct wide access/alignment, module attachment aliases, an actual 257-element pointer/scalar array and a 1 MiB + 1 byte leaf blob. The array runs at one operation per step, preserves seven multiply referenced children and scans no scalar words. The blob reads zero child words and is fully reclaimed. Tests of a 500 GiB descriptor extent and a cursor beyond u32 are arithmetic-only; no 500 GiB stable backend was built.

The native churn comparison uses 64 logical slots, fresh leaf+head allocation per command, a shared immutable alias, scalar updates and reads. Current Store uses its retained Vec/Cell APIs, the arena uses typed pointer words, and ordinary Rust uses Box/Rc. Each arm clears all domain roots and includes complete final collection/drop. Five rotating fresh-process triplets per size give 30 processes, all with the same logical checksum.

| Commands | Current Store total | Tracing arena total | Ordinary heap total |
| --- | ---: | ---: | ---: |
| 1,000 | 17.244 ms | 0.443 ms | 0.036 ms |
| 10,000 | 166.583 ms | 3.782 ms | 0.269 ms |

These are native medians including setup, work and full final cleanup. At 10,000 commands the arena is 97.73% below Store and still 14.08 times ordinary heap. This isolates a promising representation/lifetime mechanism; it is not a matched persistent implementation or a Wasm prediction. The Store arm pays its existing graph admission and per-edge accounting; the arena omits the production obligations listed below.

Reported zero arena objects does not mean zero reserved memory: chunks, free bins and header capacity remain warm. Both sizes peak at 210 allocated slot records and retain 73,936 bytes of payload backing plus logical headers after collection. Store ends at its two kernel baseline resources, zero retired resources and 52,224 allocated bytes. These geometry columns measure different internal extents, not total malloc/RSS. The arena has 150/162 objects at the end of work, including unclassified garbage; final cleanup reaches zero in two/one additional cycles. The two cycles at 1,000 commands include floating garbage rather than dropping it from the interval.

Final source/build/run receipt and all raw churn rows are in [evidence](evidence/README.md). The guarded build used the pinned compiler, both Cargo content-freshness settings and 301 unchanged inputs. The release build took 4.57 seconds; tests and doctest compilation/execution took 7.23 seconds. Earlier development timings are superseded by the final frozen churn run.

The separate `hotmap` binary compares the same balanced search tree in arena, Cell and ordinary heap; NativeMap is a separately labelled alternative index. It includes wide scalar edits, owning byte bodies and full cleanup. Reactor's independently guarded matrix retains large-body losses as well as small-record wins. Its original artifact/source identity remains separate from the final churn gate.

## Not implemented or claimed

This is a native mechanism probe, **not a persistent IC Store**. Process-global generation minting, Rust-owned catalogs/frontiers and ordinary allocated chunks do not establish KEEP or stable64. It does not yet provide persisted structural plans, old-layout conversion, IC trap/upgrade qualification, query integration, generational collection, 500 GiB paged metadata, strict allocation/frontier bounds, general sustained-dirty progress, or fully safe generated pointer-field publication. Pointer-bearing raw record edits are explicitly unsafe; business-facing opaque-service DX is the target, not a completed API. Current Store's exact last-detached weak-object death is not claimed by generation checking; an object can remain accessible until sweep, while module anchor revocation is a separate coarse rule. No RRT or Motoko performance claim follows from host timings.

For a future stable domain, the allocation inventory, mark bitmap and frontier must be paged in stable memory and saved with their cursors. Open/KEEP must validate the saved structural trace format and resume collection without a full stable scan. A major cycle remains proportional to allocated objects and live reference words; a nursery/remembered-card policy is needed to keep ordinary high-churn calls independent of a 500 GiB old graph. This prototype implements neither that policy nor its retained/stable cross-domain barriers. The matching Motoko source uses SATB old-value barriers and tagged generic values; this prototype instead uses incremental-update source replay and typed offsets, so their proofs and costs are distinct.
