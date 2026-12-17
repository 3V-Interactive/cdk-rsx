------------------------------ MODULE ICCall ------------------------------
\* One bounded-wait lane for a fixed (sender, receiver) pair. Only one
\* callback may be outstanding. A request can arrive after SYS_UNKNOWN.
Initial == [phase |-> "idle", late |-> FALSE]
Ready(c) == c.phase \in {"idle", "cleaned", "refused"}
Live(c) == c.phase \in {"sent", "received"}
Perform(c, ok) == [c EXCEPT !.phase = IF ok THEN "sent" ELSE "refused"]
\* A retransmission may be sent while an older copy could still arrive.
\* If the new request executes, all older ones must already have executed
\* or been dropped. This says nothing about responses or another lane.
Received(c) == [c EXCEPT !.phase = "received", !.late = FALSE]
Returned(c) == [c EXCEPT !.phase = "idle"]
Unknown(c, mayArrive) ==
    [c EXCEPT !.phase = "idle", !.late = @ \/ mayArrive]
LateArrival(c) == [c EXCEPT !.late = FALSE]

\* No intervening message between callback rollback and its cleanup.
\* The cleanup sees the caller's pre-callback state. Its own trap discards
\* its writes too. Neither transaction can undo the peer's earlier commit.
Trapped(c, cleanupOK) ==
    [c EXCEPT !.phase = IF cleanupOK THEN "cleaned" ELSE "stranded"]
Rollback(before, tentative, cleanup(_), cleanupOK, keepWrites) ==
    LET base == IF keepWrites THEN tentative ELSE before
    IN IF cleanupOK THEN cleanup(base) ELSE before
=============================================================================
