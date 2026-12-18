---- MODULE Settlement ----
EXTENDS WorkflowOperations

\* Check the actual evidence, peer row and business effect independently
\* of the admission helper used by SettlementOps.
Held == owner.settlement.kind = "Open"
Authorized ==
    /\ owner.outcome # ""
    /\ owner.evidence.source = owner.saved.peer
    /\ owner.evidence.answer.request = owner.saved
    /\ owner.evidence.answer.kind = IF owner.outcome = "Resolve" THEN "Applied" ELSE "Fenced"
ExactSettlement ==
    /\ owner.effects <= 1
    /\ IF Authorized
       THEN /\ owner.evidence.answer = owner.settlement
            /\ owner.settlement = owner.row
            /\ owner.effects = IF owner.outcome = "Resolve" THEN 1 ELSE 0
       ELSE Held

NeverCharged == ~(owner.settlement.kind = "Applied" /\ Phase(1) = "Succeeded")
NeverFenced == ~(owner.settlement.kind = "Fenced" /\ ~owner.pending)
NeverLate == ~(owner.outcome = "ResolvedRefuse" /\ owner.evidence.answer.kind = "Unseen"
               /\ Held /\ owner.effects = 1)
NeverUntrusted == ~(owner.outcome = "Resolve" /\ owner.evidence.source = "other"
                    /\ Phase(1) = "Succeeded" /\ Held)
====
