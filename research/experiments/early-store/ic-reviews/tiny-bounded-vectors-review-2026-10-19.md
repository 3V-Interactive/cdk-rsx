# Tiny bounded vectors: independent source review

No blocking source issue found in `76a54fcf` on `c44a48cb`. The
[receipt](tiny-bounded-vectors-review-2026-10-19.json) pins eight implementation and
test files. The author reports 22 focused tests passing; this reviewer ran no
builds or tests. Native mechanism savings do not establish application throughput
or actual-IC lifecycle qualification.

`BoundedSlot<T, N>` remains 40 bytes, aligned to eight: a length and an initialized
32-byte data area. The compiled element type and checked length infer the branch.
Length zero has no resource. A nonzero vector inlines only when the element's
reference depth is `Some(0)`, its size is nonzero, and checked multiplication fits
32 bytes. Owning, wider, longer and nonempty zero-sized vectors retain the typed
`NativeSlice<T>` fallback. There is no runtime tag or address interpretation of
inline data.

Inline elements use `Retained::write/read`, whose contract permits unaligned
addresses; no aligned `T` reference is formed inside the byte area. Lowering zeroes
all bytes before fieldwise writes, and publication copies initialized bytes rather
than Rust padding. Codec-boundary validation checks the bound and every inline
element's own validator, including invalid boolean/custom representations. The
checked product bounds all inline pointer arithmetic. The fallback follows the
existing slice admission path. Custom `Native` lowerers run outside retained
loans, as before.

The reference graph conservatively includes the complete fallback, even when a
particular bound always fits. Visitors skip inline values and visit the exact
external identity otherwise. `same_references` proves both inline values have
zero edges, compares external IDs, and declines inline/external transitions.
Ordinary positive-before-negative publication and bounded reclamation therefore
remain responsible for aliases and last detachment. Pure inline bytes are values,
not Store capabilities; enclosing durable access remains admitted. Owning elements
stay external and retain their Store/domain/serial/owner/liveness checks.

The physical `native-bounded-slice` ABI changes from one to two despite unchanged
slot width. `Cell<T>::GRAPH` includes `T::Slot::GRAPH`, so a root-reachable native
vector changes the complete enclosing contract. Module catalog admission checks
that contract before reading its active record; actor open performs this check
before reclamation. Source inspection supports early rejection, but a differing
constant hash is not an actual upgrade test.

The existing ValueSlot lifecycle fixture/build driver can be retargeted, keeping
its ordinary SDK lifecycle exports and typed PocketIC client. The old control
must actually persist a nonempty short scalar vector behind a root-reachable
`Cell<BoundedVec<...>>`; a fixture containing only `BoundedBytes` cannot prove this
change. Attempting ABI1-to-ABI2 KEEP must reject before interpreting those old
external-identity bytes, preserve the old module hash/state, and leave its update
operable. Fresh ABI2 must separately pass changed-binary compatible KEEP,
inline/external transitions, owning aliases, late-trap rollback and bounded
cleanup. No legacy reader or conversion is proposed for the rejected old layout.
