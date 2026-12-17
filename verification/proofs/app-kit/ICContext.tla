---------------------------- MODULE ICContext -----------------------------
EXTENDS Naturals, TLC
LOCAL Cy == INSTANCE ICCycles

\* An incoming inter-canister update. One response can be committed
\* while child calls still have callbacks left to execute. The stored
\* answer describes production, independently of delivery to the caller.
Drained(c) == c.pending = {}

\* Pair with ICRules!HandleResponse for application writes and cleanup.
\* Even a syntactically valid reply or reject traps on a second answer.
Commits(c, answer, returned, fits) ==
    /\ Assert(answer \in {"none", "reply", "reject"}, "Invalid proposed answer")
    /\ returned /\ fits
    /\ (answer = "none" \/ c.answer = "pending")

\* The caller supplies a set of fresh IDs for successful call_perform
\* attempts and an acceptance limit before any reply. Fees, child-call
\* attachments and the caller's own callback are separate.
LOCAL Finish(c, remaining, issued, answer, limit, returned, fits) ==
    LET ok == Commits(c, answer, returned, fits)
        pending == IF ok THEN remaining \cup issued ELSE remaining
        outcome == IF c.answer # "pending" THEN c.answer
                   ELSE IF ok /\ answer # "none" THEN answer
                   ELSE IF pending # {} THEN "pending"
                   ELSE IF ok THEN "noReply" ELSE "failure"
        money == Cy!EndTurn(c.cycles, Cy!Accept(c.cycles, limit), ok, TRUE,
                            outcome # "pending")
    IN IF Assert(limit \in Nat /\ issued \cap c.pending = {},
                 "Expected a natural limit and fresh callback IDs")
       THEN [pending |-> pending, answer |-> outcome, cycles |-> money]
       ELSE c

Enter(attachment, issued, answer, limit, returned, fits) ==
    LET c == [pending |-> {}, answer |-> "pending", cycles |-> Cy!Start(attachment)]
    IN IF Assert(attachment \in Nat, "Invalid attachment")
       THEN Finish(c, {}, issued, answer, limit, returned, fits)
       ELSE c

\* A callback is consumed even if its own transaction fails. An
\* unanswered final failure and a normal return with no answer both
\* cause a system reject. A sibling still pending prevents that reject.
Callback(c, id, issued, answer, limit, returned, fits) ==
    IF Assert(id \in c.pending, "Unknown or already consumed callback")
    THEN Finish(c, c.pending \ {id}, issued, answer, limit, returned, fits)
    ELSE c
============================================================================
