# Future N1 opportunity: two-field SIMD and intra-point schedules

Research only, requested during R13. No implementation, build, server or new
backend selection was made. Frozen review-notes.md03e1c5ef… is unchanged.
The N1 baseline field leaves execute975 multiplies and882 squares, costing
1,173,498 of2,039,363 whole instructions. Source arithmetic remains public
verification only; no signing/secret FieldElement operator should be replaced.

A private F2 kernel could pack two independent radix26 field elements into the
low two u32 lanes and compute one u64x2 widening-product/carry chain. Current F4
uses two such halves for four fields. Merely clearing two F4 lanes still executes
both halves and does not create F2 throughput. Native full64 products cannot
replace exact widening32 products; all existing magnitude-eight/raw-coefficient
and u64 carry proofs must be adapted to the new private carrier.

Use m2/s2 for actual future F2 prices. An optimistic half-F4 model is about719
per two multiplies and573 per two squares, compared with scalar716/539 each.
These are **unmeasured arithmetic ceilings**: Word-level loads/constants/shuffles,
narrowing, control and output stores do not necessarily halve. A real emitted
F2 leaf can be more expensive than this model.

The existing double has2M+5S. Its dependency schedule admits:

1. Pair A=X²,B=Y² in F2 square.
2. After E=3A, pair C=B²,F=E²; compute (X+B)² separately. Form D and X3 as usual.
3. Pair E*(D-X3),Y*Z for the final Y/Z products.

The field-only model is2*s2+539+m2, about2404 versus4127 scalar units. Extra
normalizations, additions and all identity/exception handling stay in the real
point formula. Even successful grouping must include raw-limb packing and
unpacking; copying160-byte structures can consume the entire apparent gain.

The mixed-add field graph8M+3S admits another hypothetical schedule:

1. Compute ZZ=Z², then pair U=Qx*ZZ and S0=Qy*ZZ.
2. Pair S=S0*Z with HH=H*H through a generic F2 multiply after H=U-X is known.
3. Use one existing F4 multiply for H*HH, X*HH, Z*H, R*R after R=S-Y is known.
4. Pair R*(V-X3) and Y*HHH, then form the final Y subtraction.

This costs539+3*m2+1438, about4134 versus7345 scalar field units. Squaring one
lane through generic multiplication is intentional here; its conversion and
representation bounds must still match the original square. The complete equal,
opposite and identity cases cannot be omitted or turned into probabilistic
acceptance. Final full XY matching, s=0, field/scalar/hint checks and fresh table
preparation remain exact.

Approximately15% whole N1 reduction is a hypothesis if field grouping survives
low-cost moves. It is not a prediction or a qualification: packing can cost
hundreds to over1000 instructions per point operation, fixed F2 work need not
halve, and extra spills or a newly accessed writable64KiB region cost160k.
Public-only borrowed raw limb views and typed operation schedules are preferable
to byte encoding, but require explicit magnitude contracts and differential
tests executing the actual new kernel. Existing immutable G table layouts must
not be duplicated; altered static placement can add80k per read-only region.

The next experiment would first derive source bounds and exact formulas, then
measure standalone emitted F2 M/S prices including moves, and only then screen
complete independent N1 requests against the matched selected artifact. Existing
IC SIMD128/pricing must remain unchanged. The current R13 G10/GLV/layout work
and its qualification are separate and must not wait for this larger project.
