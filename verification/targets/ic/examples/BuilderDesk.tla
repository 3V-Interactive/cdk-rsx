---------------------------- MODULE BuilderDesk ---------------------------
EXTENDS Naturals, Sequences, TLC
B == INSTANCE ICCallBuilder
C == INSTANCE ICContext
CONSTANT Fault
VARIABLES step, b, result, context, reason
vars == <<step, b, result, context, reason>>
Init ==
    /\ step = "start" /\ b \in {B!Start(mode, 7) : mode \in {"U","C","T","Ry","Rt"}}
    /\ reason = "" /\ result = B!Finish(b, TRUE, TRUE) /\ context = C!Enter(0, {}, "none", 0, TRUE, TRUE)

\* Reserve two units and set a bounded wait, clamped to 3 in this fixture.
Prepare ==
    LET raw == B!New(b, "book", 2)
        frame == B!Data(B!Data(raw, <<1>>), <<2>>)
    IN /\ step = "start" /\ step' = "ready"
       /\ b' = B!Cleanup(B!Bound(B!Attach(B!Attach(frame, 1), 1), 8, 3))
       /\ UNCHANGED <<result, context, reason>>

Choose(action) ==
    LET s == CASE action = "replace" -> B!New(b, "archive", 1)
               [] action = "oversize" -> B!Data(b, <<3>>)
               [] action = "cleanup" -> B!Cleanup(b)
               [] action = "twice" -> B!Bound(b, 1, 3)
               [] action = "funds" -> B!Attach(b, 6)
               [] action = "drop" -> b
               [] OTHER -> B!Perform(b, action # "busy", IF action = "poor" THEN 6 ELSE 1)
    IN /\ step = "ready" /\ step' = "selected" /\ reason' = action
       /\ b' = IF Fault = "LosePayment" /\ action = "busy" /\ ~s.trapped
               THEN [s EXCEPT !.liquid = 5]
               ELSE IF Fault = "FalseSuccess" /\ action = "busy" /\ ~s.trapped
                    THEN [s EXCEPT !.last = "0"] ELSE s
       /\ UNCHANGED <<result, context>>

\* Three second-call outcomes after a successful perform. A failure to
\* enqueue this one leaves the first one intact. An invalid API call
\* instead traps the whole turn, including the first perform.
Again(action) ==
    LET fresh == B!Data(B!New(b, "archive", 1), <<3>>)
        paid == B!Attach(fresh, 2)
        s == IF action = "closed" THEN B!Data(b, <<4>>)
             ELSE B!Perform(paid, action = "both", 1)
    IN /\ step = "selected" /\ reason = "send" /\ ~b.trapped
       /\ reason' = action /\ step' = "second"
       /\ b' = IF Fault = "CancelFirst" /\ action = "one"
               THEN B!Start(s.mode, s.initial) ELSE s
       /\ UNCHANGED <<context, result>>

End(how) ==
    LET out == B!Finish(b, how # "trap" \/ Fault = "Eager", how # "budget")
        ids == IF Fault = "Ghost" /\ b.last = "2" THEN {9} ELSE DOMAIN out.sent
    IN /\ step \in {"selected","second"} /\ step' = "done"
       /\ result' = IF Fault = "ForgetTimeout" /\ out.sent # <<>>
                    THEN [out EXCEPT !.sent[1].timeout = 8] ELSE out
       \* Independent projection of registrations for a parent update.
       /\ context' = C!Enter(0, ids, "none", 0, out.committed, TRUE)
       /\ reason' = IF how = "return" THEN reason ELSE how
       /\ UNCHANGED b

Next == Prepare
        \/ (\E a \in {"replace","oversize","cleanup","twice","funds","drop","busy","poor","send"} : Choose(a))
        \/ (\E a \in {"one","both","closed"} : Again(a))
        \/ (\E how \in {"trap","budget","return"} : End(how))
        \/ (step = "done" /\ UNCHANGED vars)

\* Independent ledger for the two possible fixed transfers and prepayments.
Budget == step = "done" =>
    /\ result.liquid + 3 * Len(result.sent) = 7 /\ result.held = Len(result.sent)
OnlyCommitted == step = "done" =>
    LET normal == b.mode # "C" /\ reason \in {"replace","drop","busy","poor","send","one","both"}
    IN /\ result.committed = normal
       /\ Len(result.sent) = IF ~normal THEN 0 ELSE IF reason = "both" THEN 2
                             ELSE IF reason \in {"one","send"} THEN 1 ELSE 0
ExactFrame == step = "done" /\ result.sent # <<>> =>
    /\ LET first == result.sent[1]
       IN /\ first.target = "book" /\ first.bytes = <<1,2>> /\ first.amount = 2
          /\ first.cleanup /\ first.bounded /\ first.timeout = 3
    /\ Len(result.sent) = 2 =>
        LET second == result.sent[2]
        IN /\ second.target = "archive" /\ second.bytes = <<3>> /\ second.amount = 2
           /\ ~second.cleanup /\ ~second.bounded
NoGhost == step = "done" /\ b.mode = "U" => context.pending = DOMAIN result.sent
ReturnCode == step \in {"selected","second"} /\ ~b.trapped =>
    /\ (reason \in {"busy","poor","one"} => b.last = "2")
    /\ (reason \in {"send","both"} => b.last = "0")
NeverSecond == ~(step = "done" /\ reason = "both" /\ context.pending = {1,2} /\ b.mode = "U")
NeverBusy == ~(step = "done" /\ reason = "one" /\ b.last = "2" /\ context.pending = {1} /\ b.mode = "U")
NeverFunds == ~(step = "done" /\ reason = "poor" /\ b.last = "2" /\ result.liquid = 7)
NeverReplaced == ~(step = "done" /\ reason = "replace" /\ b.draft.target = "archive" /\ result.liquid = 7)
NeverUnused == ~(step = "done" /\ reason = "drop" /\ b.liquid = 5 /\ result.liquid = 7)
NeverDuplicate == ~(step = "done" /\ reason = "twice" /\ b.mode = "T" /\ b.trapped)
NeverRewind == ~(step = "done" /\ reason = "closed" /\ b.sent # <<>> /\ result.sent = <<>>)
NeverForbidden == ~(step = "ready" /\ b.mode = "C" /\ b.trapped)
==========================================================================
