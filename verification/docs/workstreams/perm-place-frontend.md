# Immediate permission access in strict erasure

The actual buddy `set_free` annotation remained rejected after builtin indexing
was supported: its added `Perm::as_mut` reference appeared as `UnsafeBorrow`
where the source directly accessed a raw field. The earlier whole-header
let-bound probe is deliberately not made equivalent by this candidate.

The [candidate patch](../../tools/patches/creusot-erasure-perm-place.patch)
recognizes only the pinned `PermAsRef`/`PermAsMut` intrinsic immediately beneath
`*`, with an immutable local/parameter pointer operand. Computed and mutable
pointer operands keep the original non-equivalence. It evaluates the callee,
pointer and permission argument in order, retaining their ordinary effects and
the exact dereference and subsequent field /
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

## Callee evaluation repair

At factory `faa4000b47506f6b457435fc9522532da3132db3`, immutable tool
`/nix/store/dcjp4p12cxhf3k48vlb4rq3lh971nj0p-creusot-wrapped` passed the repaired
index suite and the earlier permission/frontend/closure controls. The root owner
then independently reproduced another unexpected strict-erasure acceptance:
`(*({ *calls += 1; Perm::as_ref })(pointer, own)).words[0]` matched a raw read
that did not increment `calls`. Recognizing the callee's `FnDef` type did not
make evaluating its expression effect-free; the immediate rewrite omitted it.

Patch `d476219c` retains that callee expression and normalizes it exactly once,
before the pointer and permission argument, on both value-dereference and
place-dereference paths. Intrinsic identity and immutable-pointer restrictions
are unchanged. The source author ran no compiler, native control or prover;
the owner manages the replacement immutable binary and fresh qualification.

The current runner requires ten logical reports: the four original operations,
callee effects for shared/mutable permissions on both dereference paths, a
checked permission-taking index helper, and an owning client that calls them.
Twenty-five strict negatives cover the original thirteen plus added, dropped,
repeated and reordered callee effects. Ten other functions are explicitly
translation-only. Their modules are disabled in authored logical source and
enabled individually for dedicated cases by the explicit
[fixture role gate](index-frontend.md#required-controls-and-scope); they are not
classified as unproved exceptions to the whole-crate inventory.
The [native callee control](../../proofs/toolchain/creusot/perm_callee_native.rs)
checks once-only effects and callee-before-argument traces `12` versus `21`;
its zero-sized argument models ordinary call evaluation, not Perm ownership.
The runner now compiles and executes this callee control and the earlier
`perm_places_native.rs` pointer-capture control before its logical cases, using
the shared [native admission gate](index-frontend.md#required-controls-and-scope).
Both sources belong to the runner's input inventory. Exact stdout sentinels,
successful exits and unchanged source/compiler/artifact hashes are mandatory;
these native checks still establish call observations rather than Perm ownership.
Fresh qualification of the automated path passes at `2e40898c`; see the
[index qualification note](index-frontend.md).

A further compiler control moves the checked index helper into an indexed
assignment while the outer `Perm::as_mut` loan is still active. It must fail
with the sole `E0499` at the helper's second `ghost!(&mut **own)` loan, with
the outer loan reported as still used. The sequential baseline must translate,
and the helper/client must prove. This is evidence about that checked permission
reuse, not a general raw-alias theorem. A helper declared `#[trusted]` that
accesses the raw pointee without requiring the corresponding permission remains
an ordinary TCB obligation; the borrow-control result cannot qualify it.

The owner-qualified replacement fixture checkpoint is recorded with the
[indexing qualification](index-frontend.md#repaired-fixture-qualification):
factory `a9fc1fa8`, immutable tool `6jsb7a72jzazhdgzpil4sh0w75lk8a70`, ten logical
reports with thirty closed goals/leaves, all twenty-five source rejections,
the designated `E0499`, and ten separately translated functions. Full consumer
qualification remains a separate integration result.

## Historical qualified fragment

Owner-built immutable tool
`/nix/store/ap3x2k9hb7915iqbfda2k113hqjs5fbg-creusot-wrapped`, authenticated at
factory `c018e9da12b7da3fd40e4851c5fb9c62e6ca8c40`, passed four logical reports,
eight fresh main/imported goals and eight discharged leaves. Five further functions
were explicitly translation-only. All thirteen altered-source controls rejected their
designated change, including mutable/computed pointer capture and an extra
ordinary effect inside a Ghost-typed permission argument. The native two-form
control also passed on the pinned production compiler.

The indexed suite passed five logical reports and eleven mutations on this same
tool. The existing frontend passed 22 logical reports, 17 rejection controls and
five translation-only functions; the closure suite passed ten erasures and
eleven rejections. No broad or escaping-reference rule was added.

The later final audit found two builtin-index evaluation-order defects on this
same `ap3` tool. Their [repair and required requalification](index-frontend.md)
supersede the general index qualification; the historical counts above do not
qualify the replacement frontend. The initial permission patch rebase changed
context only; the later callee correction above requires another complete
permission-suite/consumer replay.

An immutable pointer binding does not itself prove that an effectful index
cannot use an alias into the pointee while `Perm::as_mut` introduces a whole-object
reference. Current allocator consumers use scalar indices and exclusive header
permissions. The effectful pointer fixture changes a separate cursor and is
translation-only; it is not a checked pointee-aliasing example. The new designated
borrow rejection covers a helper requiring the same permission. General
alias/lifetime equivalence and helpers that bypass that discipline remain
outside the current controls.

Two earlier fixture attempts stopped at typechecking: the original erasure
target incorrectly accepted a Ghost argument, and its escaping-reference fixture
omitted the permission borrow's explicit return lifetime. Both were corrected;
neither failed attempt was counted as a proof. The shared caller's source,
staging, tool and independently enumerated goal gates remain mandatory.
