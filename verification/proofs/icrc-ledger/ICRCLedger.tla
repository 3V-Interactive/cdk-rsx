--------------------------- MODULE ICRCLedger ---------------------------
EXTENDS Integers, Sequences, TLC

\* A downstream contract for ordinary accounts on one fee-burning ledger.
\* Use nonnegative integer labels for subaccounts, memos, amounts and time.
\* The authenticated principal is separate from the decoded arguments.
None == -1
Account(owner, sub) == [owner |-> owner, sub |-> sub]
Key(a) == <<a.owner, IF a.sub = None THEN 0 ELSE a.sub>>

Transfer(sub, to, amount, fee, memo, created) ==
    [op |-> "transfer", sub |-> sub, to |-> to, amount |-> amount,
     fee |-> fee, memo |-> memo, created |-> created]
Approve(sub, spender, amount, expected, expires, fee, memo, created) ==
    [op |-> "approve", sub |-> sub, spender |-> spender, amount |-> amount,
     expected |-> expected, expires |-> expires, fee |-> fee, memo |-> memo, created |-> created]
TransferFrom(sub, from, to, amount, fee, memo, created) ==
    [op |-> "transferFrom", sub |-> sub, from |-> from, to |-> to, amount |-> amount,
     fee |-> fee, memo |-> memo, created |-> created]

\* maxAge is the entire allowed past interval. The reference implementation
\* uses window alone. The ICRC-1 suggested algorithm uses window + drift.
Policy(fee, maxAge, drift, directOwnerPull) ==
    [fee |-> fee, maxAge |-> maxAge, drift |-> drift, directOwnerPull |-> directOwnerPull]

Grant(amount, expires) ==
    [amount |-> amount, expires |-> IF amount = 0 THEN None ELSE expires]
Start(balances) ==
    [balances |-> balances,
     grants |-> [a, b \in DOMAIN balances |-> Grant(0, None)],
     history |-> <<>>]

Allowance(s, now, source, spender) ==
    LET g == s.grants[Key(source), Key(spender)]
    IN IF g.expires # None /\ now >= g.expires THEN Grant(0, None) ELSE g

LOCAL Result(s, status, value) == [state |-> s, status |-> status, value |-> value]
LOCAL Commit(s, request, balances, grants) ==
    Result([s EXCEPT !.balances = balances, !.grants = grants,
                      !.history = Append(@, request)], "Ok", Len(s.history))

LOCAL ApproveStep(s, p, now, r) ==
    LET a == r.arg
        source == Account(r.caller, a.sub)
        key == Key(source)
        balance == s.balances[key]
        old == Allowance(s, now, source, a.spender).amount
    IN IF balance < p.fee THEN Result(s, "InsufficientFunds", balance)
       ELSE IF a.expires # None /\ a.expires <= now THEN Result(s, "Expired", now)
       ELSE IF a.expected # None /\ a.expected # old THEN Result(s, "AllowanceChanged", old)
       ELSE Commit(s, r, [s.balances EXCEPT ![key] = @ - p.fee],
                   [s.grants EXCEPT ![key, Key(a.spender)] = Grant(a.amount, a.expires)])

LOCAL TransferStep(s, p, now, r) ==
    LET a == r.arg
        actor == Account(r.caller, a.sub)
        source == IF a.op = "transfer" THEN actor ELSE a.from
        key == Key(source)
        delegated == a.op = "transferFrom" /\ ~(p.directOwnerPull /\ key = Key(actor))
        debit == a.amount + p.fee
        grant == Allowance(s, now, source, actor)
    IN IF delegated /\ grant.amount < debit THEN Result(s, "InsufficientAllowance", grant.amount)
       ELSE IF s.balances[key] < debit THEN Result(s, "InsufficientFunds", s.balances[key])
       ELSE LET paid == [s.balances EXCEPT ![key] = @ - debit]
                balances == [paid EXCEPT ![Key(a.to)] = @ + a.amount]
                grants == IF delegated THEN
                             [s.grants EXCEPT ![key, Key(actor)] =
                                 Grant(grant.amount - debit, grant.expires)]
                          ELSE s.grants
            IN Commit(s, r, balances, grants)

\* EXCEPT cannot insert missing keys. Require a closed account domain,
\* including zero-balance recipients and spenders, before any debit.
LOCAL InScope(s, caller, arg) ==
    LET known(a) == Key(a) \in DOMAIN s.balances
    IN /\ known(Account(caller, arg.sub))
       /\ CASE arg.op = "approve" -> known(arg.spender)
             [] arg.op = "transfer" -> known(arg.to)
             [] arg.op = "transferFrom" -> known(arg.from) /\ known(arg.to)

\* Keep the raw request for identity. Canonicalizing an omitted option to
\* its effective value here could incorrectly merge two transactions.
Apply(s, p, now, caller, arg) ==
    LET request == [caller |-> caller, arg |-> arg]
        old == {i \in DOMAIN s.history : s.history[i] = request}
        dated == arg.created # None
    IN IF ~Assert(InScope(s, caller, arg), "ICRCLedger requires every account in the initial balances")
       THEN Result(s, "InvalidModel", None)
       ELSE IF arg.op = "approve" /\ arg.spender.owner = caller THEN Result(s, "SelfApprovalTrap", None)
       ELSE IF arg.fee # None /\ arg.fee # p.fee THEN Result(s, "BadFee", p.fee)
       ELSE IF dated /\ arg.created + p.maxAge < now THEN Result(s, "TooOld", None)
       ELSE IF dated /\ arg.created > now + p.drift THEN Result(s, "CreatedInFuture", now)
       ELSE IF dated /\ old # {} THEN Result(s, "Duplicate", (CHOOSE i \in old : TRUE) - 1)
       ELSE IF arg.op = "approve" THEN ApproveStep(s, p, now, request)
       ELSE TransferStep(s, p, now, request)
=============================================================================
