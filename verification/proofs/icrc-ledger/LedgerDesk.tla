----------------------------- MODULE LedgerDesk -----------------------------
EXTENDS Integers, Sequences
L == INSTANCE ICRCLedger
CONSTANT Fault
VARIABLES group, ledger, trace, last, laws
vars == <<group, ledger, trace, last, laws>>

Nil == L!None
Alice == L!Account("alice", Nil)
Vault == L!Account("alice", 1)
Desk == L!Account("desk", Nil)
Bob == L!Account("bob", Nil)
Accounts == {Alice, Vault, Desk, L!Account("desk", 1), Bob}
Keys == {L!Key(a) : a \in Accounts}
Initial == [k \in Keys |-> CASE k = L!Key(Alice) -> 8
                              [] k = L!Key(Vault) -> 5
                              [] k = L!Key(Bob) -> 4
                              [] OTHER -> 0]
Policy == L!Policy(1, 1, 1, TRUE)
Default == L!Transfer(Nil, Desk, 2, Nil, 0, 2)
Grant == L!Approve(Nil, Desk, 4, 0, 3, Nil, 0, 2)
Spend == L!TransferFrom(Nil, Alice, Bob, 2, Nil, 0, 2)
Request(at, who, arg) == [at |-> at, caller |-> who, arg |-> arg]
Action(who, arg) == Request(2, who, arg)

\* Try all ordered pairs of sends and all ordered triples of competing
\* spender/owner actions. Other families isolate clock and authority edges.
Sends ==
    {Action("alice", Default), Action("bob", Default),
     Action("alice", [Default EXCEPT !.memo = 1]),
     Action("alice", [Default EXCEPT !.fee = 1]),
     Action("alice", [Default EXCEPT !.sub = 0]),
     Action("alice", [Default EXCEPT !.sub = 1]),
     Action("alice", [Default EXCEPT !.created = Nil]),
     Action("alice", [Default EXCEPT !.to = Alice])}
Race ==
    {Action("alice", Grant), Action("desk", Spend),
     Action("alice", L!Approve(Nil, Desk, 0, 4, Nil, Nil, 1, 2)),
     Action("alice", L!Approve(Nil, Desk, 3, 4, Nil, Nil, 2, 2)),
     Action("desk", [Spend EXCEPT !.memo = 1])}
AfterGrant ==
    {Action("desk", [Spend EXCEPT !.sub = 1]),
     Action("desk", [Spend EXCEPT !.from = Vault]),
     Action("desk", [Spend EXCEPT !.from = L!Account("alice", 0)]),
     Action("alice", [Spend EXCEPT !.sub = 1]),
     Action("bob", Spend), Action("alice", Spend),
     Action("desk", [Spend EXCEPT !.amount = 4]),
     Action("desk", [Spend EXCEPT !.amount = 3]),
     Request(3, "desk", Spend), Request(3, "alice", Grant),
     Request(3, "alice", [Grant EXCEPT !.memo = 1]),
     Request(3, "alice", [Grant EXCEPT !.expires = Nil]),
     Request(4, "desk", Spend)}
Edges ==
    {Action("alice", [Default EXCEPT !.created = t]) : t \in 0..4}
    \cup {Action("alice", [Default EXCEPT !.fee = 0, !.created = t]) : t \in 0..4}
    \cup {Action("alice", [Grant EXCEPT !.spender = Vault, !.fee = f, !.created = t]) :
          f \in {0, Nil}, t \in {0, 2, 4}}
    \cup {Action("alice", [Default EXCEPT !.amount = 8]),
          Action("alice", [Grant EXCEPT !.amount = 9]),
          Action("desk", [Grant EXCEPT !.spender = Alice])}
Limit == CASE group = "race" -> 3 [] group = "edges" -> 1 [] OTHER -> 2
Inputs == CASE group = "race" -> Race
            [] group = "send" -> Sends
            [] group = "edges" -> Edges
            [] OTHER -> IF trace = <<>> THEN {Action("alice", Grant)} ELSE AfterGrant

\* Deliberate mistakes in a client or a rival ledger design. The checker
\* still evaluates the original request, time and authenticated caller.
Observe(s, q) ==
    LET a == q.arg
        call(p, time, who, arg) == L!Apply(s, p, time, who, arg)
        actual == call(Policy, q.at, q.caller, a)
    IN CASE Fault = "DropMemo" /\ a.op = "transfer" /\ a.memo = 1
              /\ s.history = <<[caller |-> q.caller, arg |-> Default]>> ->
                call(Policy, q.at, q.caller, [a EXCEPT !.memo = 0])
         [] Fault = "DropCaller" /\ q.caller = "bob" /\ a = Default
              /\ s.history = <<[caller |-> "alice", arg |-> Default]>> ->
                call(Policy, q.at, "alice", a)
         [] Fault = "BlindReset" /\ a.op = "approve" /\ a.expected = 4
              /\ s.grants[L!Key(Alice), L!Key(Desk)].amount = 1 ->
                call(Policy, q.at, q.caller, [a EXCEPT !.expected = Nil])
         [] Fault = "AliasSpender" /\ a.op = "transferFrom" /\ q.caller = "desk" /\ a.sub = 1 ->
                call(Policy, q.at, q.caller, [a EXCEPT !.sub = Nil])
         [] Fault = "SpendExpired" /\ a.op = "transferFrom" /\ q.at = 3 ->
                call(Policy, 2, q.caller, a)
         [] Fault = "AliasOwner" /\ q.caller = "alice" /\ a.op = "transferFrom" /\ a.sub = 1 ->
                call(Policy, q.at, q.caller, [a EXCEPT !.sub = Nil])
         [] Fault = "AllowOld" -> call([Policy EXCEPT !.maxAge = 2], q.at, q.caller, a)
         [] Fault = "LeakFee" /\ actual.status = "AllowanceChanged" ->
                [actual EXCEPT !.state.balances[L!Key(Alice)] = @ - 1]
         [] Fault = "FreeSpendFee" /\ actual.status = "Ok" /\ a.op = "transferFrom" /\ q.caller = "desk" ->
                [actual EXCEPT !.state.grants[L!Key(Alice), L!Key(Desk)].amount = @ + 1]
         [] Fault = "DoubleCredit" /\ actual.status = "Ok" /\ a.op = "transfer" ->
                [actual EXCEPT !.state.balances[L!Key(a.to)] = @ + a.amount]
         [] Fault = "OverfundGrant" /\ a.op = "approve" /\ a.amount = 9 ->
                [actual EXCEPT !.state = s, !.status = "InsufficientFunds", !.value = 8]
         [] Fault = "WrongIndex" /\ actual.status = "Duplicate" -> [actual EXCEPT !.value = @ + 1]
         [] Fault = "AgeBeforeFee" /\ a = [Default EXCEPT !.fee = 0, !.created = 0] ->
                call(Policy, q.at, q.caller, [a EXCEPT !.fee = Nil])
         [] Fault = "FeeBeforeSelf" /\ a.op = "approve" /\ a.spender.owner = q.caller
              /\ a.fee = 0 -> [actual EXCEPT !.status = "BadFee", !.value = 1]
         [] OTHER -> actual

\* Check each observable field independently, including untouched accounts.
Check(s, q, result) ==
    LET a == q.arg
        ok == result.status = "Ok"
        s2 == result.state
        actor == L!Key(L!Account(q.caller, a.sub))
        approve == a.op = "approve"
        pull == a.op = "transferFrom"
        source == IF pull THEN L!Key(a.from) ELSE actor
        agent == IF approve THEN L!Key(a.spender) ELSE actor
        target == IF approve THEN source ELSE L!Key(a.to)
        amount == IF approve THEN 0 ELSE a.amount
        delegated == pull /\ source # actor
        prev == s.grants[source, agent]
        active == IF prev.expires = Nil \/ prev.expires > q.at THEN prev.amount ELSE 0
        dated == a.created # Nil
        req == [caller |-> q.caller, arg |-> a]
        prior == {i \in DOMAIN s.history : s.history[i] = req}
        fresh == ~dated \/ (q.at - 1 <= a.created /\ a.created <= q.at + 1)
        same == dated /\ prior # {}
        \* An error needs a reason in the original inputs. In particular
        \* a grant requires just the fee, even if it exceeds the balance.
        justified ==
            CASE result.status = "BadFee" -> a.fee \notin {Nil, 1} /\ result.value = 1
              [] result.status = "InsufficientFunds" ->
                    s.balances[source] < amount + 1 /\ result.value = s.balances[source]
              [] result.status = "InsufficientAllowance" ->
                    delegated /\ active < amount + 1 /\ result.value = active
              [] result.status = "SelfApprovalTrap" -> approve /\ a.spender.owner = q.caller
              [] result.status = "Expired" -> approve /\ a.expires # Nil /\ a.expires <= q.at
                                                /\ result.value = q.at
              [] result.status = "AllowanceChanged" ->
                    approve /\ a.expected \notin {Nil, active} /\ result.value = active
              [] result.status = "TooOld" -> dated /\ a.created < q.at - 1
              [] result.status = "CreatedInFuture" ->
                    dated /\ a.created > q.at + 1 /\ result.value = q.at
              [] OTHER -> result.status \in {"Ok", "Duplicate"}
    IN [refused |-> ok \/ s2 = s,
        justified |-> justified,
        receipt |-> ~ok \/ (result.value = Len(s.history) /\ s2.history = Append(s.history, req)),
        replay |-> IF same /\ fresh
                   THEN result.status = "Duplicate" /\ result.value + 1 \in prior
                   ELSE result.status # "Duplicate",
        \* This provider checks self-approval and fee before the clock.
        time |-> IF approve /\ a.spender.owner = q.caller THEN result.status = "SelfApprovalTrap"
                 ELSE IF a.fee \notin {Nil, 1} THEN result.status = "BadFee"
                 ELSE fresh \/ result.status = (IF a.created < q.at THEN "TooOld" ELSE "CreatedInFuture"),
        authority |-> ~ok \/ (/\ a.fee \in {Nil, 1}
                              /\ (~delegated \/ active >= amount + 1)
                              /\ s.balances[source] >= amount + 1
                              /\ (~approve \/ (a.spender.owner # q.caller
                                  /\ a.expected \in {Nil, active}
                                  /\ (a.expires = Nil \/ a.expires > q.at)))),
        funds |-> ~ok \/ s2.balances =
               [k \in Keys |-> s.balances[k] - (IF k = source THEN amount + 1 ELSE 0)
                                             + (IF k = target THEN amount ELSE 0)],
        grants |-> ~ok \/ s2.grants =
               [pair \in DOMAIN s.grants |->
                  IF pair # <<source, agent>> \/ ~(approve \/ delegated) THEN s.grants[pair]
                  ELSE LET value == IF approve THEN a.amount ELSE active - amount - 1
                       IN [amount |-> value, expires |-> IF value = 0 THEN Nil
                                                         ELSE IF approve THEN a.expires ELSE prev.expires]]]

Init ==
    /\ group \in {"send", "race", "edges", "boundary"}
    /\ ledger = L!Start(Initial)
    /\ trace = <<>> /\ last = "init" /\ laws = <<>>
Submit ==
    /\ Len(trace) < Limit
    /\ \E q \in Inputs :
        LET result == Observe(ledger, q)
        IN /\ ledger' = result.state /\ last' = result.status
           /\ trace' = Append(trace, q) /\ laws' = Check(ledger, q, result)
    /\ UNCHANGED group
Next == Submit \/ (Len(trace) = Limit /\ UNCHANGED vars)

RefusalFrame == trace = <<>> \/ laws.refused
Receipt == trace = <<>> \/ laws.receipt
Dedup == trace = <<>> \/ laws.replay
Clock == trace = <<>> \/ laws.time
Justified == trace = <<>> \/ laws.justified
Authority == trace = <<>> \/ laws.authority
Balances == trace = <<>> \/ laws.funds
Allowances == trace = <<>> \/ laws.grants
Supply == LET b == ledger.balances
          IN /\ \A k \in Keys : b[k] >= 0
             /\ b[<<"alice",0>>] + b[<<"alice",1>>] + b[<<"bob",0>>]
                + b[<<"desk",0>>] + b[<<"desk",1>>] + Len(ledger.history) = 17

NeverAgeSplit ==
    ~(last = "TooOld" /\ trace = <<Action("alice", [Default EXCEPT !.created = 0])>>
      /\ L!Apply(ledger, L!Policy(1, 2, 1, TRUE), 2, "alice", trace[1].arg).status = "Ok")
NeverAliasPair == ~(trace = <<Action("alice", Default), Action("alice", [Default EXCEPT !.sub = 0])>>
                     /\ Len(ledger.history) = 2 /\ ledger.balances[L!Key(Alice)] = 2)
NeverSpent == ~(trace = <<Action("alice", Grant), Action("desk", Spend)>> /\ last = "Ok")
NeverRace == ~(Len(trace) = 3 /\ trace[1] = Action("alice", Grant)
                /\ trace[2] = Action("desk", Spend) /\ trace[3].arg.amount = 0
                /\ last = "AllowanceChanged")
NeverDuplicate == ~(last = "Duplicate" /\ trace[Len(trace)] = Action("desk", Spend))
NeverExpired == ~(group = "boundary" /\ Len(trace) = 2 /\ trace[2].at = 3
                  /\ last = "InsufficientAllowance")
NeverUntagged == ~(Len(trace) = 2 /\ trace[1] = trace[2]
                   /\ trace[1].arg.created = Nil /\ Len(ledger.history) = 2)
NeverDifferentCaller == ~(Len(trace) = 2 /\ trace[1].arg = trace[2].arg
                          /\ trace[1].caller # trace[2].caller /\ Len(ledger.history) = 2)
NeverRenewed == ~(group = "boundary" /\ Len(trace) = 2 /\ trace[2].at = 3
                  /\ last = "Ok" /\ L!Allowance(ledger, 3, Alice, Desk) = L!Grant(4, Nil))
NeverFeeShort == ~(group = "boundary" /\ Len(trace) = 2 /\ trace[2].arg.amount = 4
                   /\ last = "InsufficientAllowance")
NeverRevoke == ~(group = "race" /\ last = "Ok" /\ trace[Len(trace)].arg.amount = 0)
NeverOverBalance == ~(last = "Ok" /\ trace[Len(trace)].arg.amount = 9)
NeverBadFeeAndOld == ~(last = "BadFee" /\ trace = <<Action("alice", [Default EXCEPT !.fee = 0, !.created = 0])>>)
NeverSelfAndBadFee == ~(last = "SelfApprovalTrap" /\ trace[Len(trace)].arg.fee = 0)
=============================================================================
