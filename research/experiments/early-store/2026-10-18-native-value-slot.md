# Bounded immutable native payload slots

This SDK prototype targets repeated tiny payload Cell resources in Takt. Corrected
heavy instruction spans attribute 10.82% to Cell reads, 14.57% to retain/release,
6.90% to reclamation and 4.61% to resource creation. The prototype has not yet
been measured on IC; these categories motivate it, not predict its gain.

`retained::ValueSlot<T, INLINE>` implements Retained and Copy. `new(write, value)`
lowers a fitting `T::Slot` into its private inline payload; a larger slot uses an
ordinary `Cell<T>` fallback. `get(read)` lifts a detached T. Scoped services use
`memory.service(&slot).get()` and construct with
`memory.create(|write| ValueSlot::new(write, value))`. The view has no set/edit or
raw reader accessor, and the slot has no Codec. Native parent heads account for
its owning edges through the ordinary Retained visitor.

Compile-time slot size selects the inline or Cell representation. No runtime
tag is stored/tested, and only the selected representation enters the graph.
Native writes initialize all padding; Retained's unaligned I/O contract avoids
imposing T::Slot alignment on a large fallback. The visitor reads only the
selected representation and preserves repeated aliases exactly. Copying an inline
slot preserves its descendant handle identities; fallback copies share one Cell
identity. Existing Store cycle/rank, ownership, attach/detach, per-command
finalization, bounded reclamation and IC rollback machinery remain unchanged.
There is no local-ID accounting, extra journal or new cleanup protocol.

The native ABI/complete graph includes the inline capacity, selected layout and
complete selected native descendant declaration. Changing capacity or a descendant changes
its contract. Large slots retain the old Cell allocation bound rather than
making the containing Takt head grow with the generic T size. Native tests cover
a complete 1,048,512-byte fallback slot. Wasm qualification remains separate.

Nine focused tests passed: zero resource allocation for a fitting slot, exact
threshold/fallback selection, owning alias multiplicity and scalar replacement,
fallback identity/owner denial, immutable dynamic snapshots, scoped read-only
views, detach/reattach, reopen, invalid bytes and zero padding, unaligned native
reads and huge-alignment fallback heads, contract discrimination and full previous
payload capacity. The complete Store and Collections native gate at
`28d459997b3060795d83a31ec3ab020139d1e82a` then passed 869 tests in 122 groups,
with no failures or ignored tests. Its wall time was 193.974 seconds: 169.863
seconds before the first test executable and 24.111 seconds for tests plus
doctest compilation. Cargo reported 2m49s initial compilation and no target-lock
waits. The source worktree includes the earlier cache experiment; integration
imports only the independent ValueSlot commits, `7c484f57` and `28d45999`, onto
the qualified SDK base. Takt owns that integration's focused tests and matched
performance qualification. Native tests do not establish an IC speedup.

The focused/full logs, runner, timing result and source hashes are archived under
`native-value-slot-evidence/`. No unchanged full suite is required solely for
this documentation update.

Measured application slot sizes are Fourcans D 264–320/E 4 bytes and Chat D 256/E 40.
Takt is independently testing D 384/E 64 capacities. Dynamic native vectors/bytes
can still own separate resources, and lifting them can still copy; this change
does not claim to eliminate all native allocation or access overhead. The clean
SDK commit depends on the unchanged-reference trait from `789c8b2d`, not the
unaccepted reusable Write-cache candidate `26504194`.
