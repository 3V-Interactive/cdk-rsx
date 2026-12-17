---------------------------- MODULE CycleCall ----------------------------
EXTENDS Naturals, TLC
C == INSTANCE ICCycles
IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES flow, suspended, first, requested, result, callback, unknown, marker, late
vars == <<flow, suspended, first, requested, result, callback, unknown, marker, late>>

\* One unit is 10^9 cycles in the PocketIC probe. The caller has already
\* sent the attachment. No other traffic changes this call context.
Init ==
    /\ flow = C!Start(10) /\ suspended = FALSE /\ first = 0
    /\ requested = 0 /\ result = "pending" /\ callback = "pending" /\ unknown = FALSE
    /\ marker = "old" /\ late = FALSE

\* This is a real message boundary with outstanding work, not just
\* polling a future that happens to be immediately ready.
Suspend(n) ==
    /\ ~flow.closed /\ ~suspended
    /\ flow' = C!EndTurn(flow, C!Accept(flow, n), TRUE, TRUE, FALSE)
    /\ first' = n /\ suspended' = TRUE
    /\ UNCHANGED <<requested, result, callback, unknown, marker, late>>

Finish(mode, n) ==
    /\ ~flow.closed
    /\ LET returns == mode \in {"reply", "reject", "budget"}
           base == IF Fault = "RewindFirst" /\ mode = "trap" THEN C!Start(10) ELSE flow
           staged == C!Accept(flow, n)
           ok == IF Fault = "UndoReject" /\ mode = "reject" THEN FALSE
                 ELSE returns \/ (Fault = "KeepTrap" /\ mode = "replyTrap")
       IN flow' = C!EndTurn(base, staged, ok, mode # "budget", TRUE)
    /\ late' = unknown
    /\ result' = mode /\ requested' = n
    /\ UNCHANGED <<suspended, first, callback, unknown, marker>>

Clean(old) == IF old = "old" THEN "clean" ELSE "leaked"

\* The first caller-side response wins. A SYS_UNKNOWN callback may
\* precede the peer's first turn, split the two turns, or follow both.
Respond(expired, how) ==
    /\ callback = "pending" /\ (expired \/ flow.closed)
    /\ LET credit == IF expired THEN C!Unknown(flow) ELSE C!Deliver(flow)
           cleaned == how = "cleanup"
       IN /\ flow' = CASE Fault = "LoseCredit" /\ cleaned -> flow
                       [] Fault = "SpendUnknown" /\ expired ->
                              [credit EXCEPT !.refunded = 10]
                       [] OTHER -> credit
          /\ marker' = IC!HandleResponse(marker, "written", Clean,
                           how # "skipped" /\ ~(expired /\ Fault = "SkipUnknown"),
                           how = "return", cleaned \/ Fault = "KeepCleanup")
    /\ callback' = how /\ unknown' = expired
    /\ UNCHANGED <<suspended, first, requested, result, late>>

Next ==
    \/ \E n \in 0..10 : Suspend(n)
    \/ \E m \in {"reply", "reject", "trap", "replyTrap", "budget"}, n \in 0..11 :
           Finish(m, n)
    \* No peer executes. A system rejection can refund in full. An
    \* unknown response can also occur before or after a drop.
    \/ /\ ~suspended /\ Finish("undelivered", 0)
    \/ \E expired \in BOOLEAN, how \in {"return", "cleanup", "cleanupTrap", "skipped"} :
           Respond(expired, how)
    \/ /\ flow.closed /\ callback # "pending" /\ UNCHANGED vars

\* Independent oracle for accepted principal. Test acceptance bounds,
\* rejects, traps before and after a turn boundary and out-of-budget.
Acceptance ==
    LET committed == IF result \in {"reply", "reject"} THEN first + requested ELSE first
    IN /\ flow.accepted = (IF committed > 10 THEN 10 ELSE committed)
       /\ flow.closed = (result # "pending")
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

\* Compare only these specific schedules to the installed fixture.
Probe ==
    CASE suspended /\ first = 4 /\ requested = 6 /\ result = "trap"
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
    IF ~flow.closed \/ callback = "pending" \/ unknown \/ Probe = "" THEN TRUE
    ELSE PrintT(<<"CYCLES", Probe, flow.attached, flow.accepted, flow.refunded,
                  IF result = "replyTrap" THEN "trap" ELSE result,
                  marker = "clean", callback \in {"cleanup", "cleanupTrap"}, suspended>>)
=========================================================================
