# Where the DeFi proofs stop

The highest priority is to check that an observed operation belongs to the
**same transition relation** used in the proof. A change to one exchange
model excluded a trade we observed on installed Wasm. Induction, native
comparison, installed comparison and the app's accounting adapter all
succeeded on that build. Checking the actual relation rejected the trade.

This follow-up to the [three protocol trials](../2026-12-17-defi-math/README.md)
was an investigation. It left the application rules and SDK unchanged.
[Implementation assignments](../../../../verification/docs/downstream-proof-next.md)
separate the reusable checks from decisions for each protocol.

## Coverage by business action

A new TLC run counted the original action sets. Refusals check useful
properties such as authority, slippage and unchanged state. An overall
transition count says little about which economic branches the model visits.

| Original graph | States × actions | Commits | Refusals | What to add |
| --- | ---: | ---: | ---: | --- |
| Range | 55 × 8 | 89 | 351 | Different LPs, partial crossings, collection and reopening in the joint proof |
| Two-hop exchange | 208 × 18 | 662 | 3,082 | Fee thresholds, changing liquidity and competing withdrawals |
| Lending | 200 × 49 | 266 | 9,534 | Whole-lot solvent closes, repeated partial exits and residual claims |

Of 13,984 edges, 1,017 were commits. Ten were successful liquidations,
none a solvent full close. The original enumeration and its match with
native code remain valid inside the fixed action sets. The separate
installed whole-lot regression was already present.

## A corrected Rust rule can diverge from its model

We reused the original lending `Market.tla` operators in a wrapper with
a different action set. Start empty. Deposit 4,000 for the first lender
and 5,000 for the buyer. Deposit the borrower's collateral and supply
the 4,000. Post the high price, borrow the face amount, lower the price
and attempt liquidation at the indicated limits. Run the same setup on
a fresh installation per row. A refusal preserves the serial.

| Debt, lot count, price change | Unchanged TLA+ at both limits | Rust and fresh installed Wasm |
| --- | --- | --- |
| 150, two lots, 200 to 80 | Accepts 152 and 153. Charges 75 for zero lots, leaves 75 due. | Refuses 152. Charges 153 for two lots, clears debt and credits 3 to the borrower. |
| 110, one lot, 220 to 130 | Accepts 124 and 125. Charges 55 for zero lots, leaves 55 due. | Refuses 124. Charges 125 for one lot, clears debt and credits 15 to the borrower. |

The model's `Sell` handles shortfalls and ordinary half sales. Rust also
closes dust or indivisible lots in full. Feeding the model's incorrect
steps through the lending adapter yielded `Sale 75 75` and `Sale 55 55`.
Both satisfied the stable-asset model's `Next`, `FirstLoss` and state
predicates. The projection had dropped the collateral. A direct transition
check needs an independent user property over the relevant fields too.

## A model can exclude a real trade

The exchange's `Balance.smt2` originally defined `Next(s,a,t)` by
`t = applyStep(s,a)`. In a second copy, we additionally required that
every trade have gross input different from 115. We kept Rust, the
TLA+ router and the scenario unchanged. Each copy was separately built,
installed and checked against its own model digest. The following
observations held for **both** packages.

- The solver passed 38 obligations. Other amounts still witnessed reverse
  trades. Coverage ranged over the declared `Next`.
- Rust matched all 3,744 router edges. The installed run matched 25 steps.
- The adapter accepted 162 funded native rows and 13 funded installed
  steps. It checked the result of `applyStep`.
- Action 11 actually committed a reverse trade of 115 with 72 intermediate
  units and 55 output. Pool reserves moved from (1000,1200,900,1300) to
  (945,1272,828,1415). The original `Next` admitted this exact transition.
  The altered relation rejected it.

The SDK comparison correctly reported agreement with the **router**.
The app had no mechanical connection from those edges to the SMT relation.
Even matching file hashes cannot establish that connection.

An independent model-only control excluded 130 instead. Both funded
forward edges then failed direct membership. Of twelve edges entering
the funded subset, six ended outside `Initial`. All twelve satisfied
all joint invariant components and safety. One path withdrew after the
first pool opened and before the second. Preservation from a checked
mid-run state can still be useful. Reachability from initialization needs
a separate derivation.

## What users could observe

Each result below ran through the app's Wire interface on a fresh
PocketIC installation using synthetic funds. These are policy boundaries
to resolve before making broader claims.

- **Lenders.** The shock left 5,508 distributable units and two holders
  with 4,000 and 2,000 shares. Full exits paid 3,672 and 1,836. Splitting
  the first exit into twenty 200-share burns with zero minimum paid 3,668
  and 1,840. A late borrower deposit settled before the second exit.
  The two scenarios recorded 32 and 51 steps. They checked balances and
  ledger effects. The 51-step trace has no original graph comparison.
- **Residual claims.** Two lenders supplied 300 each. The borrower
  borrowed 600 against one lot at 1,000. A fall to 1 and a liquidation
  for 1 left one unit of net assets. Both 300-share burns returned
  `Slippage` even with minimum zero. The claims were unchanged. This
  demonstrates a state with no immediate individual exit. Future funding
  or a separate wind-down policy could change the result.
- **Routed exchange.** With both pools at one million per side, gross
  inputs of 15,228 and 15,229 quoted outputs of 14,701 and 14,700.
  The first fee jumped from 40 to 42 when the rate moved from 26 to 27
  basis points. After reopening the first pool with ten million on its
  output side, a two-unit input paid one unit in first-hop fees at a
  nominal 21 basis points under a cap of 24. A cap of 20 or minimum
  output of eight refused without a write. The minimum of seven succeeded.
- **Range exchange.** With liquidity 1 and 10,000 and square-root price
  moving from 1 to 1.25, the trader paid 1,507 for 1,090. The lower band
  took two input units including a fee of one and contributed zero output.
  The aggregate order respected its limits. Independent reserve checks,
  fee collection and both LP exits succeeded.

Changing the lender model to drop a credit or round the first burn up
still passed its 19 obligations. The individual error bound permits
either rounding direction. Requiring exact credit and a floor bound on
the first exit caught each change independently. In the range model,
multiplying the fee numerator by ten passed 30 checks. Adding an exact
fee bound caught it. These were isolated model controls. The other
arithmetic and Rust tests have their own scope.

## History-based exclusion needs both time and complete coverage

**Follow-up decision.** Use the [fixed-budget payout design](payouts.md)
for new withdrawals when its contract holds. The following probes explain
why searching the ledger is a poor default. Limiting one response does
not limit total work.

The [IC interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
allows a bounded call to leave the effect unknown. The
[ICRC-1 time policy](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-1/README.md#transaction-deduplication)
is provider dependent. The pinned [admission check](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/common/ledger_canister_core/src/ledger.rs#L237-L253)
checks age before duplicates and accepts equality. The
[transfer path](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/icrc1/ledger/src/main.rs#L540-L564)
can commit the payment before an asynchronous archive step.

We repeated two direct ledger probes. No RSX recovery application was
running in these probes.

1. A paid transfer returned `Duplicate` on retry, then `TooOld` at 25
   hours. A changed fee returned `BadFee`. The quiet log stayed at four
   blocks. A deliberately expired, zero-amount [ICRC-2 approval](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-2/README.md)
   from a separately funded synthetic account returned ledger time beyond
   cutoff without changing balances, an existing allowance, supply or log
   length. An unfunded account received `InsufficientFunds`. This is a
   provider-specific research observation. It is neither evidence of
   nonpayment nor a recommended production clock service.
2. Payment 2 moved to an archive with its value unchanged. The ledger
   length was 107, the archive length 103. Asking for IDs 100 through
   106 gave an archive referral for three blocks and four local blocks.
   Both endpoints returned at most 100 blocks. Compare the
   [ledger implementation](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/icrc1/ledger/src/lib.rs#L1101-L1156)
   and [archive implementation](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/icrc1/archive/src/main.rs#L360-L389).

Replicated `icrc3_get_tip_certificate` returned no certificate. An ordinary
query returned one. Distinguish trusted replicated calls to a configured
provider from independently verified [ICRC-3 certificates and hash chains](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-3/README.md).
The [existing reader](../../../../verification/proofs/icrc-history/ICRCHistory.tla)
assumes authenticated inputs and accumulates the whole suffix.

A small ordering argument ruled out a debit only given a checkpoint before
the first send, immutable request identity, a trusted strict provider cutoff
observation, a later snapshot and complete classification of every intervening
payment. Equality, early snapshot, late checkpoint, a gap, a longer
acceptance horizon or clock rollback each admitted a counterexample.
Missing premises leave the result unknown.

## Reusable checks that failed to distinguish histories

- A synthetic owner hid a retry bit. Four graph edges and the depth-one
  prefix check matched. At depth two, a retry returned 14 after reservation
  and 12 after reservation plus retry. Including the bit fixed the conflict.
- Moving an item between two variable-length mock wallets during refusal
  preserved their concatenation. All 62 prefix probes missed the change.
  Length prefixes exposed it at the first refusal. This tests the
  [projection convention](../../../../verification/docs/workstreams/reducer-graph.md),
  without establishing a Store defect.
- Adding a vote to the touched row in the [directory model](../../../../verification/proofs/owner-indexes/Directory.tla)
  preserved its structural checks and 46-state count. A separate content
  invariant caught the first write. A mathematical directory with arbitrary
  observed keys passed 26 checks. An extra credit survived 23 weaker checks
  and failed the exact amount guarantee. A stale reverse link separately
  failed index preservation. These are logical laws. The existing native
  [register comparison](../../../../verification/proofs/owner-indexes/StreetRows.tla)
  exercises a different action set.
- With actual [workflow templates](../../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/trace.tla)
  and a synthetic single-node workflow, an independent payment was reachable
  but could not advance the trace. In a separate race, either actor could win
  in isolation. A diagnostic joint monitor rejected two winners after 46
  states and found a winner and loser. The shipped monitor deliberately
  accepts one execution ID. These were template tests, without installed
  Takt applications.

## Reproduction boundary

Five read-only investigations started from unified commit
`7ded271572625390e87c034f72e784d133d10228`, SDK tree
`8ef4236b5cef6bac8ec5ead93aea2e964b3f5784`, verification tree
`4cb19829144fb74dbfca2ac72170fe2f7633fcb5`. The coordinator repeated the
controls, built fresh private packages and ran ten successful local application
sessions. A successful session means its assertions held, including assertions
that reproduce a limitation. The applications use fixed arrays, private Store
transitions and direct ledger calls. They do not exercise generated Takt,
Rechain replay, growing collections or application upgrades.

The ignored `playground/defi-gap-review/README.md` lists the local drivers.
The original apps under `playground/defi-math/` remained unchanged.
The packaged CLI was 0.1.5 with 67 crates, TLC 1.7.4, JDK 21 and Z3 4.15.4.
Use a fresh private stage. The workstation's default CLI was 0.1.2 and
lacked the model commands. The ledger release was
`ledger-suite-icrc-2026-03-09` at `cf41372e3d4dc1accfe2c09a7969f8bddc729dc1`.
Source inspection and exercising its released binary were separate checks.

| Input | SHA-256 |
| --- | --- |
| Private source archive | `c63c3067b9d77830a216fc211e5de685b94b9ed43ce9b3c081e3a28a2df41af5` |
| CLI | `19c184c1ff18e6cc6c022f93f0eee28125c62e027ca2e15f055c9aa5f3b7c51f` |
| Range Wasm | `c9aa6cbe43e95c9a66887fb4ce9c0a184865616ed16217c4a0ca26ff9a163983` |
| Routed exchange Wasm | `c54bcd292e96c05789c4115de234caa09f67ce9a4fedcdd8b3a2ef2967ebc43b` |
| Altered model build Wasm | `81ad757505f58f92047afb7e17b07c1557ae784db8ebdce7c3d6eadd7db342bf` |
| Lending Wasm | `51347cb29ae97446d51ee0a231e4b869e69566fd1888fffa65978761bec2fce5` |
| Ledger Wasm gzip | `354dd6ecfdc72b5409805b31dea22c9db11df6e14095a5a68924eb63535e6d8a` |
| PocketIC | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
