# Reusing a Store slot and its Nyxus allocation

When two owners occupy the same address at different times, what keeps an
old handle from borrowing the newer owner's data? This
[pair of Kani checks](../../proofs/nyxus-lifecycle/cases.rs) holds the
address, directory slot and binding epoch fixed. The generation must change.

Run `python3 -B tools/test.py run --task proof:nyxus-lifecycle` on a clean
checkout with the repository's isolated Kani installation. The
[source selection](../../tools/nyxus_lifecycle.py) and
[obligation inventory](../../tools/nyxus_lifecycle.toml) cover four runs.

1. Start with one live 16-byte neighbor in a supplied, aligned 256-byte
   [slab](../../proofs/nyxus-lifecycle/slab.rs). Create a detached Store
   module. Read its scalar, release the pending owner, and check the
   directory entry, slab header, neighbor and loan count. The `retire`
   harness checks the `vacant` predicate, including the directory free
   list, physical slot and its terminating link.
2. The `reuse` harness constructs a fresh fixture satisfying the same
   predicate, including the previous handle. Only the free link is
   initialized in the vacant cell. Create and bind a second module at
   the same relative address. Keep its write
   guard live while trying the old handle. Both old reads and old writes
   must return `Stale`. A borrow conflict would give a different result.
   Check the new value, write its complement, release and retire the
   second owner. The neighbor and list header must remain intact. Cover
   a maximum first value, and zero and maximum replacement values.
3. In separate controls, omit the generation comparison in directory
   resolution or return the wrong slot to the slab. Require each control
   to fail only its designated assertion. The second control inspects the
   free list immediately after retirement, before a new allocation.

The trace uses selected [Store create and release](../../../cdk-rsx/crates/cdk-rsx-store/src/scope.rs),
[directory operations](../../../cdk-rsx/crates/cdk-rsx-store/src/backend.rs),
[Nyxus allocator entry methods](../../../cdk-rsx/crates/cdk-rsx-engine-nyxus/src/allocator.rs)
and [heap allocation and release](../../../cdk-rsx/crates/cdk-rsx-platform/src/transient.rs).
Both span acquisition and span release have explicit panic bodies.
Reaching either one would fail this check. The trace starts within a
partial slab and leaves the neighboring allocation live.

## What remains conditional

The supplied private heap replaces provider dispatch. The fixture starts
with exclusive ownership, uses the mixed priority band and checks the
range against the supplied span. Its directory uses Global allocation and
the [Store loan fixture](../../tools/store_loans.py) supplies a healthy
context. It omits the native destructor registry. The [frame](../../proofs/nyxus-lifecycle/frame.rs)
invokes the pending destructor directly and checks quiescence. It does
not execute the entire actor finalizer.

These native 64-bit checks use arbitrary `u64` payloads, unit children,
unwind 4 and `memcmp` unwind 36. They share the observable handoff
predicate. The second check reconstructs the state in its own allocation.
It cannot establish that the predicate captures every property of the
first allocation, including pointer provenance. The proof assumes the compiler and
verifier's pointer, allocation, thread-local and standard library
semantics. It leaves page ownership, arbitrary histories, full Rust
aliasing rules, other size classes, Wasm and retained upgrades open.
