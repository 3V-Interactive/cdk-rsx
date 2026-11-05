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

The initial candidate required an owner-built immutable frontend and focused
controls plus the complete existing frontend suites. The qualified fragment
below does not solve field-permission splitting or a whole allocator proof.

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

## Qualified fragment

Owner-built immutable tool
`/nix/store/ap3x2k9hb7915iqbfda2k113hqjs5fbg-creusot-wrapped`, authenticated by
the [pin](../../tools/creusot.toml), passes four logical reports, eight fresh
main/imported goals and eight discharged leaves. Five further functions are
explicitly translation-only. All thirteen altered-source controls reject their
designated change, including mutable/computed pointer capture and an extra
ordinary effect inside a Ghost-typed permission argument. The native two-form
control also passes on the pinned production compiler.

The indexed suite passes five logical reports and eleven mutations on this same
tool. The existing frontend passes 22 logical reports, 17 rejection controls and
five translation-only functions; the closure suite passes ten erasures and
eleven rejections. No broad or escaping-reference rule was added.

Two earlier fixture attempts stopped at typechecking: the original erasure
target incorrectly accepted a Ghost argument, and its escaping-reference fixture
omitted the permission borrow's explicit return lifetime. Both were corrected;
neither failed attempt was counted as a proof. The shared caller's source,
staging, tool and independently enumerated goal gates remain mandatory.
