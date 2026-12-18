# Check that a wallet backs every open bid

Start with five units. Place bid 1 for two, then bid 2 for three. Cancel
bid 1. A wallet can still sum to five after returning the wrong amount.

| After cancellation | Free | Held | Value of open bids |
| --- | ---: | ---: | ---: |
| Correct | 2 | 3 | 3 |
| Wrong release | 3 | 2 | 3 |

The [application model](../../proofs/dex-bids/Bids.tla) keeps the wallet
and book private. Each decides from its own state and the action. Its
local checks require nonnegative balances, a constant wallet total, an
allowed change of two or three units, and a valid book. Replay agrees
with the faulty design, too. The relationship between owners catches
the error.

```tla
Joint(m) == m.wallet.held = m.bids[1] + m.bids[2]
Backed == L!State(chain.memory,Private,Joint)
```

This example deliberately leaves the local change check weak. For an
actual wallet, also require the exact amount named by the cancellation.
Keep the joint invariant as an independent check on the whole book.

## Try it as an application

Copy [Bids.tla](../../proofs/dex-bids/Bids.tla),
[Bids.cfg](../../proofs/dex-bids/Bids.cfg) and
[Priority.smt2](../../proofs/dex-bids/Priority.smt2) to an empty directory.
These are application inputs. Use the consumer CLI for the libraries.
With the [pinned jar](async-delivery.md#run-the-checks) and Z3 4.15.4, run

```sh
cdk-rsx model check --target portable --model Bids.tla --tlc-jar "$jar" --out-dir correct \
  --witness NeverReleased --witness NeverMismatch --witness NeverBusy \
  --witness NeverTrap --witness NeverFunds
cdk-rsx model export --target portable kit
lib=kit/verification/proofs/owner-collections
cat "$lib/OwnerCollections.smt2" "$lib/Ordered.smt2" Priority.smt2 | z3 -in
```

TLC explores 199 states with two bid IDs, two prices, optional traps and
a three-record history. Look in `correct/NeverReleased.log` for the
cancellation above. In a copy of the configuration, set `WrongRelease`
to `TRUE` and remove only `Backed`. Rerun with `--config`, a fresh
output directory and just `--witness NeverUnderfunded`. All 199 states
still satisfy `PrivateOnly`. Restore `Backed` with the fault enabled.
The same three actions now violate the invariant.

The [ordered collection](owner-collections.md#choose-the-best-crossing-order)
query is a separate example with three symbolic bids. One lower bid arrives
before two higher bids at the same price. Prices and arrivals are unsigned
32-bit integers. The higher price leaves room for a limit one tick above it.
Expect `sat unsat sat unsat sat sat`. The two unsatisfiable queries rule out
a challenger to the specified winners and a discrepancy after selection and
removal. The final two queries exhibit errors from ignoring price or reversing
tie order. This example assumes unique increasing arrival numbers.

In the repository, `downstream:dex-bids` runs the [regression](../../tools/dex_bids.py)
against the CLI and its export. The source audit pins all three design files.
The faulty joint check must exit with an error and write a non-importable
`refuted` summary naming `Backed`. The runner checks the model, configuration
and TLC identities and compares all four states with the private witness.
Neither example verifies a
Rust exchange, user authorization, actual fills, settlement or recovery.
