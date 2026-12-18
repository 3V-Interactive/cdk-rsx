--------------------------- MODULE ReactorFrame ---------------------------
\* One immutable frame in one stream. Each retransmission carries the same
\* sequence and body. A receive commits an inbox entry before app dispatch.
Sender == [pending |-> TRUE, charged |-> FALSE]
Receiver == [stored |-> FALSE, queued |-> FALSE, firstLate |-> FALSE]
Reserve(s) == [s EXCEPT !.charged = TRUE]
Release(s) == [s EXCEPT !.charged = FALSE]
Ack(s) == [Release(s) EXCEPT !.pending = FALSE]
Receive(r, late, forgetPrefix) ==
    [r EXCEPT !.stored = TRUE, !.queued = @ \/ ~r.stored \/ forgetPrefix,
              !.firstLate = @ \/ (~r.stored /\ late)]
Dispatch(r) == [r EXCEPT !.queued = FALSE]
=============================================================================
