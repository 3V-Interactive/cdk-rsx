# Native bounded numbers needed by the financial examples

The native implementation is now in Store `codec/bounded.rs` and
`retained/dynamic.rs`. Five dedicated native ownership, boundary and contract tests and the invalid-bound
compile-fail doctest pass; the remaining actual-IC and financial acceptance gates below
remain open. Earlier benchmark artifacts retain their recorded SDK revision.

`codec::BoundedNat<N>` is an owned, shortest little-endian magnitude. Zero has an
empty magnitude; its constructor strips redundant high zeroes and rejects values
whose normalized magnitude exceeds N bytes. Its `Native` implementation uses the private numeric slot described below.
NFT identifiers require N=32; token reducer amounts also require N=32, while the
source workflow admission contract allows N=16384 before participant validation.
These are numeric domain bounds, not permission to narrow values to u64.

## Minimal implementation

1. Add a native number slot next to `retained/dynamic.rs`, using its existing
   `ByteSlot<N, false>` for the canonical magnitude. Up to 32 bytes stay inline;
   larger actual magnitudes own a native byte resource. A large declared bound
   must not allocate N bytes for small values.
2. Give the private `NatSlot<N>` a distinct native ABI/graph identity, including N
   and the underlying byte-slot ABI. Reusing `ByteSlot` directly as the associated
   slot would make a Nat and ordinary bytes indistinguishable to a native-only
   descendant contract. Forward initialized writes, reference visits and cold
   byte validation to the byte slot. Normal admitted reads need no extra parser.
3. Implement `Native for BoundedNat<N>` with `type Slot = NatSlot<N>`. Lower the
   existing canonical magnitude directly; lift the raw magnitude into the
   logical numeric value. Keep generic codecs out of the path. A private checked
   constructor that adopts `Vec<u8>` avoids copying an already-owned large
   magnitude twice; share its canonical/size check with the existing bounded
   numeric constructor rather than introducing another wire format.
4. Match existing `BoundedNat::VALIDATE` at compile time: N must be positive and
   within the supported bound. Inline cold decoding rejects a noncanonical high
   zero byte; dynamic bytes are validated when materialized. Reference traversal
   is zero for N<=32 and follows only a live external payload otherwise.
5. Financial ordered indexes need fixed reference-free numeric keys. Use an
   explicit 32-byte big-endian key wrapper with bytewise Ord, converted from the
   complete BoundedNat<32> magnitude. This preserves all 256 bits and numeric
   order, with no native resource lookup during comparison. Keep this key in the
   reducer's frozen memory contract; do not broaden native Map to arbitrary
   allocated keys or compare byte-resource identities.

A signed bounded slot is not necessary for these participants' stored deadlines:
their current adapters already use checked IC-range u64 timestamps while retaining
Candid Int on the wire. Add `BoundedInt` only when a real stored signed field needs
it; its future representation would need an explicit sign and unique zero.

## Qualification

- Native round trips for zero, 1, byte boundaries, 2^128, the largest 256-bit
  value, 32/33-byte transition and the 16384-byte bound; N+1 rejects before Store
  allocation. Compare original numeric arithmetic/comparison results exactly.
- Root-owned Cell replacement across inline → dynamic → inline, reopening,
  aliases and final detachment; check owning resource counts and bounded disposal.
- Native record/enum derivation with bounded Nat fields, including original
  financial workflow carriers, with no application `unsafe` or slot plumbing.
- Compile-time invalid N rejection; cold malformed-slot length/canonical checks.
- Root/descendant signatures distinguish Nat versus bytes and changes to N;
  actual Wasm KEEP succeeds unchanged, incompatible schema fails before native
  interpretation, and trapped replacement leaves the prior numeric value intact.
- Fixed numeric-key ordering against BoundedNat across 0, 255, 256, u128 boundary
  and maximum 256-bit values; source NFT/replay identities and Candid Nat wire
  fixtures must remain unchanged.
- Compare complete endpoint instructions and allocation counts for realistic
  small values and large admitted inputs. Do not call this encoded retained or
  introduce a storage placement switch to hide an unsupported numeric field.
