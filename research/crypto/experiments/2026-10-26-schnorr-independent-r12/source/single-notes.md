# R12 scalar single lane

One candidate: verifier-private global-Z table. It removes the per-key field
inverse and complete odd-table preparation, retaining mixed Q additions. It
uses fresh temporary coordinates on an isomorphic curve, never fabricating a
normal AffinePoint value. Fixed G8/G12 tables are existing public constants.
No cross-call key/table/result cache, randomized aggregation, protocol change,
field backend change or shared point/field edit is present.

Native 33 batch +60 secp checks pass, including official19/exact signing,
independent complete scalar arithmetic, every scalar bit, odd entries/signs and
lambda images, zero s/e, identity/equal/opposite, rare field nonceX>=n and100
fresh arbitrary-message signers. See global-z-proof.md and global-z-receipt.json.

Rejected before implementation, not IC measurements: direct projective Q tables
remove inversion but add4M+1S at roughly42 Q updates. That consumes most of the
inverse saving; global-Z keeps the8M+3S Q operation and needs only1 extraM at
the fewer G updates. A Q4 table saves preparation but adds Q lookups/curve
operations; no second window-matrix experiment was added before qualifying the
stronger no-inverse candidate. G12 remains supported for mathematical parity,
but G8 is the N1 screen because of the already measured page-footprint tradeoff.

The one-line scalar-global-z-caller.patch only renames the checked-Some(R)
helper call, retaining all canonical/even/curve/scalar/challenge checks, P-only
routing and complete all-record fallback. It was generated without changing
any batch source. Root owns caller integration/build/PIC and provenance updates.
