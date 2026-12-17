# What six ICRC protocols could prove with the packaged SDK

Six independent builders made fresh local applications with the packaged
RSX SDK, its app skills, private Store owners and generated Wire clients.
Each chose its own economic rules, wrote TLA+ models, exercised actual Rust
transitions and installed Wasm against DFINITY ledger canisters in PocketIC.
The grants board also recorded its decisions through Rechain. None required
a new SDK operation or application-specific plugin.

The most useful check compared **who owned the proceeds**. We reversed
price-time priority only in the order book's Wasm build. All 3,264 native
matching transitions still agreed. Installed step 13 produced the expected
buyer receipt, but paid the wrong maker. The installed state comparison
rejected it. A passing response check alone would have missed the error.

## How to read the evidence

The [design tools](../../../../verification/docs/workstreams/reducer-graph.md)
let each builder specify a finite action alphabet, observable state, outcomes
and reply. A graph comparison explores one reaching prefix per projected
state, then tries each action on the native implementation. Several builders
challenged the projection with alternate prefixes. These can reveal missing
state. Agreement on sampled prefixes cannot establish that the projection
is complete.

The 11 comparisons below matched 71,808 native transitions. Six installed
paths matched 135 public updates covering 134 distinct transitions within
their respective graphs. Separate scenario tests exercised additional
operations, ledger histories and recovery. The counts measure different
obligations. They are not percentages of application coverage.

| Application | Native transitions by projection | Installed steps | User property exercised |
| --- | ---: | ---: | --- |
| Limit order book | 3,264 matching + 1,224 reservations | 17 | Best price, FIFO, locked balances, cancellation and safe exits |
| Constant product exchange | 32,799 market + 9,944 settlement | 15 | Minimum output, pool ownership, rounding and pending funds |
| Token treasury DAO | 2,574 governance + 92 receipt handling | 22 | Snapshot weights, lockup, voting, timelock and single payment |
| Grants council | 3,000 ballots + 675 releases | 27 | Signer rotation, competing commitments and installment reserves |
| Fixed-term credit | 3,996 loans + 8,352 settlement | 29 | Agreed terms, repayment priority and proportionate seizure |
| Lending pool | 5,888 market | 25 | Interest, impairment, debt settlement and lender loss sharing |

Across 19 app design models, TLC reached 68 requested scenarios and
rejected 53 deliberate rule changes. Separately, 19 Rust mutations produced
a concrete graph disagreement. The archive decoder test also rejected an
incorrect range check. The installed-only FIFO change above was an
additional control. Counts exclude build errors and incomplete controls.

## What changed when we pushed the designs

### Exchanges

The book used fully funded orders, maker pricing, price improvement, partial
fills, immediate-or-cancel, fill-or-kill and post-only placement. A candidate
fill followed by a self-cross had to leave both earlier makers untouched.
An independent allocation calculation checked 12,000 deterministic commands.
An installed run closed 26 orders with no residual balances. In a separate
build, three real transfers committed before their callbacks trapped. An
exact retry recovered one. Two others settled from matching ICRC-3 records
after 25 hours. A later refusal alone did not authorize a refund.

For the AMM, integer lemmas checked strict product growth for accepted swaps
at a 0.3% fee, ceiling entry costs, floor exits and protection of incumbent
LP claims. A fee-free variant incorrectly paid 20 instead of 19. Rounding
entry down charged 21 instead of 22 on one leg. A native oracle tried
200,000 cases. The installed run checked 25 snapshots through the final
exit. The only remaining balance was an unsolicited 1,234-unit transfer.
It had created no LP or wallet claim. After a lost pull, a direct payment
with the same accounts, amount, fee, timestamp and memo failed the receipt
check because it lacked the delegated spender.

### Governance

An early treasury model inferred settlement from the recipient's balance.
That could confuse a donation with a grant. We replaced it with a check of
an authenticated ledger record and exercised the actual Candid decoder.
A second payment to the same person for the same amount could not clear
the first obligation. Concurrent executions produced one payment. Two
recoveries produced one settlement. Under pressure on four proposal slots,
a new proposal replaced a paid one while an expired, unresolved proposal
retained its reservation. Released stake acquired by another member did
not change an earlier ballot. A ledger fee change was exercised separately.

The grants board required agreement on exact terms, reserved both installments
and fees, and rejected stale votes after a council change. A race to recognize
one sponsor transfer credited the treasury once. Six simultaneous pending
grants survived 32 council rotations in native tests. The installed test
checked that a disputed payment retained its reserve when signers changed.

The first version could only read local ledger history. A real archive moved
the disputed block out of that history. The board avoided a second payment
but could no longer settle. The revised board followed one authenticated
ledger referral and checked the requested range, returned block and exact
transfer. Two readers raced a revocation. Exactly one settled. A second
callback trapped on the next installment. The first receipt could not settle
it. The right block completed the award with 200 delivered in total.
Malformed, missing or chained referrals still leave the obligation open.

### Lending

A fixed-term loan model caught an initial top-up that overwrote earlier
borrower cash. A separate test adapter treated the next valid sequence as
permanently out of order. Both were corrected. The final protocol supported
funded offers, cancellation, borrower acceptance, partial repayment, cure
and lender-only foreclosure. Native checks exercised 128 portfolios with
16 occupied loan slots each. At the exact cutoff, the last payment and an
outsider's foreclosure were refused. Only one competing lender claim won.
With 329 of 330 repaid, the lender took two of 500 collateral units and
the borrower retained 498. A floor-rounding mutation incorrectly took one.

In the pool, two suppliers held 400 and 200 shares. After a realized loss
of 63 and accrued interest, they redeemed 358 and 180. A separate native
control that ignored losses paid the first exiting holder 300 instead of
262. The protocol froze exits during impairment and rejected new issuance
at zero net asset value until old shares were surrendered. An independent
principal-time calculation checked 30 partial payments and a 25-year jump
past the one-year accrual limit on the installed pool.

A valuable indivisible collateral unit exposed an error at maturity. Rounding
the quantity down to zero blocked settlement. The revised solvent rule buys
the smallest sufficient lot and gives any excess payment to the borrower.
At a price of 1,000, covering 110 of debt cost 953 and returned 843 to the
borrower. Z3 checked both settlement formulas at all 1,000 allowed integer
prices with symbolic collateral up to 10^14 and debt up to 1.1 × 10^14.
The checks included lot minimality, loss and surplus accounting and the
solvent bonus cap. A 945-case native grid exercised the Rust arithmetic.
Insolvent sales still round recovery down. A lot worth one atom can return
zero to the pool. This is an explicit dust policy and lenders can lose
their full stake.

## When applications share a ledger

We ran two additional checks across the boundaries of individual apps.

### Two approvals, enough money for one deposit

One wallet started with 1,030 atoms. It authorized each exchange for 1,010.
The two approval fees left exactly enough for one 1,000-unit deposit and
its fee. We tried four serial orders with and without revocation and two
runs that submitted both calls before awaiting either reply. Every run used
fresh installations. Each exchange won an overlapping run. Submission order
alone was insufficient to predict the result.

Only the winning exchange credited the user. It returned 990 and paid the
withdrawal fee from the remaining ten. The losing exchange could then pull
970 under a new instruction if the allowance was still active. Revocation
prevented that pull. We checked the ledger balances, fees, supplies, grants,
transfer identities and both application balances at each checkpoint.

A TLA+ model using the SDK's ICRCLedger explored 125 states and exported
196 transitions. The observed checkpoints had to follow a continuous path
without adding unobserved retries. Both a fabricated second credit and a
splice of two individually reachable histories failed. Six model witnesses
also reached either winner, lost replies, an expired unresolved payout,
a successful second instruction and a revoked allowance. Seven changed
rules failed, including dropping a legitimate credit. Solvency alone would
have accepted that underpayment.

### One portfolio across six applications

We installed all six applications on one PocketIC subnet and three ledger
instances on another. Alice and Bob had separate principals. A sponsor took
custody of a treasury payment and explicitly funded the grants board with
its required memo. This was an independent transfer, with a trust boundary
at the sponsor. No application could silently reuse another application's
funding receipt.

1. Three members staked, waited for maturity and voted. A timelock prevented
   early execution. The sponsor received 2,070 cash atoms and transferred
   2,060 to the board. All voting stakes exited.
2. Two council members approved two installments of 1,020. Alice received
   both, then sold 1,020 to Bob for 2,040 collateral atoms on the order book.
3. Alice placed separate collateral deposits at the credit desk and the
   pool. Bob funded the loan and supplied the pool from the same trade.
   Alice drew 300 from each. The pool refused an unauthorized price change,
   release of pledged assets and an illiquid lender exit.
4. Alice paid 330 at the desk and 301 at the pool, recovered both deposits
   and supplied liquidity to the AMM. Bob's minimum output of 200 failed.
   A minimum of 199 succeeded. Both users withdrew their claims.

The only mints were the five initial funding records. The test read all
three ledgers at seven checkpoints, reconstructed debits, credits and fees,
and checked balances, allowance use and total supply. Every app's balance
on every ledger ended at zero. Two runs returned byte-identical summaries.

| Token | Initial atoms | Fees burned | Final atoms | Ledger blocks |
| --- | ---: | ---: | ---: | ---: |
| Cash | 2,090 | 250 | 1,840 | 26 |
| Collateral | 2,060 | 130 | 1,930 | 14 |
| Voting power | 960 | 90 | 870 | 12 |

For the second run, we mapped the five mint records to initial balances
and replayed the other 47 blocks through ICRCLedger. The adapter assigned
distinct labels to principals, memos and creation times, checked each
dated transfer was fresh against the raw timestamps and retained ledger
order. We explored all interleavings of those three fixed streams between
checkpoints. The 125 reachable states matched a separate count of prefix
combinations. TLC reached the final exit and both relative orders of the
cash and collateral legs of the trade. Removing the delegated spender left
an unspent allowance. Shortening a withdrawal by one broke the balance
readback. An incorrect fee broke admission.

This is a replay of observed transactions with independent accounting
checks. The checkpoints constrain the model. It cannot establish how the
apps behave for every possible user instruction or network schedule.

## What would help a downstream team

1. **Check the projections as carefully as the business rules.** Hiding
   lender identity or reducing the grants board to an epoch made distinct
   histories look equivalent. Compare all affected owners, externally visible
   receipts and the next legal actions. Provide an example joining an owner
   graph, a callback graph and several installed paths from one image.
2. **Make ledger evidence easier to validate.** A reusable fixture could
   generate transfers differing in one field, including the spender, memo,
   subaccount, fee and archive range. Keep ledger selection, admissible
   evidence and accounting policy under application control. A timeout,
   an expired retry or a missing block does not prove a payment failed.
3. **Catch setup mistakes before running PocketIC.** Listing the same
   model again as an input failed only after an installed run. Several
   builders used the CLI's offline switch on a native-only comparison.
   In that case Cargo's own offline flag belongs after the separator.
   For competing ingress calls, submit both first and poll the tickets
   serially. Concurrent polling tried to advance one instance twice.
4. **Keep algebra and implementation results separate.** A solver can prove
   properties of integer formulas for large domains. Its translation from
   Rust is reviewed by people. Tie each formula to executable boundary
   cases, a faulty implementation and independent readbacks. None of these
   app results becomes an unconditional SDK theorem.

The examples have bounded roles, sizes or both. The book has 16 order
slots, the AMM three configured wallets and the credit desk 16 loan IDs.
They assume correctly configured controllers and counterparties, ledger
semantics, authenticated IC responses, a trustworthy lending price feed and
the modeled clock and duplicate windows. Only the grants board followed an
archive referral. The other protocols may indefinitely retain unresolved
payments. Even a correct foreclosure rule needs an available lender or
liquidator. No exercise established general progress, arbitrary-token
compatibility, production scalability, upgrade safety or full equivalence
of native Rust and installed Wasm.

## Rehearsal identity

The unified source revision was `b968eb49bb3d6a42e975b8dd8441bc4cf50264fe`
and the SDK tree was `54c55d621f226882ecb7ddc0b33ff65c01df4c87`.
We installed CLI 0.1.5 from the private package set and verified every
listed SDK source file and all 67 crate archives. We checked each app's
lockfile against its canonical package archives and rehashed its build
inputs. The six apps used 23 to 28 SDK packages each. The runs used the
[compiler, TLC, PocketIC and DFINITY ledger pins](../2026-12-17-icrc-defi/README.md#rehearsal-identity)
from the earlier trials and Z3 4.15.4. We reparsed the native graphs and
installed paths and bound both shared-ledger trials to the final Wasm
hashes. The balances were synthetic. The prototypes and trial scripts
were local playground work. Only the findings are retained in Git.

| Input or installed app | SHA-256 |
| --- | --- |
| SDK export | `adfcc7d3fcc31e36109ef8542e5e42c0c59c71f67c749035927d08b2bf9d7bce` |
| SDK-SOURCE.json covering 2,220 files | `81b0c91ba4de476285d5bb4b33443ef0c284589ce1a8de3ee4f0a7f5162106a7` |
| Compact sorted JSON map of package name-version to archive digest | `6de3103754b803fea5a78d2b4cf3ab4d8b33014c95a2f3f006955decc320f790` |
| CLI crate | `ae68bf9801e9c7272389d813e7047fa476d39e20a1ad4da74875414cc69ae958` |
| Order book | `bac901dc9c65a1179f1f0ad3015206e663156b22a85806b9b6ed64e3920736b2` |
| Order book with callback traps | `723139ac69cbb392c10b54aebc006f7d19f5160351bbb37d271ec96168d42307` |
| Order book with Wasm-only FIFO change | `8833ab849c0e6e05661316bf7adc7b1c0f193b39e2d53ad96542445e169d7f31` |
| AMM | `755ecd4cd54834d4009eca7fcfadd3ab8e96d990e488b9bb7b4959684040e1f8` |
| Token governance | `0763d2dedc1654bee985e45945976d5d005a154c3ec360bbc599a832bb41aa3b` |
| Grants board with archive recovery | `a87208e945412551aad1f5b790bb7a6949518a80d4a0bb7237949831efefe85a` |
| Credit desk | `f508379c29e05331e4687a9210899edb94d07a60b6a851caa99c19661530d5ff` |
| Lending pool | `0872ca395fb3e8ea5d41892eeb2c13faede9d76757edb4ef6465dcd81d869ace` |
