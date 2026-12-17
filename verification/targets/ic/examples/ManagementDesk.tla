--------------------------- MODULE ManagementDesk ---------------------------
EXTENDS Naturals, FiniteSets
M == INSTANCE ICManagement
CONSTANT Fault
VARIABLES target, now, busy, sent, replies, resolved, won
vars == <<target, now, busy, sent, replies, resolved, won>>

\* One active subnet with an effective admin. The desk and the admin
\* each request a stop. A viewer can read status and fund the canister
\* but cannot change its lifecycle. Other principals can also deposit.
Routes == [id \in {"vault", "other"} |-> "north"]
Policy == M!Policy({"desk"}, {"admin"}, {"viewer"}, FALSE)
Initial == M!Target("vault", "north", Policy, 10)
Stops == {"first", "second"}
Calls == Stops \cup {"resume", "view", "probe", "fund"}
Method(k) == CASE k = "resume" -> "start_canister"
               [] k = "view" -> "canister_status"
               [] k = "fund" -> "deposit_cycles"
               [] OTHER -> "stop_canister"
Actor(k) == CASE k = "second" -> "admin"
              [] k \in {"first", "resume"} -> "desk"
              [] OTHER -> "viewer"
Amount(k) == CASE k = "first" -> 3 [] k = "fund" -> 5 [] k = "second" -> 0 [] OTHER -> 1
Ids(rows) == {r.id : r \in rows}
Result(rows, outcome) == Ids({r \in rows : r.result = outcome})

\* Exercise non-mutating and refused calls against the initial state.
Check(kind, who, op, id, result) ==
    LET q == M!Request("check", op, id, 0)
        step == M!Apply(Initial, Routes, kind, who, q, 0, 1)
    IN step.state = Initial /\ Result(step.replies, result) = {"check"}
ASSUME /\ Check("canister", "vault", "canister_status", "vault", "ok")
       /\ Check("canister", "anon", "canister_status", "vault", "denied")
       /\ Check("ingress", "desk", "deposit_cycles", "vault", "ingressDenied")
       /\ ~M!RoutesTo(Initial, Routes, M!Request("check", "stop_canister", "other", 0))
       /\ LET missing == [id \in {"other"} |-> "north"]
              q == M!Request("check", "stop_canister", "vault", 0)
              step == M!Apply(Initial, missing, "canister", "desk", q, 0, 1)
          IN step.state = Initial /\ Result(step.replies, "unrouted") = {"check"}
       /\ M!CanRead([Initial EXCEPT !.policy.public = TRUE], "anon")

\* Test each input to the drain guard independently. The reachable
\* example below closes its one context and callback together.
ASSUME LET q == M!Request("check", "stop_canister", "vault", 0)
           s == M!Apply(Initial, Routes, "canister", "desk", q, 0, 1).state
       IN /\ M!EndRound(s, {"context"}, {}, 0).state = s
          /\ M!EndRound(s, {}, {"callback"}, 0).state = s

Init ==
    /\ target = Initial /\ now = 0 /\ busy = TRUE
    /\ sent = {} /\ replies = {} /\ resolved = TRUE /\ won = FALSE

\* A single withdrawal callback is outstanding. Each management
\* operation is issued at most once. Replies are append-only evidence
\* of decisions at the service, independent of later caller execution.
Issue(k) ==
    /\ k \notin sent
    /\ (k = "resume" => target.phase # "running")
    /\ (k = "fund" => target.phase = "stopped")
    /\ LET q == M!Request(k, Method(k), "vault", Amount(k))
           actor == IF Fault = "ViewerControls" /\ k = "probe" THEN "desk" ELSE Actor(k)
           kind == IF k = "second" THEN "ingress" ELSE "canister"
           step == M!Apply(target, Routes, kind, actor, q, now, 1)
           rs == CASE Fault = "CancelAsSuccess" /\ k = "resume" ->
                          {[r EXCEPT !.result = "ok"] : r \in step.replies}
                   [] Fault = "RefundDeposit" /\ k = "fund" ->
                          {[r EXCEPT !.refund = Amount(k)] : r \in step.replies}
                   [] OTHER -> step.replies
       IN /\ target' = IF Fault = "ImmediateStop" /\ k \in Stops
                       THEN [step.state EXCEPT !.phase = "stopped"] ELSE step.state
          /\ replies' = replies \cup rs
          /\ resolved' = CASE k = "resume" ->
                                /\ Result(rs, "cancelled") = Ids(target.pending)
                                /\ Result(rs, "ok") = {k} /\ target'.phase = "running"
                           [] k \in Stops ->
                                IF target.phase = "stopped"
                                THEN Result(rs, "ok") = {k} /\ target' = target
                                ELSE rs = {} /\ target'.phase = "stopping"
                           [] k = "view" -> \E r \in rs : r.result = "ok" /\ r.status = target.phase
                           [] OTHER -> TRUE
    /\ sent' = sent \cup {k}
    /\ UNCHANGED <<now, busy, won>>

\* Each tick ends one round. The callback either remains outstanding
\* or finishes and closes its context. One tick is the stop timeout.
Round(retire) ==
    /\ retire => busy
    /\ busy' = (busy /\ ~retire)
    /\ LET due == {w \in target.pending : w.deadline <= now}
           work == busy' \/ (Fault = "ExpiryFirst" /\ retire /\ due # {})
           step == M!EndRound(target, IF work THEN {"withdrawal"} ELSE {},
                             IF work THEN {"callback"} ELSE {}, now)
           done == target.phase = "stopping" /\ ~busy'
       IN /\ target' = IF Fault = "TimeoutRestarts" /\ busy' /\ due # {}
                       THEN [step.state EXCEPT !.phase = "running"] ELSE step.state
          /\ replies' = replies \cup step.replies
          /\ resolved' = /\ target'.phase = (IF done THEN "stopped" ELSE target.phase)
                         /\ Result(step.replies, "timeout") = (IF done THEN {} ELSE Ids(due))
                         /\ Result(step.replies, "ok") = (IF done THEN Ids(target.pending) ELSE {})
          /\ won' = (retire /\ due # {} /\ done)
    /\ now' = now + 1
    /\ UNCHANGED sent

Next ==
    \/ /\ now < 3
       /\ (\/ \E k \in Calls : Issue(k)
           \/ \E retire \in BOOLEAN : Round(retire))
    \/ /\ now = 3 /\ UNCHANGED vars

Drained == target.phase = "stopped" => ~busy
Authority == "probe" \in sent => "probe" \in Result(replies, "denied")
Resolution == resolved
Settlement ==
    /\ Ids(target.pending) \cup Ids(replies) = sent
    /\ Cardinality(target.pending) + Cardinality(replies) = Cardinality(sent)
    /\ (target.phase # "stopping" => target.pending = {})
    /\ target.balance = 10 + (IF "fund" \in sent THEN 5 ELSE 0)
    /\ \A r \in replies \cup target.pending :
         /\ r.sender = Actor(r.id)
         /\ r.refund = (IF r.id = "fund" THEN 0 ELSE Amount(r.id))

NeverCancelledBoth == ~(Stops \subseteq Result(replies, "cancelled"))
NeverSplit == ~("first" \in Result(replies, "timeout") /\ "second" \in Ids(target.pending))
NeverReadyWins == ~won
NeverStoppedLater == ~(target.phase = "stopped" /\ sent = {"first"} /\ "first" \in Result(replies, "timeout"))
NeverStale == ~(target.phase = "running" /\ \E r \in replies : r.status = "stopped")
NeverFunded == ~(target.phase = "stopped" /\ target.balance = 15 /\ "probe" \in Result(replies, "denied"))
============================================================================
