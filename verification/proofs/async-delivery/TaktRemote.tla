---------------------------- MODULE TaktRemote ----------------------------
EXTENDS Naturals
\* One already admitted Reconcile task. A transport ACK is not a result.
Calling == [phase |-> "calling", attempts |-> 1, awaiting |-> TRUE, uncertain |-> FALSE,
            resolved |-> FALSE]
\* The logical deadline leaves the external address live for a late reply.
Deadline(t) == [t EXCEPT !.phase = "blocked", !.uncertain = TRUE]
Reply(t, decoded, forgetUnknown) ==
    [t EXCEPT !.phase = IF decoded THEN "done" ELSE "blocked",
              !.awaiting = FALSE, !.uncertain = ~decoded /\ ~forgetUnknown]
Resolve(t) == [t EXCEPT !.phase = "done", !.uncertain = FALSE, !.resolved = TRUE]
CanRetry(t) == t.phase = "blocked" /\ ~t.awaiting /\ ~t.uncertain
Retry(t) == [Calling EXCEPT !.attempts = t.attempts + 1]
=============================================================================
