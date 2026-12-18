---------------------------- MODULE ICIngress ----------------------------
EXTENDS Naturals, TLC

\* An honest node filters a regular user update against a local snapshot.
\* Its writes are discarded. Pass the count of attempted accept_message
\* calls. Two attempts trap. A peer call bypasses this filter entirely.
Inspect(origin, installed, hook, accepts, returned) ==
    IF ~Assert(origin \in {"user", "peer"} /\ accepts \in Nat, "Invalid inspection input")
       THEN "invalid"
    ELSE IF origin = "peer" THEN "skipped"
    ELSE IF installed /\ (~hook \/ (returned /\ accepts = 1)) THEN "allowed"
    ELSE "denied"

\* One entry per authenticated ingress request ID. Keep the expiry for
\* the original envelope even when the subnet has no status for the ID.
\* The canister itself sees zero via ic0.msg_deadline().
MsgDeadline == 0
Entry(expiry) ==
    [expiry |-> expiry, status |-> "absent", payload |-> "", finished |-> 0]

\* Induction may never happen even if a node passed the inspection.
\* Call only for otherwise valid submissions. A duplicate leaves the
\* history unchanged, including a terminal entry without response data.
Receive(r, now) ==
    IF r.status = "absent" /\ now <= r.expiry
    THEN [r EXCEPT !.status = "received"] ELSE r

CanStart(r, now) == r.status = "received" /\ now <= r.expiry
Start(r, now) ==
    IF Assert(CanStart(r, now), "Cannot start this ingress")
    THEN [r EXCEPT !.status = "processing"] ELSE r

\* A system rejection is possible before execution. Processing can span
\* multiple messages and a response can be produced after expiry.
Respond(r, now, result, payload) ==
    LET valid == \/ r.status = "received" /\ result = "rejected"
                 \/ r.status = "processing" /\ result \in {"replied", "rejected"}
    IN IF Assert(valid, "Invalid ingress response")
       THEN [r EXCEPT !.status = result, !.payload = payload, !.finished = now]
       ELSE r

\* Memory pressure can erase terminal data even before ingress expiry.
HasResponse(r) == r.status \in {"replied", "rejected"}
Forget(r) ==
    IF Assert(HasResponse(r), "No terminal payload to forget")
    THEN [r EXCEPT !.status = "done", !.payload = ""] ELSE r

\* The abstract cleanup rule permits removing a terminal entry after
\* expiry. For the reviewed replica, additionally check the pruning time
\* from the terminal transition with ttl = MAX_INGRESS_TTL in clock units.
MayPrune(r, now) == (HasResponse(r) \/ r.status = "done") /\ now > r.expiry
ReplicaDue(r, now, ttl) == MayPrune(r, now) /\ now > r.finished + ttl
Prune(r, now) ==
    IF Assert(MayPrune(r, now), "Request ID still required")
    THEN Entry(r.expiry) ELSE r
==========================================================================
