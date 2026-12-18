# One recorded transfer through two Store owners

A history entry and both account writes must describe the **same action**.
The [joined harness](../../proofs/logged-transfer/cases.rs) constructs a
single nested Store tree, binds it to a Rechain chain, and submits one
amount. Each owner prepares its own plan before recording admission.
Replay obtains its amount from the saved payload and applies the same
[account callbacks](../../proofs/typed-dispatch/accounts.rs) directly to
local copies of both original accounts.

```rust
let source = reducer::pure(from.view(&access), debit, install);
let destination = reducer::pure(to.view(&access), credit, install);
let tree = recorded::<Transfers, _>((source, (destination,)));
```

## What must agree

The balances, private tags and amount range independently over `u64`.
The chain starts empty and admits one public record. The record hook
can refuse the action. The byte limit either fits exactly or falls
one byte short. Seven covers require two kinds of success and all five
refusals to be reachable.

1. Independently compute the result with widened arithmetic. Check the
   precise priority of zero amount, insufficient debit, overflowing
   credit, record hook refusal and insufficient local bytes.
2. On any refusal, check both original accounts, an empty history,
   unchanged sequence, tip and byte charge, and an untouched listener.
   This includes a late refusal after **both** owners prepared.
3. On success, check each balance and tag against its original account.
   The listener must observe the original action, block zero, the next
   sequence and exactly one record. Read both owners through a fresh
   query scope and compare with the original physical allocations.
   All scopes must close with no outstanding Store loans.
4. Inspect the first retained slot after Rechain saves the block. Check the
   projected header, opening, tip, exact byte charge and all eight payload
   bytes. Replay must succeed and produce the same two accounts as the
   live dispatch. Keeping the sum unchanged alone would miss a reversed
   transfer.

The [runner](../../tools/logged_transfer.py) checks the source inventories
of [typed dispatch](typed-dispatch.md) and [Rechain admission](rechain-admission.md),
then requires the same Store reducer and transition sources in both
selections. The joined stage uses typed Store bindings for the live
transfer and query. It includes the SDK's
[recorded adapter](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs),
[dispatcher](../../../cdk-rsx/crates/cdk-rsx-rechain/src/lib.rs) and
[Reactor error conversion](../../../cdk-rsx/crates/cdk-rsx-reactor/src/error.rs).
Each deliberate fault must break only the joint assertion while keeping
the same seven covers reachable.

| Control | Fault |
| --- | --- |
| `payload-negative` | Toggle the high bit of the final byte before recording. The projected tip still agrees. |
| `refusal-negative` | Commit the prepared tree just before returning storage refusal. |
| `credit-negative` | Suppress increases in the shared install callback. Replay agrees with the live debit, but both lose the credit. |

## Assumptions and limits

The two typed cells are supplied initialized Global allocations in a
healthy Store directory with exclusive frames. The retained chain uses
the [admission fixture](../../proofs/rechain-admission/context.rs) with a
fixed eight-byte payload and eight-byte projected header. A public zero
opening contributes another 32 bytes. The 48-byte charge is specific to
that fixture. The projected chain uses an ordinary borrowed state cell and
a two-entry array. Its link repeats the first payload byte. There is no
claim about cryptographic commitments, Wire serialization, certification,
persistent allocation, direct stable recording, multiple actions, trap
rollback or installed Wasm. The earlier [admission check](rechain-admission.md)
covers a budgeted read on a separate fixture. This harness reads the retained
bytes directly. Its replay checks the returned plans and writes on account
values. It does not open a second Store or execute a replay thunk.
Other record policies and reducer trees need their own correspondence arguments.

## Reproduce

Use the [isolated Kani installation](kani-provenance.md) in a clean checkout.
The native64 check uses unwind 4, a separate `memcmp` bound of 36 and a
300-second timeout per harness. The refusal control allows 420 seconds
because it also executes the two writes on the refusal path. It must
fail at the designated assertion. A timeout does not count.

```sh
python3 -B tests/verification/run.py test_logged_transfer
python3 -B tools/test.py run --task proof-audit:logged-transfer --task proof:logged-transfer
```
