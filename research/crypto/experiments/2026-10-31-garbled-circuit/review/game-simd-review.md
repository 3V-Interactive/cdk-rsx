The optional ChaCha Wasm SIMD backend passes source and installed-Wasm review.
`audit_game_simd.json` SHA256 is
`05e7cac3e5cc706c351807b131db684e36da4cbcb19e657f3d22f52d68214763`.
The earlier round 2 audit, receipts and artifacts remain unchanged. This lane
performed no Cargo compilation or server operation.

The reviewed module SHA256 is
`32220d87d6091f069f0ccfa0bc59f0afc2dc5d503a1464fe9af5641e0d948699`,
identical to the scratch candidate and archived installed source. The source-mask
emulator reproduces all 1,824 scalar/vector block comparisons and 88 pinned
Botan known answers. `game-simd-math-verification.json` preserves that receipt.
Native tests retain RustCrypto and therefore cannot alone qualify this
target-gated implementation; actual target evidence below supplies that check.

The one-block row permutation rotates B/C/D by 1/2/3 words to implement the
four standard diagonal quarters and then applies the inverse permutations.
The four-block path keeps an independent counter in each lane and transposes
words back into four consecutive little-endian blocks. Addition wraps modulo
2^32; right shifts are unsigned; rotations match the pinned scalar algorithm.
Round counts and all branch/index/address choices depend only on public
profile or output geometry.

The three unsafe sites are bounded: loads read one complete 16-byte row from
the 64-byte state, stores write one complete row into a typed 64-byte output,
and volatile zeroing addresses live initialized v128 array slots. Rows are
always 0..3. [Rust documents unaligned vector loads](https://doc.rust-lang.org/core/arch/wasm64/fn.v128_load.html)
and [stores](https://doc.rust-lang.org/core/arch/wasm32/fn.v128_store.html), so
byte-array alignment creates no additional requirement. The private core and
owned vector arrays wipe on Drop; the upstream buffering wrapper still has
zeroize enabled. Quarter/transpose register or spill copies, and caller-owned
output, remain outside that source-owner cleanup guarantee.

The existing public preflight caps the complete fill at 2^38 bytes before any
write or advance. Once cached head bytes are consumed, any four-block group
must start at or below u32::MAX−3. Its last lane is consequently valid, and
counter wrap occurs only after all final permitted bytes have been generated.
Private monotonic position then rejects further nonempty fills. The final
one-to-three blocks use the row path. No public raw core or mutable seek can
bypass that invariant.

Canonical installed Wasm SHA256 is
`5f383e77af9e400a4ad3c50c7aa4fb6d1b757f6f6581fb24bb8bb9e864e7f578`
(483,954 bytes). The archive verifies 10,666 source and 10,673 debug-source
files; the SDK source closure is identical to round 2. Disassembly of those
actual installed bytes finds SIMD inside `Stream::fill` (function 121),
including 219 `i32x4.add` and 213 `i8x16.shuffle` static occurrences. Twenty-four
DWARF inline witnesses locate the row and four-block paths for R8/R12/R20 in
that function. All 530 Rust function bodies independently match raw/debug and
installed bytes through the origin map. The audit records commands, hashes,
source ranges and opcode counts; these are static witnesses, not dynamic
instruction profiles.

All 24 matched performance populations pass two body and two empty-harness
samples: 24 body rows, 24 harness rows and 52 blocked OT/full-protocol rows.
The audit checks 199 complete primary traces, 6,636 native checksum values,
all 100 CSV/JSON rows, and exact whole-message/page/cycle ledgers. Repeated
samples agree on body, prelude, check, whole, page and checksum values. Profile
IDs, KDF contexts and all saved native reference bytes are unchanged; their
separate application contracts retain null GC suite IDs.

| Operation | Scalar ChaCha body | SIMD body | Scalar whole | SIMD whole |
| --- | ---: | ---: | ---: | ---: |
| ChaCha8 secret32, N=1000 | 2,655,361 | 2,042,361 | 5,258,145 | 4,644,033 |
| ChaCha12 secret32, N=1000 | 3,191,361 | 2,316,361 | 5,793,888 | 4,917,851 |
| ChaCha20 secret32, N=1000 | 4,261,361 | 2,862,361 | 6,863,585 | 5,463,548 |
| ChaCha8 fill, 1 MiB | 22,450,697 | 10,932,750 | 64,695,763 | 53,177,771 |
| ChaCha12 fill, 1 MiB | 31,232,521 | 14,307,854 | 73,477,693 | 56,552,981 |
| ChaCha20 fill, 1 MiB | 48,796,169 | 21,058,062 | 91,041,341 | 63,303,189 |

The original 44 full-byte game probes pass unchanged. A separate fresh
correctness session adds six independently generated terminal cases: per
profile, MAX−257/len257 consumes one cached byte before the final four blocks,
and MAX−256/len256 directly generates that group. All 1,539 extra bytes,
canaries and terminal positions match the independent JS BLAKE3/Python ChaCha
oracle. The transparent derived reference retains its original native origin;
`game-simd-terminal-oracle.json` preserves the independent extra fixture.
All five terminal-session traces pass full accounting. The existing BLAKE3
and general-key AES full-byte probes also pass in both sessions.

These results qualify this optional implementation of the existing three
application PRG byte contracts. They add no reduced-round security claim or
frozen-GC compliance claim. Wall time, peak live heap, network, OT and full
protocol costs remain unmeasured.
