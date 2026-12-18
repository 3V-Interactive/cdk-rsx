# A nested transfer through typed Store memory

Can a debit survive a refusal by the credit owner? The
[account example](../../proofs/typed-dispatch/accounts.rs) dispatches one
unlogged action through two independent Store memories. Each owner receives
the amount and its own record. The example uses an owned, non-`Copy` plan
with the original account and a new balance. Applying it checks that the
account still matches and writes only the balance. This is a fixture choice.
The SDK does not require copying an account into a plan.

```rust
let source = reducer::pure(from, debit, install);
let destination = reducer::pure(to, credit, install);
reducer::dispatch(&amount, &(source, (destination,)))
```

A single tuple dispatch prepares both decisions before the first write.
Splitting this into two dispatches can leave a debit applied on credit
overflow. The `early-negative` control checks that difference.

The [recorded transfer](logged-transfer.md) checks those owners through
Rechain. The [installed comparison](installed-transfer.md) uses the same
Rust callbacks on both Wasm widths and checks decision arithmetic and traps.

## What Kani checks

[The callers](../../proofs/typed-dispatch/cases.rs) retain two independently
initialized physical cells. After the write scope ends, they use the same
bindings in a new read-only Context. Each view resolves its slot again.
The observed records must also match separate reads through the original
typed allocation pointers. Both frames must close their loan counters.

- `balances` takes arbitrary `u64` balances, unrelated tags and amount.
  An independent `u128` rule requires exactly one outcome in order of
  priority. Zero, insufficient debit and overflowing credit leave both
  accounts unchanged. Every other transfer must succeed and produce the
  precise debit and credit in the intended owners. Both tags must survive.
  Five covers include a transfer that empties the sender and fills the
  receiver exactly, a partial transfer and each refusal.
- `conflicting_destination` transfers two units from three to seven with
  arbitrary tags. A writer already holds the credit account. In one case
  the binding is current and the caller must get `Borrowed`. In the other,
  the directory has reissued the slot at the same address with a new
  generation. The old binding must get `Stale` before inspecting the borrow.
  Both cases require the first owner's plan to release its loan, the
  existing writer to retain its loan until drop and both accounts to remain
  unchanged. Two covers require both outcomes.

Each control changes one behavior in an isolated stage and must fail only
at its [registered assertion](../../tools/typed_dispatch.toml).

| Control | Deliberate change | Witness |
| --- | --- | --- |
| `reverse-negative` | Bind debit and credit to opposite owners | The total still balances, but the wrong account is credited. |
| `omit-negative` | Discard the credit plan in the apply callback | Success returns with only the debit applied. |
| `early-negative` | Dispatch debit and credit separately | Overflow is reported after the first write. |
| `loan-negative` | Omit `DataMut` counter release | Both writes succeed and two outstanding loans block completion. |

## Source boundary

The [runner](../../tools/typed_dispatch.py) stages the complete
[Store dispatcher](../../../cdk-rsx/crates/cdk-rsx-store/src/reducer.rs),
the [transition implementation](../../../cdk-rsx/crates/cdk-rsx-store/src/binding/transition.rs)
with the Hylix import and expansion omitted, and the actual
[Memory and MemoryView implementations](../../../cdk-rsx/crates/cdk-rsx-store/src/binding.rs).
It selects the SDK fatal handler and reuses the [Store loans source builder](../../tools/store_loans.py)
for `ModuleRef`, guard bodies, resolution, counter checks and metadata.
The [supplied owner](../../proofs/store-loans/kani/support.rs) uses an
account payload in place of its original scalar. The metadata reuse case
removes and reinserts a directory entry while keeping its allocation live.

The proof assumes two distinct, correctly routed, initialized Global boxes
with fixture contracts, a healthy directory and exclusive access to one
frame at a time. It relies on the native compiler and Kani models for
allocation, borrows and pointer provenance. It does not prove root or Active
frame management, allocation reuse, parent membership, Nyxus persistence,
Hylix publication, upgrade compatibility, Rechain history, Wasm behavior or
IC rollback. The ordinary error and refusal properties cover this dispatch
only. A prior successful dispatch can survive a later refusal. Applications
with different callbacks or routes must check their own decisions, writes,
frame conditions and reachability.

## Reproduction

Run from a clean checkout with the [isolated Kani installation](kani-provenance.md).
The native64 harnesses use checked unwind bound four with a separate
`memcmp` bound of 36 for the 32-byte contract comparisons. Each positive
harness has 150 seconds and each control has 90 seconds. The first two
commands check source selection and admission. The last runs both positive
harnesses and the four designated failures in fresh directories.

```sh
python3 -B tests/verification/run.py test_typed_dispatch
python3 -B verification/tools/checks.py audit typed-dispatch
python3 -B verification/tools/typed_dispatch.py all
```
