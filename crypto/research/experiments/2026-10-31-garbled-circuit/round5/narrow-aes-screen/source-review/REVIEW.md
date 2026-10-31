Independent narrow AES review: PASS source and model; actual target qualification pending.

The reviewed frozen patch is `79e49dd4f3c39f4594372c28b70add41a0d36f88b7a4ff8dca4c170e68e8bb3c`;
core is `2e5dbd7e9648bbe91e4be9ce46729f277f4ce04e536ba5050b0f38e93f79a184`.
`source-review.json` pins all 13 changed files and records findings. The patch
was replayed in memory against its baseline, producing exactly the frozen
proposal. `final/` holds the exact reviewed packet and reproduced model; earlier
root-level snapshots retain the initial review state and are not the final pins.
No main edits, Cargo/compiler/cache work, servers or PocketIC invocation occurred.

The change preserves ordinary FIPS AES-128 encryption and the GC hash/suite.
With `simd128-vpaes`, only borrowed and in-place one/two-block APIs select the
narrow kernel. Four/eight-block kernels, their Boolean S-box, key expansion,
1408-byte private owner, Drop and wide public-zero schedule remain unchanged.
Without that feature the existing baseline SIMD APIs/profile stay selected.
GC and bench `aes-narrow` both forward the complete prerequisite feature chain.
Selection depends on compile-time feature and fixed public block count, never
key contents. A generic all-zero key still uses the general owner and decoder;
it does not select the public-zero owner by testing secret key bytes.

The six 16-byte nibble tables exactly match pinned OpenSSL vpaes assembly after
little-endian u64 decoding. Every S-box byte equals standard AES S-box XOR 0x63.
The final feed uses ordinary ShiftRows, followed in rounds 1..9 by
`rotated XOR rotate2(value XOR rotated) XOR xtime(value XOR rotated)`.
This is the FIPS column map with coefficients 2,3,1,1. Final round correctly
omits MixColumns. Uniform 0x63 survives both ShiftRows and MixColumns because
the row coefficients sum to 1, so keys 1..10 with XOR 0x63 cancel the omitted
S-box affine constant. Initial key has no adjustment.

Generic round-key decoding combines each private 0x00/0xff bit plane at its
fixed bit. The schedule stores ShiftRows^(-r), so the decoder applies
ShiftRows^r (round 10 uses ordinary layout). It yields the same ordinary
adjusted round key as the public 176-byte zero-key schedule. The zero-key owner
remains ZST and performs no expansion, copying, allocation or wiping at
construction. Additional public table bytes total 272, not a new secret schedule.

Native u128 right shifts and Wasm u16x8 right shifts both discard cross-byte
bits under the following 0x0f mask. Byte xtime's signed high-bit comparison,
wrapping byte addition and 0x1b reduction match GF(256) multiplication by 2.
Native and Wasm fixed permutations agree. In-place APIs load all input state
before any output stores; typed array borrows bound all accesses. Added AES
source contains no unsafe code, secret-dependent guest-memory index, branch,
work count or value-dependent key dispatch.

Narrow state owns one/two `V` values in a Zeroizing guard; one additional guarded
round key is reused. Named scratch is 32/48 bytes, wiped on normal return and
Rust unwinding where available. Returned state guard remains live through all
output stores. The private long-term schedule retains its existing Drop.
Public tables require no secret wiping; borrowed API buffers remain caller-owned.
Scalar vector intermediates in S-box/key decoding/round expressions, compiler
copies, move remnants and registers are outside the erasure guarantee. Abort
or trap erasure is not established. No stronger machine-wide wipe claim is made.

The source-level swizzle contract selects bytes 0..15 and zeros every other
selector. Actual generated indices are 0..15 or 0x80..0x8f, which also agrees
with SSSE3 PSHUFB's high-bit zero behavior. The native emulation scans all
16 public positions using a wrapping-subtract mask; every selector 0..255 has
exactly the specified result. These are source semantics, not a universal
constant-time engine guarantee. [Rust intrinsic documentation](https://doc.rust-lang.org/core/arch/wasm32/fn.i8x16_swizzle.html)
confirms those byte-selection semantics.

The optional Wasm path requires hardware register-swizzle lowering in the
actual engine. Wasmtime 48.0.1 checks SSSE3 availability on x86 and otherwise
uses a software builtin with a secret-indexed array access and branch. Thus
this is an explicit hardware/engine assumption, not a universal host claim.
The local IC source defaults to enabled host features; this host advertises
SSSE3. Neither fact proves the measured PocketIC binary's JIT code. Exact
primary sources were independently downloaded and byte-verified against the
registry at VCS commit `7bac2c2775808aaec5d4aa5627a5e447b51102cf`:
[dispatch](https://github.com/bytecodealliance/wasmtime/blob/7bac2c2775808aaec5d4aa5627a5e447b51102cf/crates/cranelift/src/func_environ.rs),
[builtin](https://github.com/bytecodealliance/wasmtime/blob/7bac2c2775808aaec5d4aa5627a5e447b51102cf/crates/wasmtime/src/runtime/vm/libcalls.rs),
[lowering](https://github.com/bytecodealliance/wasmtime/blob/7bac2c2775808aaec5d4aa5627a5e447b51102cf/cranelift/codegen/src/isa/x64/lower.isle).
See `runtime-source-boundary.json` for exact local source hashes and limits.

The final proposer model was rerun from the reviewer-owned exact snapshot:
5,286 narrow calls / 8,010 real AES blocks pass independent FIPS/OpenSSL math,
all 256 S-box values and 256 native selectors pass, and inherited wide/GC
fixtures pass. Separate bounded algebra checks pass 65,536 masked-shift states,
256 xtime inputs, 128 MixColumns basis bits, 1,419 round-key decode witnesses,
and 4,096 native table basis witnesses. No equivalent second complete AES
model was introduced. These are source-model results, not compiled Rust/Wasm.

The unchanged-schema generic target probe now internally invokes all four
changed narrow APIs. Per image invocation it checks 32 keys with 8 borrowed
and 8 in-place single-block encryptions plus 4 borrowed and 4 in-place pairs
per key: 1,024 real narrow encrypted blocks. It retains the existing 256
wide eight-lane core blocks. Actual execution remains a root-owned follow-up;
this source review does not claim the future image has already passed.

OpenSSL source and full Apache license exactly match independently fetched
commit `474f0e27bc6b23bbc3ae18543ede9315adfddf1a`; full original assembly and
copyright/public-domain notices are retained under `vendor/vpaes`. Tables and
code are explicitly marked as local adaptation; the wide RustCrypto provenance
remains intact. `primary-source-verification.json` pins these checks.

Four findings were resolved before freeze: correct sentinel range; documented
engine assumption plus separate opt-in feature; distinct wide/narrow static
zero-key schedules; and the swizzle/shuffle tariff distinction. Local IC source
charges swizzle 1 versus shuffle 3; the counted S-box primitives subtotal 24.
That is source evidence, not binary instruction cost, and omits setup, loads,
loops, key decoding, wiping, pages and code layout. No measured saving or code
size is claimed. No unresolved functional finding remains.
