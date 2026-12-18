---------------------------- MODULE CycleCall ----------------------------
EXTENDS Naturals, TLC
C == INSTANCE ICCycles
IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES flow, suspended, first, requested, result, callback, unknown, marker, late, window, saved
vars == <<flow, suspended, first, requested, result, callback, unknown, marker, late, window, saved>>

\* One unit is 10^9 cycles in the PocketIC probe. The caller has already
\* sent the attachment. No other traffic changes this call context.
Init ==
    /\ flow = C!Start(10) /\ suspended = FALSE /\ first = 0
    /\ requested = 0 /\ result = "pending" /\ callback = "pending" /\ unknown = FALSE
    /\ marker = "old" /\ late = FALSE
    /\ window = "before" /\ saved = 0

\* This is a real message boundary with outstanding work, not just
\* polling a future that happens to be immediately ready.
Suspend(n) ==
    /\ ~flow.closed /\ ~suspended
    /\ flow' = C!EndTurn(flow, C!Accept(flow, n), TRUE, TRUE, FALSE)
    /\ first' = n /\ suspended' = TRUE /\ saved' = flow.available
    /\ UNCHANGED <<requested, result, callback, unknown, marker, late, window>>

\* The ordinary path accepts before responding. A normal return with
\* no response or outstanding calls commits, then the system rejects.
\* Two extra profiles probe acceptance after staging a reply or reject.
Finish(mode, n, profile) ==
    /\ ~flow.closed
    /\ LET returns == mode \in {"reply", "reject", "noResponse", "budget"}
           base == IF Fault = "RewindFirst" /\ mode = "trap" THEN C!Start(10) ELSE flow
           attempt == IF profile = "before"
                      THEN [visible |-> flow.available, staged |-> C!Accept(flow, n)]
                      ELSE C!AfterResponse(flow, n, IF Fault = "ForceSpec" THEN "Spec" ELSE profile)
           ok == IF (Fault = "UndoReject" /\ mode = "reject")
                      \/ (Fault = "UndoSilent" /\ mode = "noResponse") THEN FALSE
                 ELSE returns \/ (Fault = "KeepTrap" /\ mode = "replyTrap")
       IN /\ flow' = C!EndTurn(base, attempt.staged, ok, mode # "budget", TRUE)
          /\ saved' = IC!Commit(saved, attempt.visible, ok, mode # "budget")
    /\ late' = (callback # "pending")
    /\ window' = profile
    /\ result' = mode /\ requested' = n
    /\ UNCHANGED <<suspended, first, callback, unknown, marker>>

Clean(old) == IF old = "old" THEN "clean" ELSE "leaked"

\* Selection of SYS_UNKNOWN can precede its callback. A separate
\* credit can occur on either side of that callback or never arrive.
Expire ==
    /\ callback = "pending" /\ ~unknown
    /\ unknown' = TRUE /\ flow' = C!Unknown(flow)
    /\ UNCHANGED <<suspended, first, requested, result, callback, marker, late, window, saved>>

Credit ==
    /\ flow.unconfirmed > 0
    /\ LET next == C!SeparateCredit(flow)
       IN flow' = CASE Fault = "DoubleCredit" -> [next EXCEPT !.unconfirmed = flow.unconfirmed]
                    [] Fault = "AsRefund" -> [next EXCEPT !.separate = 0, !.refunded = next.separate]
                    [] OTHER -> next
    /\ UNCHANGED <<suspended, first, requested, result, callback, unknown, marker, late, window, saved>>

Respond(how) ==
    /\ callback = "pending" /\ (unknown \/ flow.closed)
    /\ LET credit == IF unknown THEN flow ELSE C!Deliver(flow)
           cleaned == how = "cleanup"
       IN /\ flow' = CASE Fault = "LoseCredit" /\ cleaned -> flow
                       [] Fault = "SpendUnknown" /\ unknown ->
                              [credit EXCEPT !.refunded = 10]
                       [] OTHER -> credit
          /\ marker' = IC!HandleResponse(marker, "written", Clean,
                           how # "skipped" /\ ~(unknown /\ Fault = "SkipUnknown"),
                           how = "return", cleaned \/ Fault = "KeepCleanup")
    /\ callback' = how
    /\ UNCHANGED <<suspended, first, requested, result, late, unknown, window, saved>>

Next ==
    \/ \E n \in 0..10 : Suspend(n)
    \/ \E m \in {"reply", "reject", "noResponse", "trap", "replyTrap", "budget"}, n \in 0..11 :
           Finish(m, n, "before")
    \/ /\ ~suspended
       /\ \E m \in {"reply", "reject"}, p \in {"Spec", "Replica"} : Finish(m, 4, p)
    \* No peer executes. A system rejection can refund in full. An
    \* unknown response can also occur before or after a drop.
    \/ /\ ~suspended /\ Finish("undelivered", 0, "before")
    \/ Expire \/ Credit
    \/ \E how \in {"return", "cleanup", "cleanupTrap", "skipped"} : Respond(how)
    \/ /\ flow.closed /\ callback # "pending" /\ UNCHANGED vars

\* Independent oracle for accepted principal. Test acceptance bounds,
\* rejects, traps before and after a turn boundary and out-of-budget.
Acceptance ==
    LET committed == IF result \in {"reply", "reject", "noResponse"} /\ window # "Spec"
                     THEN first + requested ELSE first
    IN /\ flow.accepted = (IF committed > 10 THEN 10 ELSE committed)
       /\ flow.closed = (result # "pending")
       /\ (window # "before" => saved = (IF window = "Spec" THEN 0 ELSE 10))
ResponseCredit ==
    /\ (unknown => flow.response = "unknown" /\ flow.refunded = 0)
    /\ (callback # "pending" /\ ~unknown =>
           flow.response = "delivered" /\ flow.refunded = 10 - flow.accepted)
Application ==
    marker = CASE callback = "return" -> "written"
               [] callback = "cleanup" -> "clean"
               [] OTHER -> "old"
Conservation == C!Accounting(flow)

NeverEarlierCredit == ~(first = 4 /\ result = "trap" /\ requested = 6 /\ flow.refunded = 6)
NeverFullRefund == ~(~suspended /\ result = "replyTrap" /\ requested = 4 /\ flow.refunded = 10)
NeverUnknownCredit == ~(late /\ ~suspended /\ flow.accepted = 4 /\ flow.unconfirmed = 6)
NeverUnknownCleanup == ~(unknown /\ callback = "cleanup" /\ marker = "clean" /\ ~flow.closed)
NeverSystemRefund == ~(result = "undelivered" /\ flow.refunded = 10)
NeverSecondAccept == ~(first = 4 /\ result = "reject" /\ requested = 11 /\ flow.accepted = 10)
NeverCleanupTrap == ~(callback = "cleanupTrap" /\ flow.refunded = 6 /\ marker = "old")
NeverSilent == ~(~suspended /\ result = "noResponse" /\ flow.accepted = 4 /\ flow.refunded = 6)
NeverSpecWindow == ~(window = "Spec" /\ result = "reply" /\ saved = 0 /\ flow.refunded = 10)
NeverReplicaWindow == ~(window = "Replica" /\ result = "reject" /\ saved = 10 /\ flow.refunded = 6)
NeverSeparateBefore == ~(flow.separate = 6 /\ result = "reply" /\ callback = "pending")
NeverSeparateAfter == ~(late /\ flow.separate = 6 /\ result = "reply" /\ callback = "cleanup")

\* Compare only these specific schedules to the installed fixture.
Probe ==
    CASE unknown ->
             IF ~late /\ ~suspended /\ window = "before" /\ callback = "return"
                /\ result = "reply" /\ requested = 4 /\ flow.separate = 6
             THEN "deadline" ELSE ""
      [] window # "before" ->
             IF window = "Replica" /\ callback = "return"
             THEN IF result = "reply" THEN "afterReply" ELSE "afterReject"
             ELSE ""
      [] suspended /\ first = 4 /\ requested = 6 /\ result = "trap"
         /\ callback = "return" -> "laterTrap"
      [] suspended \/ requested \notin {0, 4} -> ""
      [] requested = 0 -> IF result = "trap" /\ callback = "return" THEN "trapBefore" ELSE ""
      [] callback = "return" -> CASE result = "trap" -> "trapAfter"
                                  [] result = "budget" -> ""
                                  [] OTHER -> result
      [] result = "reply" /\ callback = "cleanup" -> "callbackTrap"
      [] result = "reply" /\ callback = "cleanupTrap" -> "cleanupTrap"
      [] OTHER -> ""
Trace ==
    IF ~flow.closed \/ callback = "pending" \/ Probe = "" THEN TRUE
    ELSE PrintT(<<"CYCLES", Probe, flow.attached, flow.accepted, flow.refunded, saved,
                  IF unknown THEN "unknown" ELSE IF result = "replyTrap" THEN "trap" ELSE result,
                  marker = "clean", callback \in {"cleanup", "cleanupTrap"}, suspended>>)
=========================================================================
