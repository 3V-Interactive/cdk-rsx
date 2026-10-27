# Fresh sixteen-row Q-table interning

`verify_fresh_g12` now interns equal admitted public points only inside its
current bounded chunk. `verify_fresh_g12_reference` retains the old per-row
table preparation as a scientific control. Both use the same const-generic
implementation for digits, accumulator scheduling and exact nonce comparisons.
No scalar, challenge, row verdict or signature equation is combined or skipped.

The incoming wrapper still checks every row's public/nonce coordinate hints,
signature scalar and ordinary BIP340 challenge before it enters this kernel.
Bad duplicate hints remain independent errors, even when the first occurrence
of that public X was valid. Typed identity P retains the existing G placeholder
for table construction and unconditionally fails its own final result.

Each row retains the existing full point normalization. Canonical X plus
normalized Y parity identifies the exact finite secp256k1 point, including odd
and lazily negated typed public keys. Wasm64 release reads the already normalized
radix26 X through the existing read-only limb hook; it does no extra field
normalization or byte encoding. The native model uses canonical X32 bytes.
A cheap public fingerprint selects one of32 temporary probe slots; the entire
canonical X and parity determine equality, so hash collisions cannot merge
different points. Capacity is at most16 unique
points, leaving every probe table at most half full. The distinct path performs
no field-element equality scan and still builds the same16 factory tables.

One newly built factory table serves each equal point's independent per-row
table index. Every `begin()` and every interning array are reset per invocation;
there is no table/key cache across chunks or calls and no change to the owned
workspace layout. The additional bounded transient arrays occupy752 bytes on
Wasm64 release (16*44-byte limb/parity IDs,16 row indices,32 slots) and576 bytes
in the native byte model. Actual stack/page and key-indexing costs belong in
root's complete-call measurements.

Kernel tests compare the reference on repeated and distinct points, opposite
parities, lazy negations, identity P, fingerprint collisions, partial lengths,
capacity errors and changed keys across calls. Wrapper tests cover105 rows with
ten-signature key groups, mixed invalid equations, malformed duplicate hints,
compacted rows and scalar tails, against exact single verification. The
[qualification report](../../../../../../../../../research/benchmarks/2026-10-26-schnorr-radix-r2.md) records native/vendor checks and
matched complete-call measurements, including distinct and interleaved keys.
The representation and reuse scope described here are unchanged by qualification.
