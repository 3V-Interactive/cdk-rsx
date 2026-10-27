# Field reduction candidate: bounded prescale before widening

This candidate changes only the nine masked `u_i * 0x3d10` products in the
public four-lane field kernel. It replaces each with
`u_i.narrow().mul_small(16) * Word::splat(977)`. Both multiplication and square
retain their existing convolution, carry order, output limbs and validation.
Secret arithmetic and all byte contracts are unchanged.

Each `u_i = d & 0x3ffffff` is in `[0, 2^26-1]`. Its narrowing is exact; its
u32 prescale is at most `0x3ffffff0 < 2^30`; the widening product is at most
`0xf43fffc2f0 < 2^40`. Since `16 * 977 = 0x3d10`, every replaced product has
the identical mathematical value. No intermediate u64 or output bound changes.
In particular, the two remaining products by `rr0` / `rr0 >> 4` retain the
original wide representation and bounds.

The earlier R10 experiment already found that plain narrowing followed by a
widening constant multiply was combined back into `i64x2.mul`. This candidate
adds a real bounded u32 prescale before that multiply. If the compiler retains
a shuffle (cost 3), i32 shift (cost 2) and two widening products (cost 1 each),
the nominal operator saving is only one unit per site versus two i64 products
(cost 4 each). These costs come from the pinned IC 16.1 instrumentation source
already recorded in `crypto/algo/secp256k1/tools/public_fp4_karatsuba.py`.
Compiler choices, locals and complete-call effects remain unmeasured here.

`field_factor_check.py` proves that all other non-comment source is identical
to `bcac71ea`, verifies the identity and bounds, evaluates the actual two Rust
schedules under checked u32/i32/u64/i64 arithmetic, and compares their residues
with independent Python integers. Its 2,409 lane pairs include full magnitude
eight bit envelopes, sparse limbs, opposite signed differences, modular edges
and deterministic random inputs. Mutated factors and removed masks reject.
The JSON receipt records its exact source hash. This is a source/integer check,
not a native compile, SIMD execution or speed result.

Root must inspect emitted operators and run matched complete calls before
selecting this candidate. Restore the original spelling if the compiler merges
the products back or the complete call does not improve.
