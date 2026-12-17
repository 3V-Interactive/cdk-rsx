---------------------------- MODULE ICRandom -----------------------------
EXTENDS Naturals, TLC
LOCAL M == INSTANCE ICManagement

\* Input to a replicated management call. unit means the argument
\* decoded as the Candid argument list (). Assume sufficient resources.
Allowed(kind, to, method, unit) ==
    kind = "canister" /\ to = M!Address /\ method = "raw_rand" /\ unit

\* After a committed send, use a fresh callback per live attempt. The
\* reviewed replica routes ordinary raw_rand to the sender's subnet.
\* The original caller is distinct from the service that responds.
Ticket(canister, subnet, id, deadline, caller, amount) ==
    [binding |-> [originator |-> canister, respondent |-> subnet, id |-> id, deadline |-> deadline],
     caller |-> caller, amount |-> amount]

\* Choose a label for the 32-byte result at service execution. Labels
\* may coincide. They need only preserve the distinctions your app uses.
Answer(t, symbol) ==
    [binding |-> t.binding, kind |-> "reply", value |-> symbol,
     length |-> 32, refund |-> t.amount]

\* Select only when a bounded-wait response can be lost. There is no
\* application sample or callback refund even if a result was produced.
Unknown(t) ==
    IF Assert(t.binding.deadline # 0, "SYS_UNKNOWN requires a bounded wait")
    THEN [binding |-> t.binding, kind |-> "unknown", value |-> 0,
          length |-> 0, refund |-> 0]
    ELSE FALSE

\* A system check, not a check a callback can perform with msg_caller.
\* Only the matching live callback can consume the response. Apply
\* retirement separately from the commit of that callback's writes.
Matches(t, live, msg) == live /\ msg.binding = t.binding
Usable(msg, decoded) == msg.kind = "reply" /\ decoded /\ msg.length = 32
==========================================================================
