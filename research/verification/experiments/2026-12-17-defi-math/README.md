# Composing liquidity, lending and ICRC settlement proofs

A fee change exposed the same withdrawal problem in three applications. A
user could have 1,000 units held against an unpaid transfer indefinitely.
Releasing the hold on expiry alone would also release an indistinguishable
payment that had already succeeded. We tested the two histories separately,
then built a fourth application to try a restricted proof of nonpayment.

All balances were synthetic. These are local RSX prototypes with deliberate
failure controls. The results describe their specific rules and models.
They do not qualify a production deployment or an implementation of any
reference protocol.

## What the three applications checked

| Prototype | Independent arithmetic and native comparisons | User property and scope |
| --- | --- | --- |
| Two adjacent liquidity bands | 24,100 exact rational comparisons with Rust. 440 native transitions across 55 projected states. | Charge enough to cover each segment, round output down, enforce slippage and keep principal redeemable after LP fees. One owner per band. |
| Two-hop exchange across three assets | 624,302 pricing cases, 194 round trips, 3,744 native transitions and 25 installed steps. | Enforce the user's rate cap and output minimum, and settle the intermediate asset to zero in one turn. The fee hook is local and synchronous. |
| Floating-rate lending | 182,874 successful liquidation cases, eight arithmetic claims, 9,800 native transitions and 32 installed steps. | Quantify debt rounding, allocate liquidation proceeds, use the reserve before lender claims and isolate unsettled deposits. Four members and a trusted price feed. |

The examples draw on [concentrated liquidity](https://app.uniswap.org/whitepaper-v3.pdf),
[transient settlement](https://docs.uniswap.org/contracts/v4/concepts/flash-accounting)
and [collateral liquidation](https://aave.com/help/borrowing/liquidations).
Their parameters and policies are specific to this experiment.

**Totals alone missed incorrect pricing.** In a deliberately faulty
exchange, rounding the fee down paid 171 instead of 169 units while all
assets still balanced. A separate comparison of the actual trade with
the pricing rule caught the error. A downward rounding mutation in the
range exchange let a trader pay 1,202 instead of 1,204 for the same 926
units. The LP coverage and implementation checks served different purposes.

**Whole lots and accrual produced real prototype defects.** A liquidator
could pay 150 for a lot worth 80. The corrected full solvent sale of two
such units costs 153, retires 150 and credits 3 to the borrower. A second
case paid too large a bonus on a lot worth 130 against 110 of debt. The
new rule charges the larger of the debt and the lot value less the
integer part of 5% of the debt. The buyer pays 125 and the borrower gets
15. Both examples passed installed checks. Separately, calling an idle
loan's accrual routine hourly changed 800,000 into 885,895 due after one
year. Preserving remainders and resetting on scheduled anniversaries made
hourly and annual observation agree at 864,000 for unchanged utilization.

**Correct loss allocation still leaves losses.** In the installed shock
scenario, 1,587 of debt remained against collateral worth 968. The buyer
paid 922. The reserve absorbed 17 and lenders lost 648 against the amount
owed. They redeemed 3,672 and 1,836, each 91.8% of original principal.
The aggregate accounting proof assumes the supplied amounts and prices.
It cannot ensure a fair feed, available liquidators or recovery of principal.

**Who gets paid matters independently of the total.** A follow-up model
starts once debt is retired. Two lenders own the entire supply, each with
an entitlement of at least one unit. Each redeems its whole position while
the asset value is fixed. An unrelated deposit can settle between exits.
The first receives its rounded-down share and the second the remainder.
Either order pays each lender within strictly less than one unit of its
exact share. All 19 checks passed. Diverting a unit to the other holder
kept the total correct and violated both the entitlement and isolation
checks.

We reversed the redemption order on another fresh installation of the
same Wasm. Both 32-step traces matched the native graph and both closing
sequences satisfied the individual model. An unrelated 4,000-unit credit
landed between exits. Both orders paid 3,672 and 1,836 to the respective
holders. Changing the split by one unit failed both witness checks.
This model excludes partial redemptions, new funding, concurrent interest
and subsequent lending.

## How composition changed the rehearsal

The [induction runner](../../../../verification/docs/workstreams/induction.md)
checks each named invariant after every case of the same transition
relation. It assumes the joint invariant only before the step. It requires
coverage of the modeled relation and a possible step in each case.
Transition guarantees check properties such as the identity of the
beneficiary even if totals never change. The
[portable custody example](../../../../verification/proofs/induction/Custody.smt2)
demonstrates the split. A path from initialization can establish that
a lost reply, interference and recovery coexist in one execution.

The final packaged CLI passed 30, 38 and 31 obligations respectively.
These included feasibility and witness checks as well as inductive claims.
The first model follows one token at a time through fixed full crossings
between two prices. The second allows inventory-safe pricing and one
payout lane. The third abstracts collateral, interest and peer outcomes
into an aggregate stable-asset model. Induction covers arbitrary finite
histories **of those relations**. An action omitted from the relation
can also be missing from every case. Compare it separately with the app.

Three bridges helped expose mistakes across representations.

- The range application read the solver's exact integer terms and replayed
  a seven-action history at five observable boundaries on PocketIC. A lost
  reply, a competing reverse trade and a duplicate were consistent with
  one payment. Nine altered witness inputs were rejected.
- The [comparison export](../../../../verification/docs/workstreams/reducer-graph.md)
  let an application check 162 funded native transitions and 13 installed
  steps in the exchange's own accounting model after rebuilding with the
  updated package. The lending adapter separately checked 9,457 funded
  native transitions and 26 installed observations using the earlier
  representation. The funded subsets exclude setup.
- The [edge reader](../../../../verification/tools/edge-path.mjs) followed
  full TLA+ state identities across observations. It rejected a retry
  spliced into another venue's history even when amounts matched.

The app still defines projections, units, observable boundaries and
allowed hidden steps. A connected path establishes compatibility with
observations. It does not determine intra-round ordering or establish
general refinement of Rust or installed Wasm. The generated examples and
guidance are in the [consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md).

A separate [nested-owner regression](../../../../verification/tools/installed_graph.py)
held the native graph constant while inverting one installed setting.
The valid version matched all 1,480 native transitions and eight installed
updates. The altered endpoint returned the expected success reply but its
first readback was wrong. The CLI refuted the comparison and omitted the
matched export. This is why a successful native comparison alone cannot
qualify an endpoint.

## One shared cash ledger

Three application Wasms ran on one PocketIC subnet and three DFINITY
ledger Wasms on another. One user deposited 2,020 per venue and requested
990 out plus a 10-unit fee from each. Two submissions shared even the memo
and timestamp. The range and routed exchanges discarded the reply. The
lending callback trapped. Each app preserved the original retry bytes.

| When the fee doubled | Observation after losing the first response |
| --- | --- |
| After payment | Three transfers paid 990 each. Six wrong-venue blocks were rejected. Each correct receipt settled one hold, leaving 1,020 available and physically present at each venue. |
| Before payment | No debit occurred. Each venue still held 1,000 after 25 hours and a return to the original fee. The user could spend only 1,020 at each venue. |

A TLA+ model explored 860 states and 3,652 transitions. The 15 and six
checkpoints respectively fit connected paths. The subsequent expiry probe
was an installed check. Five faulty variants broke the model, including
a refund on late denial and a sender mismatch. The native decoders treated
507 malformed or out-of-range responses as uncertain across the three apps.

## Can an unpaid withdrawal be released safely?

[ICRC-1](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-1/README.md)
permits provider-specific time policies. On the
[pinned DFINITY implementation](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/common/ledger_canister_core/src/ledger.rs#L239),
a payment aged exactly 24 hours succeeded. One nanosecond later it was
too old. Even a repeat of the successful payment then returned TooOld.
The app's own timeout gives no evidence about prior execution.

A separate exchange variant required the configured ledger's complete
replicated [ICRC-3 history](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-3/README.md)
through a block **strictly later** than the acceptance cutoff. It checked
for a possible payment, kept the original request fixed, and checked the
caller and current ticket again after the read. It trusted the ledger,
its monotone timestamps and its continued admission policy. No independent
certificate verification was attempted.

In two independent runs, two competing calls restored the unpaid 1,000
exactly once. The paid hold cleared only with positive evidence. Eight
observations fit an 11-transition path. The model explored 30 states and
77 transitions. A separate 1,836-state model covered delayed messages,
archive movement, competing recovery and a subsequent ticket.

This prototype accepts only a supported block shape in one complete
page of at most 32 entries starting at genesis. A real archive referral,
a 33-entry log and an unsupported subaccount each left the hold unchanged.
A quiet ledger can lack a sufficiently late block. A busy one quickly
exceeds the bound. A practical next experiment would persist a trusted
pre-send checkpoint, verify contiguous pages across archives through a
strictly late tip, and recheck ticket identity after every interruption.
Keep this provider-specific recovery rule in the application.

## Reproduction and identities

The disposable source and drivers were kept locally under
`playground/defi-math/`. Its README gives the rehearsal order. The
retained SDK tests and [joint fixture](../../../../verification/proofs/induction/check.py)
exercise the reusable pieces independently of these prototypes. Use
fresh directories and the exact package set before making new claims.
The recorded digests identify historical runs. A recreated build needs
its own source inventory and installed observations.

On the composition retest commit, all 155 verification tasks passed.
The five additional CLI, induction, starter and owner tasks passed, including
the populated nested-owner KEEP check. That upgrade used a separate SDK
fixture. No upgrade of the three financial applications was tested.

Both packages used the private 67-crate staging process for CLI 0.1.5.
The model checks used TLC 1.7.4 on JDK 21 and Z3 4.15.4.

| Input | Base rehearsal | Composition retest |
| --- | --- | --- |
| Unified Git commit | `55db5d2ca2c25e68a01015e308c08a298fb0a269` | `9e8a957e8d1341156757a576e1c8fd735e789ab6` |
| SDK Git tree | `d89fa93e4401b20379fe5f04ddbcd4a49bd7e814` | `8ef4236b5cef6bac8ec5ead93aea2e964b3f5784` |
| Source archive SHA-256 | `75e690d3cea54e3a788f655e02408251c43996778a1a7b5a6bdb0aaf4d0e2cfa` | `35735211b5c8cb54c13829884a19255e1c05a858eb102d4ff554c6891aaa49c4` |
| CLI SHA-256 | `3f687d33ba3faa4f7d49a2eacd0b505667d70042f95295ccaf96fcbe1c50eb5d` | `707e0f6f7b34e7d7966cdd5a3fb6a4f9cd921742d50b9eaae7dcf0b566c0b3a0` |

| Installed input | SHA-256 |
| --- | --- |
| Base range | `9b3a51a895094d3fe6d90808f88e0c06aac65aa7569c8c2c82eb89f701e29f64` |
| Base routed exchange | `bddf8c4975d31a1c2228b2a0c915d928be50b3f8981db2556317015115cb7b71` |
| Base lending | `5ae2eaa39e2b1760bc159733d4230af31b61278b4381c02a958877654a3fea54` |
| Base recovery variant | `c1a53be5049f730f092ebbc958b3f23d116b2d53170986cf2ec0246d46ba60f3` |
| Routed exchange rebuilt with the new package | `a4f57ded1180133bbed1eaab286cd3cc5cf17d53b953de9c2cb45e599fcb51bb` |
| DFINITY ledger Wasm gzip | `354dd6ecfdc72b5409805b31dea22c9db11df6e14095a5a68924eb63535e6d8a` |
| PocketIC executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Ledger release `ledger-suite-icrc-2026-03-09` corresponds to source
`cf41372e3d4dc1accfe2c09a7969f8bddc729dc1`. The rehearsal checked the
released binary and reviewed source separately. It did not reproduce
the ledger build.
