---------------------------- MODULE ICCycles ----------------------------
EXTENDS Naturals
LOCAL IC == INSTANCE ICRules

\* One committed outbound call. Track only its attachment. Execution,
\* transmission fees and later spending by either canister are separate.
Start(amount) ==
    [attached |-> amount, available |-> amount, accepted |-> 0,
     closed |-> FALSE, response |-> "pending", inReply |-> 0,
     refunded |-> 0, unconfirmed |-> 0]

\* Apply repeatedly to a tentative copy within a message. The fixture
\* has room for every incoming credit. Use the actual moved amount when
\* comparing a canister with a more restrictive admission policy.
Accept(c, limit) ==
    LET moved == IF limit < c.available THEN limit ELSE c.available
    IN [c EXCEPT !.available = @ - moved, !.accepted = @ + moved]

\* Only the current message's acceptance can roll back. A call context
\* can outlive it. Set terminal on final reply, explicit reject or final
\* failure with no outstanding work. A staged reply followed by a trap
\* never counts as a successful return.
EndTurn(before, tentative, returned, fits, terminal) ==
    LET kept == IC!Commit(before, tentative, returned, fits)
    IN IF before.closed THEN before ELSE IF ~terminal THEN kept
       ELSE [kept EXCEPT !.closed = TRUE, !.available = 0,
               !.inReply = IF kept.response = "pending" THEN kept.available ELSE 0,
               !.unconfirmed = IF kept.response = "unknown" THEN kept.available ELSE 0]

\* Apply once, before running any caller callback. This is system credit,
\* outside the caller's tentative application writes.
Deliver(c) ==
    IF c.closed /\ c.response = "pending"
    THEN [c EXCEPT !.response = "delivered", !.refunded = c.inReply, !.inReply = 0]
    ELSE c

\* Only for an eligible bounded-wait SYS_UNKNOWN. No refund can be
\* inferred from that callback. The peer may still accept later.
\* Unconfirmed amounts may be lost or routed separately. Do not spend
\* them on the strength of the callback.
Unknown(c) ==
    IF c.response = "pending"
    THEN [c EXCEPT !.response = "unknown", !.unconfirmed = c.inReply, !.inReply = 0]
    ELSE c

Accounting(c) ==
    /\ c.attached \in Nat /\ c.available \in Nat /\ c.accepted \in Nat
    /\ c.inReply \in Nat /\ c.refunded \in Nat /\ c.unconfirmed \in Nat
    /\ c.attached = c.available + c.accepted + c.inReply + c.refunded + c.unconfirmed
    /\ (c.closed => c.available = 0)
    /\ (~c.closed => c.inReply + c.refunded + c.unconfirmed = 0)
    /\ (c.response = "delivered" => c.closed /\ c.refunded + c.accepted = c.attached)
    /\ (c.response # "delivered" => c.refunded = 0)
    /\ (c.response # "pending" => c.inReply = 0)
    /\ (c.response # "unknown" => c.unconfirmed = 0)
=========================================================================
