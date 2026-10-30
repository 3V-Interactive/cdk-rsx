# RRT Tripwire outer compression experiment — 30 October 2026

This lane starts at factory `bb17d9535865f9c5b9f2e041a273812997bcc693` with SDK `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. It is an isolated sparse factory Git worktree at `playground/tripwire-r4-20261030/compression`, with a real nested SDK Git worktree. Only compiler, dependency-cache and node_modules paths are symlinks. Main's unrelated changes are untouched.

The hypothesis is byte reduction: the frozen PocketIC `6a9a75ad…` replica charges `call_data_append` at 500 + 50 instructions per byte, plus 1,000 cycles per outgoing request byte. The unavoidable API charge is not removed by avoiding an encoded buffer. Compression must earn its computation, temporary allocations, page charges and installed code through a matched Heavy16 run. This lane makes no changes to batch grouping, flush timing or semantic frame contents.

## Primary source research

- [LZ4 block format](https://github.com/lz4/lz4/blob/dev/doc/lz4_Block_format.md): independent LZ77 blocks, literal/match sequences, 16-bit nonzero backward offsets, externally supplied input and output size. The separate outer fixed header supplies a bounded original length; no stream framing or dictionary is needed.
- [lz4_flex upstream](https://github.com/PSeitz/lz4_flex): safe encode and decode feature switches and the existing block implementation avoid introducing unsafe codec code here.
- [Current primary crate metadata](https://crates.io/api/v1/crates/lz4_flex) and [0.14.0 API](https://docs.rs/lz4_flex/0.14.0/lz4_flex/block/fn.decompress_into.html): checked on 30 October. Latest non-yanked is 0.14.0, published 14 July 2026, with SHA-256 `ecbdfe44b1bd960b68170b417450a628c43f7cf56bb3c5317e61cb230ee7f226`. GitHub Releases' latest label still showed 0.13.1; the registry and docs agree on 0.14.0. The downloaded archive was verified against that checksum before inspection.
- [Cap’n Proto packing specification](https://capnproto.org/encoding.html#packing): one byte mask for eight input bytes plus nonzero bytes; all-zero/all-nonzero runs reduce overhead. This motivates a second small zero-word packing probe. It does not change Tripwire schemas.

The globally cached lz4_flex versions were 0.11.3 and 0.13.1, while the pinned SDK Cargo home contained neither. Selecting the latest required a network fetch. The research archive and registry metadata initially live under `/dev/shm/tripwire-r4-20261030/compression-research/`; production uses a pinned registry dependency and Cargo.lock, not an unchecked source copy.

## Proposed fresh-install contract

The one current outer envelope carries `version:u32`, `segment_count:u8`, `codec:u8`, `uncompressed_len:u32`, and bounded `data:Bytes<2000000>`. Its fixed header is 10 bytes. Codec 0 contains the exact inner bytes; codec 1 contains one independent LZ4 block and is emitted only when strictly smaller. Raw mode is the legitimate incompressible case of this same contract. There is no old-format fallback or negotiation, and every peer must be freshly installed.

The inner batch encoder remains unchanged. Its 2,000,000-byte domain remains available even for incompressible input by giving the outer entry a 2,000,010-byte cap. Constructing BatchRef from the fixed envelope does no payload copy. Existing ReactorView::receive authenticates the caller and checks version/segment count before materialization, then the wrapper checks codec/declared geometry, caps the uncompressed length before allocation, and requires the inner header to match the admitted outer header. Unknown codecs fail. Decoder output must exactly match the admitted length.

Decompressed bytes are ordinary temporary heap storage consumed inside a synchronous higher-ranked callback. Existing RetainedPacket copies only fields of admitted frames into its existing bounded retained chunks. No queued span can keep the entire decompressed packet alive, and ordinary heap data never enters persistent state. Operation identities, requests, routes, retries, ordering, priorities, ACK prefixes and physical/logical call accounting retain their original semantics.

Only `safe-encode`, `safe-decode`, and `checked-decode` are enabled for lz4_flex; default, frame and alloc features are disabled. The existing safe codec then uses an 8 KiB or 16 KiB stack hash table and adds no transitive dependencies. Its maximum output helper allocates `20 + floor(1.1 * input_len)` bytes; producer temporary buffers can therefore total roughly 4.2 MB at the admission maximum. The receiver can temporarily hold bounded compressed and decompressed buffers. These costs need actual IC qualification.

The independently reviewed decoder loop consumes the complete bounded compressed input, checks literal/match output bounds, rejects offset zero and invalid backward references, and the wrapper checks exact decoded length. At the 2 MB input cap its length arithmetic is bounded below 32-bit overflow. Multiple LZ4 encodings may represent the same bytes; no unnecessary canonicalizing parser is added.

## Native result and frozen candidate

Candidate factory commit is `82128a673d5e6ab219042b817abd6c259907299e`, with the unchanged SDK pin above. Its materialized tracked-source SHA-256 is `ca9dab437d54a6239768da51d70330474021ef15ae50566c7b14b5e60fb3c0b9`; [source-frozen.json](source-frozen.json) records every file and the hashing algorithm. [factory.patch](factory.patch) captures the complete candidate diff from the initial factory revision.

The network fetch added exactly one locked package, lz4_flex0.14.0; no other version changed and no transitive dependency was added. All later Cargo operations used `--locked --offline` with the pinned compiler and checksum/content freshness in the root-leased shared target. [native-receipt.json](native-receipt.json) records 193 passing checks: Reactor77, Fourcans44 and Takt72, plus successful callback fixture native compilation. One explicit corpus-printing test remains ignored. The callback fixture first exposed a remaining raw inner-encoder call in its retry packet assertion; it now asserts the actual outer packet bytes. That failure is preserved in [callback-first-failure.txt](callback-first-failure.txt). Reactor and Fourcans were unchanged after their passing runs; the final callback and Takt gates followed that fixture-only correction. No persisted schema or SDK implementation changed.

The [probe](probe.rs) checks both codecs against all75 frozen Fourcans producer cases at1 and32 frames:150 exact complete-inner-byte roundtrips per codec, plus zero-mask edge lengths through2MB. It compares safe LZ4 with a small safe16-byte zero-mask codec. The mask layout is compatible with SIMD128 zero comparison/bitmask operations, but this probe uses scalar safe Rust. It does not add a second production codec. [corpus-probe.json](corpus-probe.json) preserves every case.

| Frames per batch | Inner bytes | LZ4 block bytes | Zero-mask bytes | LZ4 native encode+decode ns | Zero-mask native encode+decode ns |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 10,821 | 7,173 | 8,103 | 32,290 | 26,075 |
| 32 | 283,497 | 54,322 | 239,387 | 187,384 | 550,390 |

These are sums across the75 representative cases, without the10-byte outer header in the block-size columns. The real LZ4 envelopes total7,923 and55,072 bytes. The hypothetical zero-mask/raw envelopes would total8,831 and236,563 bytes. These corpus cases repeat one producer body within each32-frame batch; they are source-based application examples, not captured Heavy16 transport traffic.

LZ4 and zero-mask functions in the comparison both use `rustc -O`. The pinned compiler emits separate full `.rmeta` metadata, so the standalone probe's first linking attempt needed both `.rlib` and `.rmeta`; a second attempt selected an unrelated cached non-Tripwire reactor artifact. Both failed build logs are preserved. The successful build selects artifacts from a fresh locked offline Cargo artifact manifest. An initial mixed-profile probe used the native test-profile LZ4 dependency and is retained as [debug-dependency-corpus-probe.json](debug-dependency-corpus-probe.json), without using its timing for selection. The final comparison recompiles only the checksum-verified LZ4 registry source with `-O` and the same safe feature flags. `envelope_encode_native_ns` still measures the test-profile Reactor bridge and is excluded from comparative CPU conclusions. Native nanoseconds do not establish Wasm instructions or page charges.

Safe LZ4 is the first actual-IC candidate: on the32-frame cases it provides much stronger byte reduction and lower optimized native total codec time than this zero-mask probe. Small batches pay relatively more for hash-table initialization and zeroed output. No small-packet threshold is introduced before an IC profile identifies a useful boundary. The current output allocates/zeroes its full maximum buffer and retains an8/16KiB stack table; those costs stay explicit for the matched Heavy16 decision.

The root and reviewer also inspected official `block::compress` with safe encoding disabled. The crate owns its uninitialized PtrSink proof, but that API requires alloc, moves its hash table onto the heap, and unconditionally shrinks the output before a header prepend may grow it again. This remains unmeasured; no feature change or bespoke unsafe code was added to this candidate.

The shared target lease was released after native work. Canonical Wasm size, matched Heavy16 instructions/cycles/pages/latency/work and actual IC lifecycle remain the root's qualification work. No native result here is an IC performance claim.
