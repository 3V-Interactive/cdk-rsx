# Try an ICRC-1 and ICRC-2 ledger as an application peer

An owner approves four units. A desk pulls two and the ledger charges
one more as a transfer fee. If the owner then tries to revoke an expected
allowance of four, the ledger reports `AllowanceChanged` with one left.
The approval itself cost one unit. Starting with eight units, the owner
now has four. The failed revocation costs nothing.

The optional ICRC family includes the
[ledger rules](../../proofs/icrc-ledger/ICRCLedger.tla),
[exercise](../../proofs/icrc-ledger/LedgerDesk.tla) and
[configuration](../../proofs/icrc-ledger/LedgerDesk.cfg). Check the
provider policy below before importing it in an application.

## Run the race

With the [pinned TLC JAR](async-delivery.md#run-the-checks)
in `jar`, use fresh directories.

```sh
cdk-rsx model export --target ic kit --standard icrc
cdk-rsx model check --target ic --standard icrc --tlc-jar "$jar" \
  --model kit/verification/standards/icrc/examples/LedgerDesk.tla \
  --witness NeverSpent --witness NeverRace --witness NeverDuplicate \
  --witness NeverAgeSplit --out-dir ledger-result
```

Open `ledger-result/NeverRace.log`. Compare the balance, grant and
history after each submission. In a copy of the configuration, change
`Fault = "None"` to `Fault = "BlindReset"`. Use `--config` to select the
copy, omit witnesses and choose a fresh output directory. The faulty
client drops the expected allowance after the pull. `Authority` must fail
on the third submission. The original request remains visible in `trace`.

## Build a different peer

In your app, use `L == INSTANCE ICRCLedger`. Start with
`L!Start(balances)` where `balances` maps each effective account key,
including zero-balance recipients and spenders, to a nonnegative amount.
Construct arguments with `L!Transfer`, `L!Approve` or `L!TransferFrom`.
Keep the caller outside the decoded payload. For example, a desk pulling
from Alice on a ledger that burns one unit per operation can use

```tla
L == INSTANCE ICRCLedger
Peer == L!Policy(1, 1, 1, TRUE)
Alice == L!Account("alice", L!None)
Desk == L!Account("desk", L!None)
Pull == L!TransferFrom(L!None, Alice, Desk, 2, L!None, 42, 2)
Submit(s, now) == L!Apply(s, Peer, now, "desk", Pull)
```

The result contains `state`, `status` and `value`. Commit the returned
ledger state once at the peer. On `Ok`, the value is the zero-based local
transaction index. On `Duplicate`, it is the earlier index. Model reply
delivery separately. A caller trap, timeout or lost reply cannot undo the
peer write. Retries must preserve every original argument and the same
authenticated caller. A later `TooOld` gives no evidence about the first
attempt. Add an independent rule connecting verified deposits to your
beneficiaries before crediting users.

Use small natural-number labels for distinct subaccount byte strings and
memos. Reserve zero for the all-zero subaccount and `L!None` for omission.
Supply well-formed arguments, a nondecreasing ledger clock, nonnegative
amounts, a positive fee and nonnegative time bounds. Use the same time
unit throughout. A real protocol uses nanoseconds. To add your own cases,
change the input sets and limits in `LedgerDesk.tla`, revise the independent
checks and require both a reachable success and a deliberate failure.

## Which contract is being checked?

The [ICRC-1 standard](https://raw.githubusercontent.com/dfinity/ICRC-1/main/standards/ICRC-1/README.md)
defines caller-owned source accounts and fee handling. It recommends
timestamp-based duplicate detection. This model opts into that policy
for all three operations. It keeps caller, operation and original argument
fields for identity. Omitted and explicit default subaccounts share funds,
yet their raw requests can differ. The same applies to omitted and explicit
fees. An undated request can succeed twice.

The [ICRC-2 standard](https://raw.githubusercontent.com/dfinity/ICRC-1/main/standards/ICRC-2/README.md)
specifies approval replacement, expected allowance, expiry and delegated
spending. Approval requires funds for its fee. The authorized amount can
exceed the current balance. A delegated transfer needs both funds and
allowance for amount plus fee. Grants belong to an ordered account pair.
At expiry, `L!Allowance` returns zero with no expiry, even if an old grant
remains in the underlying map.

The example selects these provider rules. Check each against the actual
ledger you plan to use.

* This profile checks self-approval first, then the fee, then the request
  timestamp. The example crosses those checks, including a stale transfer
  with a bad fee. Each refusal must preserve the entire ledger image.

* `Policy(fee, maxAge, drift, directOwnerPull)` accepts dated requests
  from `now - maxAge` through `now + drift`, inclusively. The recommended
  ICRC-1 lower cutoff uses the transaction window plus drift. The reference
  implementation uses the window alone for admission. `NeverAgeSplit`
  reaches a transfer accepted by the former and rejected by the latter.
* A pull from exactly the caller's effective account can bypass the grant
  when `directOwnerPull` is true. Another subaccount of that principal still
  needs authorization. Approving the same principal traps in the chosen
  provider. `SelfApprovalTrap` labels that outcome with unchanged state.
* Transfer and approval fees are burned. Test an alternative fee collector
  by changing both the ledger transition and the separate conservation
  equation. No mint or burn account participates in the example.

These decisions follow a read-only review of the IC checkout at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Under `rs/ledger_suite/`,
see `icrc1/ledger/src/main.rs` for caller binding and fee checks,
`common/ledger_canister_core/src/ledger.rs` for `apply_transaction` and
the distinct purge horizon, `icrc1/src/lib.rs` for transaction application
and `common/ledger_core/src/approvals.rs` for grant lookup and use.
`packages/icrc-ledger-types/src/icrc1/account.rs` defines effective account
equality while `rs/ledger_suite/icrc1/src/compact_account.rs` preserves
the optional subaccount in the transaction encoding.

## Scope of the regression

The example explores five accounts with 17 units, two subaccount labels,
clock values 2 through 4 and a fixed one-unit fee. It tries every ordered
pair from eight sends and every ordered triple from five approval, pull
and revocation choices. Separate cases cover time boundaries, alternative
sources, competing callers and insufficient funds. The safety search has
264 distinct states. The [runner](../../tools/icrc_ledger.py) requires 14
witnesses and 14 designated faults in addition to the complete search.
Three further controls require an assertion if the model omits the
payee, spender or delegated payee. TLA+ function updates cannot add a
missing key. Silently continuing could debit one account without crediting
another.

From the repository root, choose a fresh output path and run

```sh
python3 -B tests/verification/run.py test_icrc_ledger
python3 -B verification/tools/icrc_ledger.py --jar "$jar" --output tmp/ledger-check
```

The scope is one ledger's logical state. The model stores full history
and abstracts transaction hashes by structural equality. It omits pruning,
throttling, malformed inputs, amount caps, overflow, minting, explicit
burning, Candid encoding, block certification and archiving. It makes no
claim about refinement to Rust or Wasm, a deployed ledger's configuration,
or the safety of a cross-canister protocol that calls it.
