# Store finalization with two boxed record types

The [Store finalization runner](../../tools/store_finalization.py) adds
`mixed` and `mixed-negative` to the [batch 14 contracts](store-completion-batch14.md).
The six earlier Kani suites retain their original single-type carriers, selected
source fragments and scope. The new pair uses one identical staged program and
selects different entry points with `--exact`.

## What the proof checks

The [caller](../../proofs/store-finalization/kani/mixed.rs) supplies an empty
retained directory, an empty pending list and three live two-byte slots in the
[four-slot Storage fixture](../../proofs/store-finalization/kani/storage.rs).
Two independent symbolic bytes determine the new values. The third slot is a
stable neighbor. A symbolic Boolean selects ordinary success or a returned
`Error::WrongOwner`. Both outcomes must run the full selected write finalizer.

The caller reserves capacity for two entries and supplies decoded snapshots
matching the initial slot bytes. The SDK publication suffix allocates two
independent boxes. Both remain live while the caller mutates their distinct
values and marks both dirty. The complete records loop flushes them through the
two monomorphizations of the SDK's `Buffered<T>` codec path. The stable images
must change from `[!scalar, 0]` and `[0x55, !stamp]` to `[scalar, 0]` and
`[0x55, stamp]`. Each change requires a write because a byte cannot equal its
complement. The three initialization writes plus exactly two further writes
therefore establish one write per dirty slot.

Five assertions require the original callback result, exact writes, an
unchanged neighbor and live/retired partition, one drop per boxed snapshot
inside Store Active, and one supplied storage finish after Store exit.
Two mandatory covers reach success with `(0, 255)` and ordinary error with
`(255, 0)`. The negative reuses this helper and asserts that the second slot
still holds its old bytes. Admission requires that exact assertion to fail,
both covers to be reached, and all other obligations to pass.

## Source correspondence and limits

The [closed carrier](../../proofs/store-finalization/kani/carrier.rs) replaces
the erased field of [FrameEntry](../../../cdk-rsx/crates/cdk-rsx-store/src/hylix.rs)
with an enum holding either `Box<Buffered<Row>>` or `Box<Buffered<Stamp>>`.
The runner checks that reversing the field substitution and each typed
publication suffix recovers the SDK source. Each enum branch delegates to the
corresponding generic flush. The original complete cleanup, natural destruction
and reversible exclusive Storage parameter threading follow batch 14.

This is a finite two-type result. It leaves the erased vtable and ABI, native
module pins, cache miss and decode, real provider entry and exit, Arena,
Nyxus and installed IC behavior open. The supplied snapshots, valid live keys,
Global allocator, native TLS, standard library and verifier models are lower
boundaries. Neither callback outcome models a trap or rollback.

## Reproduction

Use a clean checkout and the [pinned Kani installation](kani-provenance.md).
The unwind bound is four with the existing `memcmp.0:36` override. The
90-second harness and 180-second process limits apply to both suites.
Timeouts and incomplete reports fail admission, including on the negative.

```sh
python3 -B tests/verification/run.py test_store_finalization
python3 -B verification/tools/store_finalization.py mixed
python3 -B verification/tools/store_finalization.py mixed-negative
python3 -B verification/tools/store_finalization.py audit \
  --output /original/output --seal-sha256 ORIGINAL_SEAL
```

Audit each original separately. The [manifest](../../tools/store_finalization.toml)
binds both entry points and the same helper to their source obligations.
The runner's `all` action also includes the previous six suites, two changed-body
controls and the separate native fixture.
