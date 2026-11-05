# Immediate permission access in strict erasure

The actual buddy `set_free` annotation remained rejected after builtin indexing
was supported: its added `Perm::as_mut` reference appeared as `UnsafeBorrow`
where the source directly accessed a raw field. The earlier whole-header
let-bound probe is deliberately not made equivalent by this candidate.

The [candidate patch](../../tools/patches/creusot-erasure-perm-place.patch)
recognizes only the pinned `PermAsRef`/`PermAsMut` intrinsic immediately beneath
`*`, with an immutable local/parameter pointer operand. Computed and mutable
pointer operands keep the original non-equivalence. It processes the permission argument
for any ordinary effects, retains the exact dereference and subsequent field /
index projections, and leaves let-bound or escaping references on the original
`UnsafeBorrow` path. It does not match helpers by name. Every actual permission
precondition must still be proved by the normal logical verifier; source linkage
alone grants no permission. Arbitrary raw borrow equivalence is not introduced.

The [fixtures](../../proofs/toolchain/creusot/perm_places.rs) target raw indexed
read/write/RMW and a distinct field, with logical permission bounds and frames.
Separate translation-only effect/escaping-reference and mutable-base rejection cases make no logical
ownership claim. Mutations must reject changed pointers, fields, indices,
operators, pointer-evaluation multiplicity and added/escaped broad borrows.

This candidate is **unqualified** until the integration owner builds its own
immutable frontend and runs the focused controls plus the complete existing
frontend suites. The existing Index-qualified pin remains unchanged here. The
new rule does not solve field-permission splitting or a whole allocator proof.

A native control reproduced why this restriction matters: in a raw indexed
place `(*p).words[switch(&mut p, other)] = value`, the index changes `p` before
the destination pointer is loaded. In `(*reborrow(p)).words[switch(...)]`, the
function argument captures the old pointer first. The two forms write different
headers. The first draft assertion expecting the raw place to capture the old
pointer failed; the corrected two-form native control passes on the pinned
production compiler. A proposed generic eager-Deref normalization was discarded
before commit. This patch leaves ordinary raw place normalization unchanged.
The native [control source](../../proofs/toolchain/creusot/perm_places_native.rs)
is reusable; no generated executable or output is committed.
