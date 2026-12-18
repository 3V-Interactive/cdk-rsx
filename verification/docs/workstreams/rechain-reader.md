# Rechain Reader gap and acknowledgement checks

The [runner](../../tools/rechain_reader.py) selects contiguous statements from
[Reader](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/mod.rs). The
[manifest](../../tools/rechain_reader.toml) pins the complete Reader module and
the two authored Rust files. Changes require review of the selections and their
surrounding context. The source guard checks the production hash width, fixture
seams, obligation inventory and control labels. The runner rebuilds and compares
the staged source when consuming each result.

## Claims and bounds

- **Beginning a poll.** The proof takes any 64-bit cursor, either initialization
  state, a block limit from 1 through 1,000 and zero or one saved depth-one
  redirect with arbitrary 64-bit start and length. It runs the window arithmetic,
  clipping loop and source request choice from `View::begin`. An independent
  128-bit interval calculation predicts the retained archive intersection and
  local request. The source must get exactly the leading gap, or a zero-length
  probe for an uninitialized cursor. Covers include a missing or discarded
  route, an archive covering the cursor, a local gap, a probe, saturation and
  exhaustion at the upper bound.
- **Applying a prefix.** The proof supplies zero through two contiguous,
  already verified and decoded actions. Their end fits in a 64-bit cursor.
  The callback may acknowledge any supplied prefix on success or error.
  The selected `View::apply` statements must skip the callback on empty input,
  retain an application error, initialize the cursor and advance by exactly
  the accepted count. A zero acknowledgement preserves the previous hash and
  its presence bit. Otherwise the saved hash must be the last acknowledged
  32-byte value. Covers include partial acceptance on error with distinct
  hashes and complete acceptance ending at the maximum cursor.

The [fixture](../../proofs/rechain-reader/fixture.rs) records up to two
successful enqueue calls in call order. At source selection there is at most
one archive, so its slice is already sorted. Principals and callback names
are represented by distinct constants. The hash inputs are arbitrary. A
plain mutable cursor stands in for a successful Store write. The
[harnesses](../../proofs/rechain-reader/harnesses.rs) use native64 Kani with
unwind 33 for byte comparisons, with unwinding checks enabled.

This scope excludes actual queue ordering and admission, multiple redirects,
network progress, hash computation, decoding, stale poll checks, overlarge
acknowledgements, redirect publication, generation changes, persistence and
IC rollback. The two fragments are checked independently. The
[SDK tests](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/tests.rs)
exercise reopening and application-level behavior.

## Reproduction

Run in a clean checkout with the [pinned Kani installation](kani-provenance.md).
The [shared runner](../../tools/source_kani.py) checks the staged Rust
against the source selection and seals each suite's receipt separately.

```sh
python3 -B tests/verification/run.py test_rechain_reader
python3 -B verification/tools/checks.py audit rechain-reader
python3 -B verification/tools/rechain_reader.py all
```

The first two commands only check tooling and source admission. The last runs
`proof` and two semantic controls with separate receipts. The `gap-negative`
stage restores the two source-selection expressions preceding `aa0db8f6b`.
With the cursor at 1 and a saved archive starting at 2, the old choice omits
the local request. The `prefix-negative` control falsely expects a partial
error accepting one of two actions to save the second hash. Each control
requires exactly its designated assertion to fail at the registered site.
