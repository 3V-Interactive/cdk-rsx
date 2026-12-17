---------------------------- MODULE QueryDesk -----------------------------
EXTENDS Naturals, TLC
Q == INSTANCE ICQuery
Cy == INSTANCE ICCycles
CONSTANT Fault
VARIABLES phase, event
vars == <<phase, event>>
Init == phase = "start" /\ event = [step |-> ""]

Images == [id \in {"desk", "peer", "remote", "stopped"} |->
              Q!Image(IF id = "remote" THEN 2 ELSE 1, id # "stopped", 0)]
Root(profile) == Q!Enter(profile, Images, "query", "desk", "user", "composite")
Modes == {"query", "replicated", "transform"}
Kinds == {"ordinary", "composite", "update"}

\* The unit is a billion cycles. Assume a delivered response. An
\* administrator may change the minimum after the call is committed.
Offer ==
    /\ phase = "start" /\ phase' = "sent"
    /\ event' = [step |-> "pending", payment |-> Cy!Start(10), minimum |-> 0]
Charge(step) ==
    /\ phase = "sent" /\ phase' = "charged"
    /\ LET target == IF step = "own" THEN "desk" ELSE "peer"
           current == CASE step = "equal" -> 10 [] step \in {"under","own"} -> 11 [] OTHER -> 0
           minimum == CASE Fault = "OldMinimum" -> event.minimum
                       [] Fault = "DenyEqual" -> current + 1 [] OTHER -> current
           who == IF Fault = "ChargeSelf" THEN "other" ELSE "desk"
           gate == Cy!Admit(who, target, event.payment, minimum)
       IN IF ~gate.allowed
          THEN event' = [step |-> step, ran |-> FALSE, code |-> gate.code, bounded |-> FALSE,
                         cert |-> FALSE, marker |-> Images[target].wasm, bumped |-> FALSE,
                         funds |-> Cy!Deliver(gate.cycles)]
          ELSE LET q == Q!Enter("Replica", Images, "replicated", target, who, "ordinary")
                   tentative == [q EXCEPT !.work = 1]
                   r == Q!Replicated(tentative, gate.cycles.attached, 4, step # "trap", TRUE)
               IN event' = [step |-> step, ran |-> TRUE,
                            bounded |-> Q!Deadline(q, IF step = "bounded" THEN 4 ELSE 0) # 0
                                        /\ Fault # "ClearDeadline",
                            cert |-> Q!Certificate(q), code |-> CASE step = "trap" -> 5
                                         [] step = "reject" -> 4 [] OTHER -> 0,
                            marker |-> IF Fault = "PersistQuery" THEN tentative.work ELSE r.wasm,
                            bumped |-> r.bump /\ Fault # "SkipBump",
                            funds |-> Cy!Deliver(IF Fault = "RefundAll"
                                         THEN Cy!EndTurn(event.payment, event.payment, TRUE, TRUE, TRUE)
                                         ELSE r.cycles)]

\* Start two requests for sibling and early, one in each other case.
\* The identical destination gives a fixed first callback in the probe.
Scans == {"self", "peer", "remote", "sibling", "early", "via"}
Scan(step, profile) ==
    LET root == Root(profile)
        ids == IF step \in {"sibling", "early"} THEN {1, 2} ELSE {1}
    IN /\ phase = "start" /\ phase' = "scan"
       /\ event' = [step |-> step, rootCert |-> Q!Certificate(root),
                    frame |-> Q!Wait(root, 1, ids), child |-> 0,
                    childCert |-> FALSE, callbackCert |-> FALSE,
                    rejected |-> FALSE, count |-> 0]

\* via is an ordinary child attempting another ordinary query. In the
\* strict profile its attempt traps and the parent sees a reject.
Read(f, step) ==
    LET target == CASE step = "self" -> "desk" [] step = "remote" -> "remote" [] OTHER -> "peer"
        edge == Q!Route(f, target, "ordinary", 2, TRUE)
        child == IF edge = "invoke" THEN Q!Child(f, target, "ordinary", 2, TRUE) ELSE f
        nested == step = "via"
        denied == nested /\ Q!Route(child, "peer", "ordinary", 2, TRUE) = "trap"
        observed == IF nested /\ ~denied THEN Q!Child(child, "peer", "ordinary", 2, TRUE) ELSE child
    IN [abort |-> edge = "abort", rejected |-> edge = "reject" \/ denied,
        value |-> IF edge # "invoke" \/ denied THEN 0
                  ELSE IF Fault = "ShareParent" /\ step = "self" THEN f.work ELSE observed.work,
        cert |-> edge = "invoke" /\ ~denied /\ Q!Certificate(observed)]

Handle ==
    /\ phase = "scan"
    /\ LET f == event.frame
           r == Read(f, event.step)
           id == event.count + 1
           trap == event.step = "sibling" /\ id = 1
           clean(old) == old + 2
           answer == Q!Resume(f, id, {}, IF trap THEN 9 ELSE f.work, "reply", ~trap,
                              clean, Fault # "LoseCleanup")
       IN IF r.abort /\ Fault # "CatchRemote"
          THEN /\ phase' = "aborted" /\ UNCHANGED event
          ELSE /\ phase' = IF answer.outcome = "open" THEN "scan" ELSE "answered"
               /\ event' = [event EXCEPT !.count = id, !.frame = answer, !.child = r.value,
                     !.childCert = r.cert, !.rejected = r.rejected,
                     !.callbackCert = Q!Certificate(answer) \/ Fault = "CallbackCertificate"]

\* A query quotes one item. The price can already have changed when
\* the client reads the quote, or change before the purchase executes.
\* Only the replicated update can approve a sale at the current price.
Quote(live, snapshot) ==
    LET book == [id \in {"desk"} |-> Q!Image(1, TRUE, snapshot)]
        q == Q!Enter("Spec", book, "query", "desk", "user", "ordinary")
    IN /\ phase = "start" /\ snapshot <= live /\ phase' = "quoted"
       /\ event' = [step |-> "quote", price |-> q.work, live |-> live, later |-> FALSE, bought |-> FALSE]
Reprice ==
    /\ phase = "quoted" /\ event.live = 1
    /\ event' = [event EXCEPT !.live = 2, !.later = TRUE] /\ UNCHANGED phase
Buy ==
    /\ phase = "quoted" /\ phase' = "complete"
    /\ event' = [event EXCEPT !.bought = event.price = event.live \/ Fault = "TrustQuote"]

Next ==
    \/ Offer
    \/ \E step \in {"reply", "reject", "trap", "bounded", "under", "equal", "own"} : Charge(step)
    \/ \E step \in Scans, profile \in {"Spec", "Replica"} : Scan(step, profile)
    \/ Handle
    \/ \E live, snapshot \in 1..2 : Quote(live, snapshot)
    \/ Reprice \/ Buy
    \/ /\ phase \in {"answered", "aborted", "charged", "complete"} /\ UNCHANGED vars

Admission ==
    /\ Cy!MeetsMinimum("ingress", "user", "desk", 0, 11)
    /\ Q!Deadline(Q!Enter("Spec", Images, "replicated", "peer", "desk", "ordinary"), 4) = 0
    /\ \A m \in Modes, k \in Kinds :
        Q!Admits(m, k, TRUE) = (k = "ordinary" \/ (k = "composite" /\ m = "query"))
    /\ \A p \in {"Spec", "Replica"} :
        LET f == Root(p)
        IN /\ ~Q!CanCall(Q!Enter(p, Images, "query", "desk", "user", "ordinary"))
           /\ Q!Route(f, "peer", "composite", 1, TRUE) = "invoke"
           /\ Q!Route(f, "peer", "update", 1, TRUE) = "reject"
           /\ Q!Route(f, "stopped", "ordinary", 1, TRUE) = "reject"
           /\ Q!Route(f, "peer", "ordinary", 1, FALSE) = "limit"
           /\ Q!Route(Q!Child(f, "peer", "composite", 1, TRUE), "desk", "ordinary", 1, TRUE) = "limit"
           /\ Q!Management(f, "canister_status", TRUE, TRUE)
           /\ ~Q!Management(f, "canister_status", FALSE, TRUE)
           /\ ~Q!Management(f, "canister_status", TRUE, FALSE)
           /\ ~Q!Management(f, "stop_canister", TRUE, TRUE)
ChargeRules == phase = "charged" =>
    /\ event.bounded = (event.step = "bounded")
    /\ event.ran = (event.step # "under") /\ ~event.cert /\ event.marker = 0
    /\ event.bumped = (event.step \notin {"trap", "under"})
    /\ event.code = CASE event.step \in {"trap", "under"} -> 5 [] event.step = "reject" -> 4 [] OTHER -> 0
    /\ Cy!Accounting(event.funds) /\ event.funds.attached = 10
    /\ event.funds.refunded = IF event.step \in {"trap", "under"} THEN 10 ELSE 6
Isolation == phase = "answered" =>
    /\ event.child = 0 /\ event.rootCert /\ ~event.callbackCert
    /\ event.childCert = (event.step = "self")
    /\ event.frame.sender = "user"
Traversal == phase \in {"answered", "aborted"} =>
    LET spec == event.frame.profile = "Spec"
    IN /\ (phase = "aborted") = (spec /\ event.step = "remote")
       /\ phase = "answered" =>
           /\ event.frame.pending = {}
           /\ event.rejected = (event.step = "remote" \/ (spec /\ event.step = "via"))
           /\ event.frame.outcome = IF spec /\ event.step = "sibling" THEN "failed" ELSE "reply"
           /\ event.count = IF ~spec /\ event.step = "sibling" THEN 2 ELSE 1
           /\ event.frame.outcome = "reply" => event.frame.work = IF event.step = "sibling" THEN 3 ELSE 1
CurrentPrice == phase = "complete" => event.bought = (event.price = event.live)

NeverPaidReply == ~(phase = "charged" /\ event.step = "reply" /\ event.funds.accepted = 4)
NeverPaidReject == ~(phase = "charged" /\ event.step = "reject" /\ event.funds.accepted = 4)
NeverPaidTrap == ~(phase = "charged" /\ event.step = "trap" /\ event.funds.refunded = 10)
NeverBounded == ~(phase = "charged" /\ event.bounded /\ event.funds.accepted = 4)
NeverMinimum == ~(phase = "charged" /\ ~event.ran /\ event.funds.refunded = 10)
NeverEqual == ~(phase = "charged" /\ event.step = "equal" /\ event.ran)
NeverOwn == ~(phase = "charged" /\ event.step = "own" /\ event.ran)
NeverSelf == ~(phase = "answered" /\ event.childCert /\ event.child # event.frame.work)
NeverRemoteAbort == ~(phase = "aborted")
NeverRemoteCallback == ~(phase = "answered" /\ event.step = "remote" /\ event.rejected)
NeverSibling == ~(phase = "answered" /\ event.count = 2 /\ event.frame.work = 3)
NeverSiblingAbort == ~(phase = "answered" /\ event.step = "sibling" /\ event.frame.outcome = "failed")
NeverShortCircuit == ~(phase = "answered" /\ event.step = "early" /\ event.count = 1)
NeverNested == ~(phase = "answered" /\ event.step = "via" /\ ~event.rejected)
NeverStale == ~(phase = "complete" /\ ~event.later /\ ~event.bought)
NeverRepriced == ~(phase = "complete" /\ event.later /\ ~event.bought)
NeverSold == ~(phase = "complete" /\ event.bought)

Trace ==
    CASE phase = "charged" -> PrintT(<<"RQ", event.step, event.code, event.funds.refunded,
                                      event.marker, event.bumped, event.bounded>>)
      [] phase = "answered" /\ event.frame.profile = "Replica" /\ event.step # "early" ->
         PrintT(<<"CQ", event.step, event.frame.work, event.rootCert, event.child,
                   event.childCert, event.callbackCert, event.rejected>>)
      [] OTHER -> TRUE
============================================================================
