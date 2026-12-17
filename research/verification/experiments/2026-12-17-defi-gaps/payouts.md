# A fixed budget for an uncertain withdrawal

**Reserve once, send once and read one allowance if the reply is lost.**
This worked for a specific ICRC-2 custody arrangement. It needs no ledger
history, archive callback, index, expiry proof or clock service. The cost
is a separate trusted spender, prearranged approval and exclusive use of
each allowance. It is an app design for new withdrawals. It cannot settle
old ICRC-1 payments retroactively.

A page limit leaves the number of pages up to unrelated users. An account
balance is also ambiguous. In the installed test a transfer of 990 plus
10 fee left the treasury with 3,040. A donation of 1,000 restored its
original 4,040. The payment was real and the sender had no right to
reclaim the 1,000. The separate allowance still showed the debit.

## Protocol

1. A treasury canister approves a distinct app canister as spender.
   Each slot has a dedicated spender subaccount, one finite non-expiring
   allowance and one outstanding withdrawal at most. Read the initial
   allowance once. The treasury in this test has no subsequent grant,
   revocation or reset operation. Its opening funds and the configured
   mint are checked by the test operator. A grant alone proves no backing.
2. Authenticate the owner. Bind the slot, ticket, treasury, ledger,
   recipient, amount and explicit fee. Require positive amount, enough free
   balance and known allowance `A` strictly greater than gross debit `G`.
   Reserve `G` and issue exactly one direct `icrc2_transfer_from` in the
   same turn. Reject new sends while held. Never resend this ticket.
3. An ordinary success consumes the reservation and reduces the cached
   allowance. An explicit pre-dispatch failure of this only attempt or
   a definitive ledger refusal restores the reservation. A callback trap,
   unknown rejection or unusable reply leaves it held.
4. After uncertainty, only the original spender can issue the decisive
   replicated `icrc2_allowance` read to the same ledger. A user can request
   this check for their own live ticket. They cannot provide the result.
   Recheck the slot, ticket, grant, amount and probe number at commit.
   An unchanged `A` restores the hold. Exactly `A − G` settles the debit.
   Every other result leaves the hold. Never invent a block ID from a debit.
   The first resolution closes the ticket. Later replies cannot close
   the next ticket.

The [IC ordering guarantee](https://docs.internetcomputer.org/references/ic-interface-spec/https-interface/#ordering-guarantees)
applies to the start of execution of delivered messages between the same
two canisters. Replies can arrive out of order. The pinned ledger
[decides the transfer before its first archive await](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/icrc1/ledger/src/main.rs#L540-L564)
and [consumes the allowance with an ordinary transfer](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/icrc1/src/lib.rs#L392-L422).
Consequently once a later read executes, the earlier payment has made its
debit decision or can never start. Time delays in the app limit work.
They contribute no proof of nonpayment.

The [ICRC-2 contract](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-2/README.md)
defines delegated spending. First-turn debit and the absence of other
writers are additional requirements. Review the provider and upgrades.
Exclude proxies, deferred debits, expired or replenished grants, minting,
burning, payments back to the source, owner bypass and user-controlled
deposit allowances. [The pinned ledger rejects self-approval](https://github.com/dfinity/ic/blob/cf41372e3d4dc1accfe2c09a7969f8bddc729dc1/rs/ledger_suite/icrc1/ledger/src/main.rs#L812-L823).
Two subaccounts under one principal cannot replace the two principals.

## What work was measured

Two local RSX canisters ran the same instrumented image with different
roles. The released ledger ran on another PocketIC subnet. The treasury
started with 4,060, covering two synthetic claims of 2,020 and two grant
fees of 10. Each slot had an allowance of 5,000. The grant and validation
read are setup costs. An ordinary withdrawal took one transfer and no
read. The response cap on ledger calls was 1,024 bytes.

The first user was paid 990. The provider then increased the fee, so the
second user's identical-sized request failed. The app discarded both
replies. After restoring the fee, the test donated 1,000 to the treasury.
The busy run also made 120 unrelated mints and confirmed that the paid
block had moved to an archive. Both runs advanced 25 hours. Only the test
driver inspected history. Each recovery made one read.

| Application operation | 5 blocks, instructions | 125 blocks, instructions | Spender cycles in each run |
| --- | ---: | ---: | ---: |
| Confirm the paid withdrawal | 1,411,084 | 1,411,084 | 14,751,458 |
| Release the unpaid withdrawal | 1,337,198 | 1,337,198 | 14,603,686 |
| Refuse an early check | 488,993 | 488,993 | 7,666,992 |
| Refuse a stale ticket | 489,259 | 489,259 | 7,667,532 |
| Refuse an outsider | 489,138 | 489,138 | 7,667,192 |

The paid slot retained 1,020 free, the unpaid one returned to 2,020.
Both then withdrew their remaining balances. Wallets ended at 2,000 and
2,010 and the donation remained in the treasury. Both grants ended at
2,980. An independent normal run handled success and fee refusal with
zero recovery probes.

These are two local observations. Instructions are the RSX call-context
counter sampled before encoding the final reply. Cycles are the change
in spender balance around that one call, including ingress. They exclude
the independent cost paid by the ledger. Neither measurement bounds
provider work, future pricing or wall time. The protocol bounds the number
of app calls and the retained state per slot regardless of history length.

## Abuse and outage limits

The pilot uses two fixed members. A user cannot create a slot. The owner
admits one withdrawal per slot per minute and at most two read attempts per
ticket, starting after five seconds and at least sixty seconds apart. Each
attempt consumes its budget before the call. A second read invalidates an
earlier unfinished observation. Each uses a 20-second bounded wait. There
is no poller, sweeping loop or automatic replacement request.

Both debit callbacks really trapped in a separate run. The paid slot
settled from its allowance. Twelve competing requests for the unpaid
slot were submitted before ticking. One restored the credit, eleven hit
the cooldown and only one probe was charged. An earlier driver attempted
concurrent PocketIC ticks and failed with HTTP 409. The successful run
used one tick driver after submitting all twelve requests.

With the first read suppressed, the second read settled both outcomes.
With both suppressed, each slot stayed held. Sixteen more attempts on
one slot returned budget exhausted and its counter stayed at two. This
is a safety result. It leaves a real availability cost after a prolonged
outage. No automatic third attempt or release is justified.

A separate build capped Wire requests at 32 bytes and used
[ingress inspection](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
to filter outsiders, early reads, overlapping sends, retired tickets and
withdrawals in cooldown. All five submissions were rejected before the
update with no observed change to the spender's cycle balance. A valid
read still settled the payout. In an initial trial the hook also refused
a valid read immediately after a clock jump. Advancing two PocketIC ticks
before submission exposed the new time and allowed it. Inspection can
run on stale state and does not apply to canister calls. Keep all replicated
admission checks. The experiment cannot establish protection against
arbitrary ingress or cross-canister load.

The balance delta around a stale call in the separate second-read run
was 1,768,772,473 cycles at the same 489,259 instructions. The pilot had
advanced simulated time by 25 hours and another 61 seconds. The driver
does not isolate periodic charges. Use the matched observations above
for the history-size comparison only. Avoid treating the deltas as a
universal per-call price.

## What would break the inference

An independent two-subnet probe used a small test spender with ignored
transfer callbacks. A transfer of 990 and fee 10 followed by a read showed
4,000. A duplicated second transfer consumed just one more 1,000. A wrong
fee left 3,000. Sending a read **before** the next transfer returned
3,000 even though 2,000 remained afterward. Separate controls restored a
spent allowance to 5,000 and produced an apparent 1,000 debit by rewriting
a grant alone. A self-payment changed the allowance by 1,000 while
costing the treasury only 10. An allowance cannot prove the identity of
the recipient. Correct request construction is essential.

The separate TLA+ design used the SDK's optional ICRC model with two
successive tickets in one slot. TLC exhausted 94,632 distinct states.
Nine baseline witnesses covered both decisions, a donation, lost reads,
late callbacks, a second payment and a permanently held outcome.
An additional witness checked an unexpected allowance. Nine deliberate
changes failed the intended checks, including reordered delivery, changing
the grant in either direction, wrong recipient, stale tickets, stale
probe, premature read and a third read. Native tests checked all 5,002
allowance values from 0 to 5,001, stale completions and admission limits.

The model abstracts the clock, identifies receipts separately per ticket
and uses simplified opening balances. It assumes correct initial funding,
one dedicated grant and an immediate debit decision. It does not derive
the actual Wasm transition system, guarantee service or establish safe
grant rotation. This is a new local pilot. The three original DeFi apps
remain controls. No SDK runtime changes or live financial operations
were involved.

## Rollout decision and reproduction

For a high-volume protocol, provision a small fixed pool of slots per
asset. Give an unresolved user at most their allocation. Bound total
concurrency independently of the number of registered wallets. Amortize
approval fees over multiple payments. Keep ordinary accounts on direct
ICRC-1 where adding another trusted principal is unacceptable. A single
authenticated positive receipt can settle those payments. Absence of
that receipt cannot release an unresolved hold.

Before integrating into a venue, qualify a replacement grant under a new
identity, enforce emergency handling without an unlimited paid loop,
preserve outstanding slots through KEEP, and measure throughput under
contention. Review the [next assignment](../../../../verification/docs/downstream-proof-next.md)
for acceptance tests.

Run the local instructions in `playground/defi-lean/README.md`. The two
additional probe folders are `playground/defi-gap-review/meter-model/`
and `playground/defi-gap-review/meter-ledger/`. These prototype sources
live in the original ignored playground. The package was built from
`21da3bc106fa020f4ae971428691478a321705a0`, SDK tree
`8ef4236b5cef6bac8ec5ead93aea2e964b3f5784`. The ledger and PocketIC
identities are in the [original experiment](README.md#reproduction-boundary).
The ledger was exercised from its release archive and reviewed separately
at the corresponding source revision.

| Input | SHA-256 |
| --- | --- |
| SDK package | `4fbc53f337cc4e5d313ac6b0287ff6238f9e6c7601a99847eb9ef7fab5c2bdb6` |
| CLI | `d05c15fa7932fda1c0a400d2251d1672cff54aa2ad15b1ce04d9494e498e2d6a` |
| Instrumented payout Wasm | `1e005641496350f64fbccd6d1666783edcb08d6bdf4912bcdede920da53fb45b` |
| Filtered payout Wasm | `f23c1294160297a77d60321781ff9e6266ab30d0f7f7f24299255133c71863d5` |
| TLA+ payout model | `0d090ce16e9fff76ce27b8928653d61fd193559dff3e3e1e1e506386926ca4bb` |
| SDK ICRC ledger model | `d49bc9dcaf26b6b8de81e19e82ab838f450bc1fbe44d44abf9ebae5a2a0c8195` |
