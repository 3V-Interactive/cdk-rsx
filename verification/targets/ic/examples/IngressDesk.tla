--------------------------- MODULE IngressDesk ---------------------------
EXTENDS Naturals, TLC
I == INSTANCE ICIngress
C == INSTANCE ICCertification
CONSTANT Fault
VARIABLES now, active, req, desk
vars == <<now, active, req, desk>>

\* An editor asks to publish a document. The signed envelope expires at
\* tick 1. The application allows publishing only before tick 3. The
\* editor may lose authority while an external review is in progress.
Init ==
    /\ now = 0 /\ active = TRUE /\ req = I!Entry(1)
    /\ desk = [phase |-> "new", path |-> "", stale |-> FALSE, started |-> 0,
               authorized |-> FALSE, entered |-> FALSE, published |-> FALSE,
               outcome |-> "", at |-> 0, replay |-> FALSE,
               observed |-> "", decision |-> ""]

\* The node's hook can still see the original role after revocation.
\* "bare" has no hook. "peer" is an unauthorized canister invoking the
\* same update. Only the honest node path performs ingress inspection.
Submit(path) ==
    LET origin == IF path = "peer" THEN "peer" ELSE "user"
        accepts == CASE path = "twice" -> 2 [] path \in {"hook", "trap"} -> 1 [] OTHER -> 0
        gate == I!Inspect(origin, path # "empty", path # "bare", accepts, path # "trap")
        allowed == gate = "allowed" \/ (Fault = "DoubleAccept" /\ path = "twice")
    IN /\ desk.phase = "new" /\ UNCHANGED <<now, active, req>>
       /\ desk' = [desk EXCEPT !.path = path, !.stale = ~active,
                       !.phase = IF gate = "skipped" THEN "peer"
                                 ELSE IF allowed THEN "submitted" ELSE "filtered",
                       !.entered = gate = "skipped",
                       !.published = gate = "skipped" /\ Fault = "TrustPeer"]

\* Node acknowledgement, induction into subnet state and update
\* execution are separate events. This example starts at time zero.
Induct ==
    /\ desk.phase = "submitted"
    /\ req' = I!Receive(req, now)
    /\ desk' = [desk EXCEPT !.phase = IF req'.status = "received" THEN "queued" ELSE "missed"]
    /\ UNCHANGED <<now, active>>

Begin ==
    LET admit == active \/ (Fault = "TrustHook" /\ desk.path = "hook")
        started == I!Start(req, IF Fault = "LateStart" THEN 0 ELSE now)
    IN /\ desk.phase = "queued" /\ (I!CanStart(req, now) \/ Fault = "LateStart")
       /\ req' = IF admit THEN started ELSE I!Respond(started, now, "replied", "declined")
       /\ desk' = [desk EXCEPT !.phase = IF admit THEN "waiting" ELSE "declined",
                       !.started = now, !.entered = TRUE, !.authorized = active]
       /\ UNCHANGED <<now, active>>

RejectQueued ==
    /\ desk.phase = "queued"
    /\ req' = I!Respond(req, now, "rejected", "system")
    /\ desk' = [desk EXCEPT !.phase = "rejected"]
    /\ UNCHANGED <<now, active>>

\* A normal return with msg_reject still commits the publication. A
\* trapped callback discards it. Both can yield a rejected status.
Review(outcome) ==
    LET valid == (active \/ Fault = "TrustEarlierRole")
                  /\ (now < 3 \/ (Fault = "TrustDeadline" /\ I!MsgDeadline = 0))
        publish == valid /\ outcome # "trap"
        status == IF outcome = "reply" THEN "replied" ELSE "rejected"
        payload == IF outcome # "reply" THEN "failed"
                   ELSE IF publish THEN "published" ELSE "declined"
    IN /\ desk.phase = "waiting"
       /\ req' = I!Respond(req, now, status, payload)
       /\ desk' = [desk EXCEPT !.phase = "finished", !.published = publish,
                       !.authorized = active, !.at = now, !.outcome = outcome]
       /\ UNCHANGED <<now, active>>

Evict ==
    /\ I!HasResponse(req)
    /\ req' = IF Fault = "ForgetID" THEN I!Entry(req.expiry) ELSE I!Forget(req)
    /\ UNCHANGED <<now, active, desk>>

\* One tick represents the reviewed MAX_INGRESS_TTL. A repeated
\* submission uses exactly the same authenticated request ID.
Prune ==
    /\ I!ReplicaDue(req, now, 1) \/ (Fault = "PruneOnExpiry" /\ I!MayPrune(req, now))
    /\ req' = I!Prune(req, now)
    /\ UNCHANGED <<now, active, desk>>
Repeat ==
    /\ ~desk.replay /\ (req.status = "done" \/ (req.status = "absent" /\ desk.phase = "finished"))
    /\ req' = I!Receive(IF Fault = "ReplayDone" THEN I!Entry(req.expiry) ELSE req, now)
    /\ desk' = [desk EXCEPT !.replay = TRUE]
    /\ UNCHANGED <<now, active>>

\* One fresh direct certificate for canister 7 and request ID "id".
\* Only the authenticated typed refusal proves no publication.
Snapshot ==
    LET status == IF req.status = "absent" THEN C!Absent ELSE C!Found(req.status)
        reply == IF req.status = "replied" THEN C!Found(req.payload) ELSE C!Absent
        tree == (<<"time">> :> C!Found(now)) @@ (<<"request_status","id","status">> :> status)
                @@ (<<"request_status","id","reply">> :> reply)
    IN C!Certificate("root", TRUE, C!Direct, tree)
Observe ==
    LET policy == C!Policy("root", now, 0, 0, 0)
        status == C!Status(Snapshot, policy, 7, "id")
        verdict == CASE C!Reply(Snapshot, policy, 7, "id", "published") -> "confirmed"
                     [] C!Reply(Snapshot, policy, 7, "id", "declined") -> "replace"
                     [] status = "rejected" /\ Fault = "RetryReject" -> "replace"
                     [] status = "done" /\ Fault = "RetryDone" -> "replace"
                     [] status = "absent" /\ now > 1 /\ Fault = "RetryAbsent" -> "replace"
                     [] OTHER -> "uncertain"
    IN /\ desk.decision = "" /\ desk.phase \notin {"new", "peer", "filtered"}
       /\ desk' = [desk EXCEPT !.decision = verdict, !.observed = status]
       /\ UNCHANGED <<now, active, req>>

Next ==
    \/ \E p \in {"hook", "bare", "twice", "silent", "trap", "empty", "peer"} : Submit(p)
    \/ Induct \/ Begin \/ RejectQueued
    \/ \E r \in {"reply", "reject", "trap"} : Review(r)
    \/ Evict \/ Prune \/ Repeat \/ Observe
    \/ /\ active /\ desk.phase \in {"new", "submitted", "queued", "waiting"}
       /\ active' = FALSE /\ UNCHANGED <<now, req, desk>>
    \/ /\ desk.phase \notin {"new", "peer", "filtered"} /\ now < 4
       /\ now' = now + 1 /\ UNCHANGED <<active, req, desk>>
    \/ /\ desk.phase \in {"peer", "filtered", "missed", "rejected", "declined", "finished"}
       /\ UNCHANGED vars

Filter == desk.path \in {"twice", "silent", "trap", "empty"} => desk.phase = "filtered"
Authority ==
    /\ (desk.phase = "waiting" => desk.authorized)
    /\ (desk.published => desk.phase = "finished" /\ desk.authorized)
Window == desk.started <= 1 /\ (desk.published => desk.at < 3)
Retention ==
    /\ (req.status = "received" => desk.phase = "queued")
    /\ (desk.phase \in {"declined", "rejected", "finished"} /\ now <= 1 => req.status # "absent")
    /\ (desk.phase = "finished" /\ now <= desk.at + 1 => req.status # "absent")
    /\ (req.status = "done" => req.payload = "")
Knowledge ==
    /\ (desk.decision = "confirmed" => desk.published)
    /\ (desk.decision = "replace" => ~desk.published)

NeverDouble == ~(desk.path = "twice" /\ desk.phase = "filtered")
NeverPeer == ~(desk.phase = "peer" /\ ~desk.published)
NeverBare == ~(desk.path = "bare" /\ desk.decision = "confirmed")
NeverStale == ~(desk.path = "hook" /\ desk.stale /\ desk.phase = "declined")
NeverExpiredQueue == ~(desk.phase = "rejected" /\ req.finished > 1)
NeverRevoked == ~(desk.phase = "finished" /\ ~desk.authorized /\ desk.decision = "replace")
NeverLate == ~(desk.started = 1 /\ desk.at = 2 /\ desk.decision = "confirmed")
NeverPastCutoff == ~(desk.phase = "finished" /\ desk.authorized /\ desk.at = 3 /\ desk.decision = "replace")
NeverRejectedEffect == ~(desk.published /\ desk.observed = "rejected" /\ desk.decision = "uncertain")
NeverDone == ~(desk.published /\ desk.replay /\ req.status = "done" /\ now = 1)
NeverPruned == ~(desk.published /\ req.status = "absent" /\ desk.observed = "absent" /\ desk.replay)

\* Compare only unretracted, immediate runs against the installed probe.
Trace ==
    LET test == CASE desk.phase = "peer" -> "peer"
                  [] desk.path \in {"silent", "twice", "trap"} -> desk.path
                  [] desk.phase = "finished" /\ desk.path = "hook" /\ I!HasResponse(req) ->
                       IF desk.outcome = "trap" THEN "callbackTrap" ELSE desk.outcome
                  [] OTHER -> ""
    IN IF now = 0 /\ active /\ desk.decision = "" /\ test # ""
       THEN PrintT(<<"INGRESS", test, desk.entered, desk.published>>)
       ELSE TRUE
==========================================================================
