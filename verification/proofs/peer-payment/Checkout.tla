---------------------------- MODULE Checkout ----------------------------
EXTENDS Integers, Sequences
IC == INSTANCE ICRules
L == INSTANCE ICRCLedger
CONSTANT Fault
VARIABLES now, ledger, requests, desk, observed
vars == <<now, ledger, requests, desk, observed>>

\* One withdrawal from a desk for an authenticated payee. Only the
\* ledger sees its own balances. Both attempts use the original argument.
Source == L!Account("desk", L!None)
Payee == L!Account("payee", L!None)
Initial == [k \in {L!Key(Source), L!Key(Payee)} |-> IF k = L!Key(Source) THEN 9 ELSE 0]
Policy == L!Policy(1, 1, 0, TRUE)
Original == L!Transfer(L!None, Payee, 3, 1, 7, 0)
Send(arg) == [arg |-> arg, phase |-> "pending", answer |-> "none", handled |-> "none"]
Init ==
    /\ now = 0 /\ desk = "waiting" /\ observed = "none"
    /\ ledger = L!Start(Initial) /\ requests = <<Send(Original)>>

\* The first call can still be in flight when the desk sends a retry.
Retry ==
    /\ desk = "held" /\ Len(requests) = 1 /\ now = 1
    /\ LET arg == IF Fault = "Refresh" THEN [Original EXCEPT !.created = now] ELSE Original
       IN requests' = Append(requests, Send(arg))
    /\ desk' = "waiting" /\ observed' = "none" /\ UNCHANGED <<now, ledger>>

\* Same sender and destination, single-turn method. Delivered requests
\* execute in send order. A timed-out request may still execute, or drop.
AwaitingDelivery(i) == requests[i].phase \in {"pending", "timedOut"}
Peer(i, trap) ==
    /\ AwaitingDelivery(i)
    /\ Fault = "Overtake" \/ (\A j \in 1..(i-1) : ~AwaitingDelivery(j))
    /\ LET result == L!Apply(ledger, Policy, now, "desk", requests[i].arg)
           next == CASE requests[i].phase = "pending" -> "response"
                     [] i < Len(requests) -> "afterRetry"
                     [] OTHER -> "late"
       IN /\ ledger' = IC!Commit(ledger, result.state, ~trap, TRUE)
          /\ requests' = [requests EXCEPT ![i].phase = next,
                              ![i].answer = IF trap THEN "reject" ELSE result.status]
    /\ UNCHANGED <<now, desk, observed>>

Drop(i) ==
    /\ requests[i].phase = "timedOut"
    /\ requests' = [requests EXCEPT ![i].phase = "dropped"]
    /\ UNCHANGED <<now, ledger, desk, observed>>

\* Unknown may precede the peer's execution or replace a reply in flight.
\* A delivered reply can also trap in our own callback. Cleanup records
\* only a need for review. A failed cleanup leaves our original image.
Review(old) == IF Fault = "RefundOnTrap" THEN "released" ELSE "held"
Handle(i, unknown, how) ==
    /\ requests[i].phase = "response"
       \/ (unknown /\ requests[i].phase = "pending")
    /\ LET answer == IF unknown THEN "unknown" ELSE requests[i].answer
           next == CASE answer \in {"Ok", "Duplicate"} -> "paid"
                     [] answer = "TooOld" /\ (i = 1 \/ Fault = "ExpiryProvesMiss") -> "released"
                     [] OTHER -> "held"
           returned == how = "normal"
       IN /\ desk' = IC!HandleResponse(desk, next, Review, how # "skipped",
                                       returned, how = "cleanup")
          /\ observed' = IF returned THEN answer ELSE observed
          /\ requests' = [requests EXCEPT ![i].handled = how,
                             ![i].phase = IF @ = "pending" THEN "timedOut" ELSE "finished"]
    /\ UNCHANGED <<now, ledger>>

Next ==
    \/ /\ now < 2 /\ now' = now + 1 /\ UNCHANGED <<requests, ledger, desk, observed>>
    \/ Retry
    \/ \E i \in DOMAIN requests : Drop(i)
    \/ \E i \in DOMAIN requests, trap \in BOOLEAN : Peer(i, trap)
    \/ \E i \in DOMAIN requests, unknown \in BOOLEAN, how \in {"normal", "cleanup", "cleanupTrap", "skipped"} :
           Handle(i, unknown, how)
    \/ /\ now = 2
       /\ \A i \in DOMAIN requests : requests[i].phase \in {"late", "afterRetry", "finished", "dropped"}
       /\ UNCHANGED vars

Ordered == Len(requests) = 2 /\ AwaitingDelivery(1) => requests[2].answer = "none"
Count == Len(ledger.history)
Once == Count <= 1
PaidHasReceipt == desk = "paid" => Count = 1 /\ observed \in {"Ok", "Duplicate"}
NoDoublePayout == desk = "released" => Count = 0
Balances ==
    /\ ledger.balances[L!Key(Source)] = 9 - 4 * Count
    /\ ledger.balances[L!Key(Payee)] = 3 * Count
NeverRecovered == ~(requests[1].handled = "cleanup" /\ observed = "Duplicate" /\ desk = "paid")
NeverExpiredRetry == ~(Count = 1 /\ observed = "TooOld" /\ desk = "held")
NeverLate == ~(requests[1].phase = "afterRetry" /\ requests[1].answer = "Ok"
               /\ observed = "Duplicate" /\ desk = "paid")
NeverDropped == ~(requests[1].phase = "dropped" /\ observed = "Ok" /\ desk = "paid")
NeverReleased == ~(desk = "released" /\ Count = 0)
NeverSkipped == ~(Count = 1 /\ requests[1].handled = "skipped" /\ desk = "waiting")
=========================================================================
