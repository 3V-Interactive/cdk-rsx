# Store transitions and Rechain plans

Can another reducer install a prepared transfer into a different owner or
change how the transfer is applied? The [Kani harness](../../proofs/rechain-pure/harnesses.rs)
gives the plan to a second wrapper with a different write function.

```rust
let reducer = pure::<Transfers, _, _, _>(view(&source), decide, apply);
let wrapper = pure::<Transfers, _, _, _>(view(&neighbor), decide, wrong_apply);
let plan = reducer.prepare(&tx).unwrap().unwrap();
wrapper.commit(plan, 0, &CommitToken { chain: Transfers::ID }).unwrap();
```

Only dispatch constructs this token in applications. The SDK test can exercise
the commit boundary directly. The [fixture](../../proofs/rechain-pure/fixture.rs)
transfers an unsigned byte between the first and third fields of a private
record. A non-`Copy` plan holds the two new balances. An independent owner
starts from the same record and runs the same decision and write through
Store's ordinary `transition` method, without a chain or log.

## Checked scope

The native64 harnesses cover one synchronous action each with unwind bound 6
and unwinding checks enabled.

### Transfer, binding and interference

In `bound_transfer`, both three-byte records, the transfer amount,
authorization bit and chain ID are symbolic. The expected balances and
refusal order use separate 16-bit arithmetic.

- An existing writer blocks both paths before any business decision.
  With no writer, both paths give the same refusal for missing authorization,
  zero amount, insufficient funds or overflow. A refusal leaves all records
  intact. Rechain preparation leaves its owner untouched even on acceptance.
- A live plan permits a second reader and prevents a competing writer on its
  owner. The neighbor remains writable. Abandoning the plan releases its
  loan without applying a transfer.
- A wrong chain or another reader still holding the source prevents
  installation. Both source and neighbor retain their initial values.
  Once all readers leave, a writer can borrow the source again.
- Otherwise the original owner reaches exactly the same state as the
  unlogged owner. The middle field and every field of the neighbor stay
  unchanged. The receiving wrapper's write function would change the
  middle field. One cover reaches a debit of the entire balance and a
  credit to 255.

### Nested owners

In `nested_owners`, the SDK prepares a tuple shaped like
`(parent, (first, last))`. The three independent records each have two
possible initial values. For a transfer of one unit, the parent and last
child can lack funds and the first child can overflow. The harness checks
all eight combinations for left-to-right refusal order and unchanged state
during preparation. It checks that refusing even the last child releases
every earlier loan. If all three accept, the plans protect every record
through admission and the harness checks the three final records and
release of all loans after commit.

## Source and application boundaries

The [runner](../../tools/rechain_pure.py) stages the complete
[Rechain adapter](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer/pure.rs)
and [tuple implementations](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs).
It stages the [Store transition](../../../cdk-rsx/crates/cdk-rsx-store/src/binding/transition.rs)
including the ordinary owner macro invocation. Only the Hylix import and
macro invocation are omitted for the positive proof. The
[manifest](../../tools/rechain_pure.toml) pins the full inputs, including
the omitted regions. Each run compares staged sources with a fresh
reconstruction and requires every registered assertion and cover.

The fixture supplies independent `RefCell` bindings and minimal Store, chain
and error types. The loan result depends on all writes respecting that same
borrow. Shared backing, interior mutation, aliasing between children, parent
attachment changes, actual Store accounting and persistent storage remain
outside the proof. Nested tuples exercise preparation and successful commit.
They establish no rollback guarantee after a failing write. Dispatch,
history, IC traps, async execution and Wasm correspondence require separate
evidence.

Check each application's own decision and write with independent selectors.
Include neighboring fields and owners, resolve the route from the parent
again after dispatch, and verify that unlogged state cannot change replayed
results. Exercise real backing storage and reopening separately.

## Reproduction

Use a clean checkout and the [pinned Kani installation](kani-provenance.md).

```sh
python3 -B tests/verification/run.py test_rechain_pure
python3 -B verification/tools/checks.py audit rechain-pure
python3 -B verification/tools/rechain_pure.py all
```

The first two commands check source and tooling. The last runs both positive
harnesses and the `redirect-negative` control in separate suite directories.
Only the control exposes the prepared owner's field to the receiving wrapper
and substitutes its binding immediately before commit. Both owners start with
identical bytes. The control must fail exactly the registered
`NEGATIVE_CONTROL_RECHAIN_REDIRECT` assertion.
