---- MODULE SettlementOps ----
EXTENDS Naturals
R == INSTANCE Recovery

\* One admitted Send. The request keeps the same key across attempts.
Request(key) == [key |-> key, peer |-> "vault", amount |-> 7, expires |-> 2]
Proof(src,answer) == [source |-> src, answer |-> answer]
Initial(view) ==
    {[saved |-> R!Open, pending |-> FALSE, row |-> R!Open,
      effects |-> 0, evidence |-> Proof("",R!Open), outcome |-> "", settlement |-> R!Open]}

\* A receiver can commit the charge or atomically fence it. The original
\* delivery may still reach a fenced row. An empty lookup does neither.
Interleave(a,view) ==
    IF ~a.pending THEN {}
    ELSE LET delivery == R!Receive(a.row,a.saved,1,TRUE)
         IN {[a EXCEPT !.row = delivery.row, !.pending = FALSE,
                       !.effects = IF delivery.apply THEN @ + 1 ELSE @],
             [a EXCEPT !.row = R!Fence(@,a.saved)]}

Evidence(a) ==
    {Proof(a.saved.peer,R!Inspect(a.row,a.saved)),
     Proof("other",R!Decision(a.saved,"Applied")),
     Proof(a.saved.peer,R!Decision([a.saved EXCEPT !.amount = 8],"Applied"))}

ResolveHold(a,e,p) ==
    LET decision == R!Resolve(a.settlement,a.saved,p.source,p.answer)
        expected == IF e = "Resolve" THEN "Applied" ELSE "Fenced"
    IN [a EXCEPT !.evidence = p, !.outcome = e,
                 !.settlement = IF decision.kind = expected THEN decision ELSE @]

\* Only the first blocked reconciliation is in scope. Direct callbacks can
\* also emit ResolvedRefuse, so inspect the source lane before settling.
Advance(a,b,c) ==
    IF c.name # "Send" \/ c.kind # "Remote" THEN {a}
    ELSE IF c.event = "Call"
         THEN {[a EXCEPT !.saved = IF @ = R!Open THEN Request(c.key) ELSE @,
                         !.pending = TRUE]}
    ELSE IF c.event \in {"Resolve","ResolvedRefuse"} /\ a.outcome = ""
            /\ b.runs[c.execution].lanes[c.slot].state = "Blocked"
            /\ a.saved # R!Open /\ c.key = a.saved.key
         THEN {ResolveHold(a,c.event,p) : p \in Evidence(a)}
         ELSE {a}
====
