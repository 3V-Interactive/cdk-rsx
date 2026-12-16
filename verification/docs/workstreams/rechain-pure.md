# Rechain pure reducer plans

Can another reducer install a prepared transfer into a different owner of the
same type? The [Kani harness](../../proofs/rechain-pure/harnesses.rs) gives
a plan to a second wrapper on purpose. It checks both owners by reading
their complete records independently of the projection.

```rust
let reducer = pure::<Transfers, _, _, _>(view(&source), select, reduce);
let wrapper = pure::<Transfers, _, _, _>(view(&neighbor), select, reduce);
let plan = reducer.prepare(&tx).unwrap().unwrap();
wrapper.commit(plan, 0, &CommitToken { chain: Transfers::ID }).unwrap();
```

This is an SDK test. Only dispatch constructs the token in an application.
The [fixture](../../proofs/rechain-pure/fixture.rs) transfers an unsigned byte
between the first and third fields. The selector returns
`(Value, Skip, Value)`. The decision receives just the balances and action.
The proof computes the expected result separately with 16-bit arithmetic.

## Checked scope

The native64 harness checks one synchronous preparation and at most one
commit, with unwind bound 6 and unwinding checks enabled. Both three-byte
records, the transfer amount, authorization bit and chain ID are symbolic.

- A busy owner blocks the snapshot. Selection can still refuse an unauthorized
  action. With no writer, preparation preserves both records and returns
  exactly the expected refusal for missing authorization, zero amount,
  insufficient funds or overflow.
- A live plan permits a second reader and prevents a competing writer on its
  owner. The other owner remains writable. Abandoning the plan releases its
  loan without applying a transfer.
- A wrong chain or another reader still holding the source prevents
  installation. Both records retain their initial values. Once all readers
  leave, a writer can borrow the source again.
- Otherwise the transfer debits and credits exactly the requested amount.
  The skipped field and every field of the other owner stay unchanged.
  One cover reaches a debit of the entire balance and a credit to 255.

The [runner](../../tools/rechain_pure.py) stages the SDK
[reducer traits](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs),
[pure adapter](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer/replacement.rs)
and [projections](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer/replacement/projection.rs).
It retains the Store owner macro invocation and the actual tuple, `Value`
and `Skip` implementations. It omits Hylix wiring, scalar marker
implementations and collection adapters. The [manifest](../../tools/rechain_pure.toml)
pins the complete input files, including omitted regions. Review changes
before updating the hashes. Each run compares staged sources with a fresh
reconstruction and requires every registered assertion and cover.

## What an application still needs to check

The fixture supplies two independent `RefCell` bindings and minimal Store,
chain and error types. The loan result depends on all writes respecting
that same borrow. It does not cover shared backing stores, aliases that
bypass the loan, interior mutation, Store scope accounting or persistence.
Dispatch, multi-reducer atomicity, IC traps, async execution and Wasm
correspondence remain separate obligations.

For a custom projection, use the application's actual selector, reducer
and projection, then check complete records or independent lookups before
and after installation. Include a neighboring owner, skipped fields and
untouched keys. Check that refusing, dropping a plan and failing installation
leave state intact. Exercise real backing storage and reopening separately.
The guarantees here apply only to the fixture and its selected SDK paths.

## Reproduction

Use a clean checkout and the [pinned Kani installation](kani-provenance.md).

```sh
python3 -B tests/verification/run.py test_rechain_pure
python3 -B verification/tools/checks.py audit rechain-pure
python3 -B verification/tools/rechain_pure.py all
```

The first two commands check source and tooling. The last runs the positive
proof and the `redirect-negative` control in separate directories. The control
changes only `plan.owner.install` to `self.owner.install`. Both owners start
with identical bytes. The control must fail exactly the registered
`NEGATIVE_CONTROL_RECHAIN_REDIRECT` assertion.
