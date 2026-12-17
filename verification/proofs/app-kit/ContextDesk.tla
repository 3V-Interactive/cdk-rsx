--------------------------- MODULE ContextDesk -----------------------------
EXTENDS Naturals, Sequences, FiniteSets
C == INSTANCE ICContext
IC == INSTANCE ICRules
Cy == INSTANCE ICCycles
CONSTANT Fault
VARIABLES context, app, history, seen
vars == <<context, app, history, seen>>

\* One guaranteed call attaches six units. A desk accepts one, starts
\* two calls and returns without answering. Callback 1 may start a third.
Init ==
    /\ context = C!Enter(6, {1, 2}, "none", 1, TRUE, TRUE)
    /\ app = [writes |-> {}, cleanups |-> {}]
    /\ history = <<>> /\ seen = "none"

Modes == {"reply", "reject", "silent", "replyTrap", "cleanupTrap", "spawn", "spawnTrap"}
Handle(id, mode) ==
    /\ id \in context.pending
    /\ mode \in {"spawn", "spawnTrap"} => id = 1
    /\ LET issued == IF mode \in {"spawn", "spawnTrap"} THEN {3} ELSE {}
           answer == CASE mode \in {"reply", "replyTrap"} -> "reply"
                       [] mode = "reject" -> "reject"
                       [] OTHER -> "none"
           returned == mode \notin {"replyTrap", "cleanupTrap", "spawnTrap"}
           ok == C!Commits(context, answer, returned, TRUE)
           result == C!Callback(context, id, issued, answer, 1, returned, TRUE)
           staged == [app EXCEPT !.writes = @ \cup {id}]
           clean(old) == [old EXCEPT !.cleanups = @ \cup {id}]
       IN /\ context' = CASE Fault = "EarlyFailure" /\ ~ok /\ result.answer = "pending" ->
                                 [result EXCEPT !.answer = "failure"]
                            [] Fault = "CancelSiblings" /\ result.answer # "pending" ->
                                 [result EXCEPT !.pending = {}]
                            [] Fault = "ReplaceAnswer" /\ context.answer # "pending" /\ answer # "none" ->
                                 [result EXCEPT !.answer = answer]
                            [] Fault = "KeepSend" /\ mode = "spawnTrap" ->
                                 [result EXCEPT !.pending = @ \cup {3}]
                            [] Fault = "RefundAgain" /\ seen # "none" ->
                                 [result EXCEPT !.cycles.refunded = @ + context.cycles.refunded]
                            [] OTHER -> result
          /\ app' = IC!HandleResponse(IF Fault = "KeepWrite" THEN staged ELSE app,
                                      staged, clean, TRUE, ok, mode # "cleanupTrap")
    /\ history' = Append(history, [id |-> id, mode |-> mode, afterDelivery |-> seen # "none"])
    /\ UNCHANGED seen

Deliver ==
    /\ context.answer # "pending" /\ seen = "none"
    /\ seen' = context.answer
    /\ context' = [context EXCEPT !.cycles = Cy!Deliver(@)]
    /\ UNCHANGED <<app, history>>

Next ==
    \/ \E id \in context.pending, mode \in Modes : Handle(id, mode)
    \/ Deliver
    \/ /\ C!Drained(context) /\ seen # "none" /\ UNCHANGED vars

\* Independent oracle from the requested actions, including each
\* attempted second answer. Only the first successful answer sticks.
Steps == DOMAIN history
Done == {history[i].id : i \in Steps}
Explicit == {i \in Steps : history[i].mode \in {"reply", "reject"}}
First == IF Explicit = {} THEN Len(history) + 1
         ELSE CHOOSE i \in Explicit : \A j \in Explicit : i <= j
Committed == {i \in Steps : i = First \/ history[i].mode \in {"silent", "spawn"}}
Children == IF \E i \in Steps : history[i].mode = "spawn" THEN {1, 2, 3} ELSE {1, 2}
Callbacks == Cardinality(Done) = Len(history) /\ context.pending = Children \ Done
Answer ==
    /\ context.answer = IF Explicit # {} THEN history[First].mode
                        ELSE IF Children # Done THEN "pending"
                        ELSE IF Len(history) \in Committed THEN "noReply" ELSE "failure"
    /\ seen = "none" \/ seen = context.answer
Writes ==
    /\ app.writes = {history[i].id : i \in Committed}
    /\ app.cleanups = {history[i].id : i \in {j \in Steps \ Committed : history[j].mode # "cleanupTrap"}}
Settlement ==
    LET c == context.cycles
    IN /\ Cy!Accounting(c) /\ c.attached = 6
       /\ c.accepted = 1 + Cardinality({i \in Committed : i <= First})
       /\ c.closed = (context.answer # "pending")
       /\ c.response = IF seen = "none" THEN "pending" ELSE "delivered"

NeverTrapThenReply == ~(seen = "reply" /\ Len(history) = 2 /\ history[1].mode = "replyTrap")
NeverEarlyReply == ~(seen = "reply" /\ ~C!Drained(context))
NeverLateWrite == ~(seen = "reply" /\ \E i \in Committed : history[i].afterDelivery)
NeverSecondAnswer == ~(seen = "reject" /\ Len(history) = 2 /\ history[2].mode = "reply")
NeverLastFailure == ~(seen = "failure" /\ app.cleanups # {} /\ context.cycles.refunded = 5)
NeverSilentEnd == ~(seen = "noReply" /\ context.cycles.refunded = 3)
NeverThird == ~(seen = "reply" /\ Len(history) = 3 /\ history[3].id = 3 /\ First = 3)
============================================================================
