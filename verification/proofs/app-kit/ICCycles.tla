---------------------------- MODULE ICCycles ----------------------------
EXTENDS Naturals, TLC
LOCAL IC == INSTANCE ICRules

\* One committed outbound call. Track only its attachment. Execution,
\* transmission fees and later spending by either canister are separate.
Start(amount) ==
    [attached |-> amount, available |-> amount, accepted |-> 0,
     closed |-> FALSE, response |-> "pending", inReply |-> 0,
     refunded |-> 0, unconfirmed |-> 0, separate |-> 0]

\* Apply repeatedly to a tentative copy within a message. The fixture
\* has room for every incoming credit. Use the actual moved amount when
\* comparing a canister with a more restrictive admission policy.
Accept(c, limit) ==
    LET moved == IF limit < c.available THEN limit ELSE c.available
    IN [c EXCEPT !.available = @ - moved, !.accepted = @ + moved]

\* Only in the same Wasm execution AFTER msg_reply or msg_reject.
\* The spec hides the remainder immediately. The reviewed replica
\* drains it when the turn ends. Explore both if an app relies on it.
\* Keep the hidden remainder for settlement or rollback in EndTurn.
AfterResponse(c, limit, profile) ==
    LET visible == CASE profile = "Spec" -> 0
                     [] profile = "Replica" -> c.available
    IN [visible |-> visible, staged |-> Accept(c, IF limit < visible THEN limit ELSE visible)]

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

\* The receiving canister's current minimum applies before selecting an
\* update or replicated query. Pass the original attachment, even when
\* the sender has already stopped waiting. For self-calls and ingress
\* this gate is open. Other resource and lifecycle checks still apply.
MeetsMinimum(origin, sender, target, amount, minimum) ==
    IF Assert(origin \in {"request", "ingress"} /\ amount \in Nat /\ minimum \in Nat /\
              (origin = "ingress" => amount = 0), "Invalid incoming payment")
    THEN origin = "ingress" \/ sender = target \/ amount >= minimum ELSE FALSE

Admit(sender, target, c, minimum) ==
    LET ok == MeetsMinimum("request", sender, target, c.attached, minimum)
    IN IF Assert(~c.closed /\ c.available = c.attached, "Expected an unexecuted request")
       THEN [allowed |-> ok, code |-> IF ok THEN 0 ELSE 5,
             cycles |-> IF ok THEN c ELSE EndTurn(c, c, TRUE, TRUE, TRUE)]
       ELSE FALSE

\* Apply once, before running any caller callback. This is system credit,
\* outside the caller's tentative application writes.
Deliver(c) ==
    IF c.closed /\ c.response = "pending"
    THEN [c EXCEPT !.response = "delivered", !.refunded = c.inReply, !.inReply = 0]
    ELSE c

\* Select an eligible bounded-wait SYS_UNKNOWN. The peer may still
\* accept later. The response carries zero refund even if a separate
\* credit reaches the canister before callback execution.
Unknown(c) ==
    IF c.response = "pending"
    THEN [c EXCEPT !.response = "unknown", !.unconfirmed = c.inReply, !.inReply = 0]
    ELSE c

\* Optional replica behavior. An unused attachment can reach the
\* caller's balance on a late response or via a pooled refund.
\* No callback, request identifier or eventual credit is implied.
SeparateCredit(c) ==
    IF c.closed /\ c.response = "unknown"
    THEN [c EXCEPT !.separate = @ + c.unconfirmed, !.unconfirmed = 0]
    ELSE c

Accounting(c) ==
    /\ c.attached \in Nat /\ c.available \in Nat /\ c.accepted \in Nat
    /\ c.inReply \in Nat /\ c.refunded \in Nat /\ c.unconfirmed \in Nat
    /\ c.separate \in Nat
    /\ c.attached = c.available + c.accepted + c.inReply + c.refunded + c.unconfirmed + c.separate
    /\ (c.closed => c.available = 0)
    /\ (~c.closed => c.inReply + c.refunded + c.unconfirmed + c.separate = 0)
    /\ (c.response = "delivered" => c.closed /\ c.refunded + c.accepted = c.attached)
    /\ (c.response # "delivered" => c.refunded = 0)
    /\ (c.response # "pending" => c.inReply = 0)
    /\ (c.response # "unknown" => c.unconfirmed + c.separate = 0)
=========================================================================
