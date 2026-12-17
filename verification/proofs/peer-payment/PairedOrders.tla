--------------------------- MODULE PairedOrders ---------------------------
EXTENDS Integers, Sequences
L == INSTANCE ICRCLedger
R == INSTANCE Recovery
CONSTANT Fault
VARIABLES split, fencing, ledgers, delivered, replies, resolved, posts, observed
vars == <<split, fencing, ledgers, delivered, replies, resolved, posts, observed>>

\* Both calls have already been sent, in order. Each pays three units
\* plus one fee. They may share a ledger or both receive transaction zero.
Orders == {1, 2}
Peers == {"east", "west"}
Peer(i) == IF i = 1 \/ ~split THEN "east" ELSE "west"
Source == L!Account("desk", L!None)
Payee(i) == L!Account(IF i = 1 THEN "ada" ELSE "bob", L!None)
Accounts == {L!Key(Source), L!Key(Payee(1)), L!Key(Payee(2))}
Initial == [k \in Accounts |-> IF k = L!Key(Source) THEN 9 ELSE 0]
Arg(i) == L!Transfer(L!None, Payee(i), 3, 1, i, 0)
Request(i) == [peer |-> Peer(i), order |-> i, caller |-> "desk", arg |-> Arg(i)]
Receipt(request, index) == [kind |-> "Applied", request |-> request, index |-> index]
Policy == L!Policy(1, 1, 0, TRUE)

Init ==
    /\ split \in BOOLEAN /\ fencing \in BOOLEAN
    /\ ledgers = [p \in Peers |-> L!Start(Initial)]
    /\ delivered = {}
    /\ replies = [i \in Orders |-> R!Open]
    /\ resolved = [i \in Orders |-> R!Open]
    /\ posts = [i \in Orders |-> 0]
    /\ observed = "none"

\* Optional stronger peer contract. Only the peer can atomically fence
\* future execution at the point where it applies transfers. Ordinary
\* ICRC transfers alone offer no such operation.
Fence(i) ==
    /\ fencing /\ replies[i] = R!Open
    /\ replies' = [replies EXCEPT ![i] = R!Fence(@, Request(i))]
    /\ UNCHANGED <<split, fencing, ledgers, delivered, resolved, posts, observed>>

\* A lost reply can lead to one exact retry at the same clock reading.
\* A Duplicate names the original index. The peer associates the index
\* with the immutable request using the direct call context.
Transfer(i, retry) ==
    /\ IF retry
       THEN /\ replies[i].kind = "Applied" /\ ~replies[i].duplicate /\ resolved[i] = R!Open
            /\ split \/ delivered = Orders
       ELSE i \notin delivered /\ (split \/ i = 1 \/ 1 \in delivered)
    /\ delivered' = delivered \cup {i}
    /\ LET p == Peer(i)
           arg == IF Fault = "WrongPayee" THEN [Arg(i) EXCEPT !.to = Payee(3-i)] ELSE Arg(i)
           result == L!Apply(ledgers[p], Policy, 0, "desk", arg)
           fenced == replies[i].kind = "Fenced"
       IN /\ IF ~fenced \/ Fault = "PayAfterFence"
              THEN ledgers' = [ledgers EXCEPT ![p] = result.state]
              ELSE UNCHANGED ledgers
          /\ IF fenced THEN UNCHANGED replies
              ELSE /\ result.status = (IF retry THEN "Duplicate" ELSE "Ok")
                   /\ replies' = [replies EXCEPT ![i] =
                          [kind |-> "Applied", request |-> Request(i),
                           index |-> result.value, duplicate |-> retry]]
    /\ UNCHANGED <<split, fencing, resolved, posts, observed>>

\* The local decision only sees the authenticated origin, saved context,
\* reply and local records. The ledger state is available to invariants.
Handle(i, origin, reply, tag) ==
    LET request == Request(i)
        source == IF Fault = "TrustBody" THEN request.peer ELSE origin
        answer == CASE Fault = "ReleaseUnseen" /\ reply.kind = "Unseen" ->
                           R!Decision(request, "Fenced")
                    [] Fault = "MatchAmount" /\ reply.request.order # request.order
                           /\ reply.request.arg.amount = request.arg.amount ->
                           [reply EXCEPT !.request = request]
                    [] Fault = "IgnorePayload" -> [reply EXCEPT !.request.arg = request.arg]
                    [] OTHER -> reply
        saved == IF Fault = "ReplayPost" THEN R!Open ELSE resolved[i]
        outcome == R!Resolve(saved, request, source, answer)
        publish == saved = R!Open /\ outcome # R!Open
        old == resolved[3-i]
        record == IF Fault = "ReuseIndex" /\ ~split /\ old.kind = "Applied"
                      /\ outcome.kind = "Applied"
                  THEN [outcome EXCEPT !.index = old.index] ELSE outcome
    IN /\ resolved' = IF publish THEN [resolved EXCEPT ![i] = record] ELSE resolved
       /\ posts' = IF publish THEN [posts EXCEPT ![i] = @ + 1] ELSE posts
       \* The observer inspects the original origin and reply before any
       \* application transformation. It cannot influence the decision.
       /\ observed' = IF publish /\ (origin # request.peer \/ reply.request # request)
                       THEN "unbound" ELSE tag
       /\ UNCHANGED <<split, fencing, ledgers, delivered, replies>>

\* A snapshot may arrive before execution. Also try a stale argument
\* under the same business key, another order's actual reply and a
\* claimed success from the wrong principal.
Evidence(i) ==
    \/ Handle(i, Peer(i), R!Inspect(replies[i], Request(i)),
              IF i = 1 /\ replies[i] = R!Open THEN "empty1" ELSE "direct")
    \/ /\ replies[3-i].kind = "Applied" /\ resolved[i] = R!Open
       /\ Handle(i, Peer(3-i), replies[3-i], "other")
    \/ /\ replies[i] = R!Open
       /\ Handle(i, Peer(i), Receipt([Request(i) EXCEPT !.arg.memo = 9], 0), "stale")
    \/ /\ replies[i] = R!Open
       /\ Handle(i, "stranger", Receipt(Request(i), 0), "wrongPeer")

Next ==
    \/ \E i \in Orders : Fence(i) \/ Evidence(i)
    \/ \E i \in Orders, retry \in BOOLEAN : Transfer(i, retry)

\* Independent observers check the completed effects and their ownership.
\* Transaction indices are zero-based. The TLA+ sequence starts at one.
Paid(i) == resolved[i].kind = "Applied"
Authenticated == observed # "unbound"
UniqueReceipt ==
    (Paid(1) /\ Paid(2)) => <<Peer(1), resolved[1].index>> # <<Peer(2), resolved[2].index>>
SinglePost == \A i \in Orders : posts[i] = (IF resolved[i] = R!Open THEN 0 ELSE 1)
FinalRelease == \A i \in Orders : resolved[i].kind = "Fenced" =>
    fencing /\ replies[i] = R!Decision(Request(i), "Fenced")
ExactReceipt ==
    \A i \in Orders : Paid(i) =>
        LET h == ledgers[Peer(i)].history
            n == resolved[i].index + 1
        IN /\ resolved[i].request = Request(i) /\ n \in DOMAIN h
           /\ h[n] = [caller |-> "desk", arg |-> Arg(i)]
Effect(p, i) == IF Peer(i) = p /\ i \in delivered /\ replies[i].kind # "Fenced" THEN 1 ELSE 0
Balances ==
    \A p \in Peers :
        LET ledger == ledgers[p]
            n == Effect(p, 1) + Effect(p, 2)
        IN /\ Len(ledger.history) = n
           /\ ledger.balances[L!Key(Source)] = 9 - 4*n
           /\ \A i \in Orders : ledger.balances[L!Key(Payee(i))] = 3*Effect(p, i)

NeverSeparate == ~(split /\ Paid(1) /\ Paid(2) /\ resolved[1].index = 0 /\ resolved[2].index = 0)
NeverInterleaved == ~(~split /\ replies[1].kind = "Applied" /\ resolved[1] = R!Open /\ Paid(2)
                      /\ resolved[2].index = 1)
NeverRetry == ~(Paid(1) /\ resolved[1].duplicate /\ Paid(2))
NeverHeld == ~(observed = "other" /\ ~split /\ resolved[2] = R!Open /\ Paid(1))
NeverLateCommit == ~(~fencing /\ observed = "empty1" /\ replies[1].kind = "Applied"
                     /\ resolved[1] = R!Open)
NeverFenced == ~(resolved[1].kind = "Fenced" /\ 1 \in delivered /\ Paid(2))
===========================================================================
