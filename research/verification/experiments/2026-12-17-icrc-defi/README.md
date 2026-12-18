# Four DeFi rehearsals against installed ICRC ledgers

**A refusal on a retry can hide a successful payment.** On a populated
local ledger we increased the fee from 10 to 20 after hiding the first
outcome. An exact retry with the old explicit fee returned `BadFee`
whether or not the first payment had happened. Updating just the fee
paid the recipient a second time in both the direct transfer and
delegated pull controls. The old timestamp and memo were unchanged.

This is a reason to track the outcome of each attempt separately from the
business operation. A timeout, an expired retry and a missing history row
can all coexist with a successful debit.

## What the prototypes checked

Four builders used the packaged SDK, its app skills, the IC target and
the optional [ICRC model](../../../../verification/docs/workstreams/icrc-ledger.md).
Each started with a small TLA+ protocol, built a Wasm64 canister with a
private durable Store owner and drove it through the generated Wire client
on a fresh PocketIC instance. The apps used Candid for calls to the external
ledger. All assets and principals were synthetic. These are isolated
experiments with new state, without production compatibility commitments.

| Prototype | TLC states | Witnesses | Native states × inputs | Commits | Refusals | Busy | Installed scenarios |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Deposit vault | 720 | 5 | 42 × 22 | 91 | 729 | 104 | 3 |
| Fixed-price exchange | 545 | 5 | 7 × 12 | 12 | 72 | 0 | 4 |
| Repayment desk | 2,472 | 7 | 3 × 24 | 2 | 70 | 0 | 3 |
| Payroll stream | 26,510 | 6 | 123 × 9 | 288 | 819 | 0 | 1 |

All 11 installed scenarios passed twice, once in the original workspace
and once after a fresh package preparation in a different directory.
The four native graph digests matched across both rounds. The counts
above describe one round.

A witness is a reachable outcome that TLC found by refuting a predicate
excluding it. The four designs caught 13 deliberate faults. The separate
[native comparisons](../../../../verification/docs/workstreams/reducer-graph.md)
matched 2,187 transitions and rejected four changes to real Rust decision
code. The exchange comparison covers the leg and attempt decision with
authorization, backing and reply classification supplied as inputs.
The other three drive projected Store transitions. All four rely on
handwritten adapters. The native graphs cover smaller rules than the
protocols. The installed scenarios exercise the async code, peer, codecs
and balances on chosen schedules. None establishes general Rust-to-Wasm
correspondence or eventual settlement.

### Vault

The deposit-only vault serializes two members behind one pending quote.
After 101 units bought 50 initial shares, a 103-unit deposit bought
`floor(103 × 50 / 101) = 50` shares. The app saved the request before
calling the ledger and ignored one successful response. A competing
deposit saw Busy. After allowance revocation, the byte-identical retry
returned `Duplicate(5)`. The owner minted once. The normal scenario
finished with 307 units backing 150 shares. The extra-share Rust control
failed on the first settlement. A separate 25-hour retry preserved the hold.

The design also reached a **permanently blocked vault after two delivered
allowance refusals**. The second send was already recorded before the
first reply. The implementation could no longer distinguish this case from
one with an unobserved payment. A separate 733-state design tracked the set
of attempt IDs with delivered, definitive no-effect responses. Closing
admission and retiring after both refusals preserved backing. It still held
a debit that executed after timeout. Releasing on either refusal violated
the release invariant. This is a proposed model change only. Withdrawal,
multi-user queueing and reconciliation remain open.

### Exchange

One buyer pays one seller 100 CASH through ICRC-2. The shop delivers 40 LOT
from a dedicated account through ICRC-1. The ledgers charge 10 and 7
respectively. The shop requires 47 LOT before starting. The model checks
that no asset is delivered without payment and the pending payout stays
backed at the assumed fees. In overlapping submissions to each leg, three
requests produced one confirmation, one duplicate and one exhausted
attempt budget. Each ledger appended just one transfer. Removing buyer
authorization diverged on the first native decision.

The seller can have the cash while the buyer is still owed the lot.
Dropping the first payout confirmation recovered at 60 seconds. At 25
hours the same request was too old. The app preserved it and refused a
third send. The buyer needs authoritative order status because a stale
callback can describe an old attempt. Backing assumes fixed fees, one order
and no other way to spend the inventory. There is no atomic exchange,
refund or guarantee that a pending payout completes.

### Repayment desk

One debt of 1,000 can be discharged once. The controller pins a ledger
and the ledger height read during opening. The debtor supplies a block ID.
The app reads the ledger directly, rechecks eligibility after the call and
compares block ID, direct-transfer kind, default accounts, payer, recipient,
amount and memo. Removing the memo check admitted the wrong deposit.
Review caught an overly strict design that also required an explicit fee
and date. The corrected model and installed tests accept a matching
undated payment. Two independent undated transfers moved 2,000 plus fees.
Racing claims cleared the debt once. Excess funds were not refunded.

A matching deposit moved to a real archive. The ledger returned an empty
local page and an archive callback. The harness independently read the
matching archived block. The desk returned `NoBlock` and still showed
1,000 outstanding although its balance had risen by 1,000. The design
models that refusal using [ICRC history](../../../../verification/docs/workstreams/icrc-history.md).
The app trusts a replicated call to a configured ledger. It cannot yet
resolve archive referrals or verify an independent certificate.

### Payroll stream

One sponsor funds two installments of 100 plus 10 per fee. Only the worker
can request an earned slot. Cancellation freezes the earned amount and
preserves a pending claim. The first design omitted a legal retry while
the original callback was live. The revised model reached both callback
orders, including an old receipt arriving while the next slot was reserved.
Crediting the stale receipt again broke the invariant. A Rust mutation
that granted unearned installments on cancellation also failed.

A one-way send on PocketIC and a subsequent exact retry produced one
100-unit payment and one 10-unit fee. The application rejects a retry after
60 seconds even if the ledger could still deduplicate it. In another run
an insufficient balance recovered after a top-up. An incompatible fee on
the final retry left the slot reserved. A one-way send exercises the
absence of a reply. The installed test did not inject a replica timeout
or force every callback ordering in the model.

## Checking the model against the ledger

We traced the original Submit action in the packaged
[LedgerDesk](../../../../verification/proofs/icrc-ledger/LedgerDesk.tla)
with its nine invariants intact. All 212 complete schedules matched the
installed release. The 64 send pairs, 125 mixed approval and spend triples,
13 grant boundary pairs and 10 isolated edges contain 251 distinct nonempty
prefixes. Replaying shared prefixes on disjoint principals made 539 calls,
including 245 successful writes and 26 duplicates.

After each operation we compared reply kind, relevant block index or
amount field, five balances, the selected allowance and expiry, fee burn
through total supply and ICRC-3 log length. In an additional control only
the submitted retry memo changed. The comparator caught the extra debit,
credit, fee and block. The time mapping samples inside and outside the
real windows. It does not check exact nanosecond boundaries, all grants
or every ledger implementation.

The fee-change exercise used a separate 16-state design and eight installed
cases. We varied direct transfer versus pull, prior payment versus no
submission, and explicit versus omitted fee. The installed test upgraded
the local ledger to the same binary with a changed fee. In both paths the
omitted-fee replay returned Duplicate on an earlier success and otherwise
executed at the new price. An implicit fee therefore needs its own budget.
The explicit repricing control violated at-most-once in TLC and spent
110 + 120 when the first payment had succeeded.

## Improvements to try next

1. **Make uncertainty explicit in the optional ICRC kit.** Give developers
   an example with two live attempts, saved bytes, per-attempt evidence,
   late receipts and a stable business ID. Exercise both callback orders,
   a fee change and expiry. Require a witness for recovery and a witness
   for each intentionally unresolved state. Keep the decision to hold,
   refund or escalate in the app.
2. **Make a receipt usable after archival.** Supply bounded page and
   referral traversal, with distinct results for unavailable, incomplete,
   mismatched and confirmed. Separate trusted direct calls from certified
   external reads. The fixture returned only 100 of 108 requested rows
   on its first page. Show how to bind the verified transaction to a
   business operation, including the policy for overpayment.
3. **Reduce the gap between the design and the installed check.** Export
   machine-readable action histories and observations. Let an app plug in
   its account mapping, decoder, clock policy and native projection. Our
   replay parsed TLC print output. Each builder separately wrote adapter
   code for authentication, fees, replies and state. A changed memo,
   unauthorized buyer, stale callback and extra share are useful controls.
4. **Give the skills one end-to-end example.** Show an owner with a tagged
   pending slot, noncapturing decide/apply functions, exact external
   Candid payload retention, bounded Wire clients and local ledger setup.
   Keep the examples editable so app-specific optimizations and standards
   can use their own operations and projections.

## Rehearsal identity

The unified source revision was `506679a95faeeeccc1471934d1cb036727eb9da1`,
with SDK tree `b11b7b22f88b92023ae65fd41db99d425a109af1`.
Two fresh package preparations yielded identical SDK archives and hashes
for all 67 staged crates. Each app resolved 23 SDK packages from the
private offline registry. We checked their lock checksums and manifest
archive hashes against the staged set. The experiments used CLI 0.1.5,
rustc nightly `7df81381d027710708209f36b98d11b1c88f8d2e`,
Wasm64, TLC 1.7.4, Node 24.22.3 and PocketIC 16.1.0.
The [DFINITY ICRC release](https://github.com/dfinity/ic/releases/tag/ledger-suite-icrc-2026-03-09)
was pinned to `cf41372e3d4dc1accfe2c09a7969f8bddc729dc1`.
The harness checked the installed ledger and archive identities. No claim
is made about a rebuild of upstream binaries.

| Input | SHA-256 |
| --- | --- |
| SDK export | `da0f1ff538fc9cc26e4338cff5c183a61a5b049ba7776ac6b00568779b1e4d11` |
| SDK-SOURCE.json covering 2,219 files | `0d47a884de0519942c0013ab88cb0a2a8406dd83f97a3a495092bcfb0f0a4a78` |
| Compact sorted JSON map of package name-version to archive digest | `b688996e67349cecc2aff24858bd5ab39eabc8733c93000ea21fc874edb27387` |
| CLI crate | `d0d31f9194adc0c7d0e3556f63d58745aa7a1359a2e289bbf4711162cca8a542` |
| Ledger Wasm gzip | `354dd6ecfdc72b5409805b31dea22c9db11df6e14095a5a68924eb63535e6d8a` |
| Ledger DID | `02a42599e3d2036a19dcfa53db04ad5a5271b0bd78ac1a5986b3dd361f33a99c` |
| TLC JAR | `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88` |
| PocketIC | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

We matched each installed Wasm digest to its own build manifest and
checked the scenario source digest. The five relocated images differed
from the originals. In a read-only comparison the byte differences were
fully accounted for by the embedded temporary directory name and a
compiler-scope identity in binary and hexadecimal form. This observation
does not qualify the two builds as upgrade-compatible.

| Installed image | First build SHA-256 | Relocated build SHA-256 |
| --- | --- | --- |
| Exchange | `0bf5a2a4dbbf1e56fd39760913610a778c95f359559478bfdb5ecdd14370c95b` | `b46d1f923a96d0e9b11920268800d601410c1a8feb28b5a88e22e3b5419bf137` |
| Exchange with dropped receipt | `65322706468a0f77c18bc00e9ad1c24ba99a541b1cbb9256eefcbf48149a178c` | `efd7a2d35b9ed3c592a73d3077bd2e10291bbee4d35fbb96af6e63106a1b24be` |
| Vault | `b9a292ced72913ba45d10d4f91f1eda29fd49ce65c38884ce9cad7f23bfdc75b` | `bc0abf5bcd1d1a1a7b8b45cb610cc263a79715ead991af90398a3cd53a1e5113` |
| Repayment | `fc2a951407039d5b304b3fd866a82ba33399494151cf6e2e2323a81c5ccecfb2` | `a62991fb92d16e668c487d5c573b9a055a2c6b9d6e92f8dafa48fd158efaffa4` |
| Stream | `2d9bfd3338bee6d1cf3674f0baffd6fe8be69a7ec1ed69c633d1504b650fdd03` | `59fe5a06232a077332be5e83c4dbde076607bd750c83c9f12ccf8352b1e8a3ac` |

The prototypes, local scripts and builders' working notes live in the
ignored `playground/icrc-defi` directory of the rehearsal workspace.
This record preserves the findings. It does not ship the trial apps or
generated evidence with the SDK.
