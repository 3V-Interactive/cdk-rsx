--------------------------- MODULE CertifiedDesk ---------------------------
EXTENDS Naturals, Sequences, TLC
C == INSTANCE ICCertification
CONSTANT Fault
VARIABLES outcome, published, checks, passes, released
vars == <<outcome, published, checks, passes, released>>

\* Alice bought a pass for event 7, season 2. A rejected update can
\* conceal a committed charge. The provider may publish its new receipts
\* later. Until then a fresh certificate authenticates last season's pass.
Target == 10
Request == "submitted-id"
Paid == outcome \in {"charged", "chargedThenRejected"}
Receipt == "paid:alice:7:2"
Path == <<"orders", "alice", "7">>
Init ==
    /\ outcome \in {"charged", "chargedThenRejected", "refused", "rejected"}
    /\ published = FALSE /\ checks = <<>> /\ passes = 0 /\ released = FALSE
Publish ==
    /\ Paid /\ ~published /\ published' = TRUE
    /\ UNCHANGED <<outcome, checks, passes, released>>

Policy == C!Policy("root", 10, 2, 8, 0)
Delegation == C!Delegate("root", TRUE, C!Found(2), C!Found("key"), {<<5,10>>, <<15,20>>})
Polls == {"poll", "otherRequest", "hiddenReply", "done", "absent", "pruned", "error"}
Queries == {"query", "foreign", "mixed", "otherOrder", "hiddenData",
            "outOfScope", "nested", "badKey", "badSignature", "expiredDelegation",
            "noTime", "stale", "future", "closed"}

\* An unrelated root or delegation must fail even if the signer is
\* otherwise valid. The target lies exactly on a closed range boundary.
ASSUME LET tree == <<"time">> :> C!Found(10)
           c == C!Certificate("key", TRUE, Delegation, tree)
       IN /\ C!Authorized(c, Policy, Target)
          /\ ~C!Authorized(c, Policy, 11)
          /\ ~C!Authorized([c EXCEPT !.delegation.verified = FALSE], Policy, Target)
          /\ ~C!Authorized([c EXCEPT !.delegation.issuer = "other"], Policy, Target)
          /\ ~C!Authorized([c EXCEPT !.delegation = C!Direct], Policy, Target)

ASSUME \A status \in {"received", "processing", "replied", "rejected", "done"} :
           LET tree == (<<"time">> :> C!Found(10)) @@
                       (<<"request_status", Request, "status">> :> C!Found(status))
               c == C!Certificate("root", TRUE, C!Direct, tree)
           IN /\ C!Status(c, Policy, Target, Request) = status
              /\ ~C!Reply(c, Policy, Target, Request, Receipt)

\* Each poll models one snapshot after submission. A pruned proof can
\* hide the status or just the body. An absent status models forgetting
\* after ingress expiry. The pass has its own, later deadline.
Poll(k) ==
    LET id == IF k = "otherRequest" THEN "other-id" ELSE Request
        s == CASE k = "done" -> C!Found("done")
               [] k = "absent" -> C!Absent
               [] k = "pruned" -> C!Unknown
               [] k = "error" -> C!Error
               [] k = "otherRequest" \/ outcome \in {"charged", "refused"} -> C!Found("replied")
               [] OTHER -> C!Found("rejected")
        body == IF k = "hiddenReply" THEN C!Unknown
                ELSE IF k = "otherRequest" \/ outcome = "charged" THEN C!Found(Receipt)
                ELSE C!Found("refusal")
        tree == (<<"time">> :> C!Found(8)) @@ (<<"request_status", id, "status">> :> s)
        c == C!Certificate("root", TRUE, C!Direct, IF s = C!Found("replied")
                  THEN tree @@ (<<"request_status", id, "reply">> :> body) ELSE tree)
        useId == IF Fault = "AnyRequest" THEN id ELSE Request
        status == C!Status(c, Policy, Target, useId)
        ok == C!Reply(c, Policy, Target, useId, Receipt)
              \/ (Fault = "StatusOnly" /\ status = "replied")
    IN [status |-> IF Fault = "UnknownAbsent" /\ status = "unknown" THEN "absent" ELSE status,
        accepted |-> ok]

\* Signatures and digests are symbolic. Cases vary one observation at
\* a time, including a witness for an unrelated digest or path.
Query(k) ==
    LET owner == IF k = "foreign" THEN 9 ELSE Target
        path == IF k = "otherOrder" THEN <<"orders", "bob", "7">> ELSE Path
        time == CASE k = "noTime" -> C!Unknown
                  [] k = "stale" -> C!Found(7)
                  [] k = "future" -> C!Found(11)
                  [] k = "closed" -> C!Found(12)
                  [] Len(checks) = 1 -> C!Found(10)
                  [] OTHER -> C!Found(8)
        d == CASE k = "nested" -> [Delegation EXCEPT !.depth = 2]
               [] k = "outOfScope" -> [Delegation EXCEPT !.ranges = {<<5,9>>, <<15,20>>}]
               [] k = "badKey" -> [Delegation EXCEPT !.key = C!Found("other")]
               [] k = "expiredDelegation" -> [Delegation EXCEPT !.time = C!Found(1)]
               [] k = "closed" -> [Delegation EXCEPT !.time = C!Found(4)]
               [] OTHER -> Delegation
        digest == IF k = "otherOrder" THEN "other-path" ELSE IF published THEN "new" ELSE "old"
        tree == (<<"time">> :> time) @@ (<<"canister", owner, "certified_data">> :> C!Found(digest))
        c == C!Certificate("key", k # "badSignature", d, tree)
        leaf == IF published THEN Receipt ELSE "paid:alice:7:1"
        witness == C!Witness(IF k = "mixed" THEN "other-root" ELSE digest,
                         path :> (IF k = "hiddenData" THEN C!Unknown ELSE C!Found(leaf)))
        p == CASE k = "closed" -> [Policy EXCEPT !.now = 12]
               [] Fault = "LongAge" -> [Policy EXCEPT !.maxAge = 3]
               [] Fault = "ClockAhead" -> [Policy EXCEPT !.skew = 1]
               [] OTHER -> Policy
        checked == CASE Fault = "AnySubnet" -> [c EXCEPT !.delegation.ranges = Delegation.ranges]
                     [] Fault = "Nested" -> [c EXCEPT !.delegation.depth = 1]
                     [] Fault = "SkipSignature" -> [c EXCEPT !.verified = TRUE]
                     [] OTHER -> c
        evidence == IF Fault = "Splice" THEN [witness EXCEPT !.digest = digest] ELSE witness
        ok == C!Data(checked, p, IF Fault = "AnyCanister" THEN owner ELSE Target, evidence,
                     IF Fault = "AnyOrder" THEN path ELSE Path,
                     IF Fault = "AnySeason" THEN leaf ELSE Receipt)
    IN [status |-> "query", accepted |-> ok /\ (p.now < 12 \/ Fault = "IgnoreDeadline")]

Observe(k) ==
    LET proof == IF k \in Polls THEN Poll(k) ELSE Query(k)
        issue == proof.accepted /\ (passes = 0 \/ Fault = "Replay")
        release == (Fault = "ForgetCharge" /\ proof.status \in {"absent", "done"})
                   \/ (Fault = "UndoReject" /\ proof.status = "rejected")
        event == [kind |-> k, status |-> proof.status, accepted |-> proof.accepted,
                  issued |-> issue, visible |-> published]
    IN /\ checks' = Append(checks, event)
       /\ passes' = IF issue THEN passes + 1 ELSE passes
       /\ released' = (released \/ release)
       /\ UNCHANGED <<outcome, published>>

\* Allow recovery or replay through a subsequent query, including
\* after a pass was issued from a different transport.
Next ==
    \/ Publish
    \/ /\ checks = <<>> /\ \E k \in Polls \cup Queries : Observe(k)
    \/ /\ Len(checks) = 1 /\ checks[1].kind # "closed" /\ Observe("query")
    \/ /\ Len(checks) = 2 \/ (Len(checks) = 1 /\ checks[1].kind = "closed")
       /\ UNCHANGED vars

Evidence ==
    \A i \in DOMAIN checks :
        LET e == checks[i]
        IN e.accepted = ((e.kind = "poll" /\ outcome = "charged") \/ (e.kind = "query" /\ e.visible))
Uncertain == (Paid => ~released) /\
    \A i \in DOMAIN checks : checks[i].kind = "pruned" => checks[i].status = "unknown"
Once == passes <= 1

NeverPoll == ~(Len(checks) = 1 /\ checks[1].kind = "poll" /\ passes = 1)
NeverDeferred == ~(Len(checks) = 2 /\ checks[1].kind = "query" /\ ~checks[1].visible /\ checks[2].issued)
NeverReconciled == ~(Len(checks) = 2 /\ checks[1].status = "rejected" /\ checks[2].issued)
NeverDone == ~(Len(checks) = 2 /\ checks[1].status = "done" /\ checks[2].issued)
NeverAbsent == ~(Len(checks) = 2 /\ checks[1].status = "absent" /\ checks[2].issued)
NeverPruned == ~(Len(checks) = 1 /\ checks[1].kind = "hiddenReply" /\ checks[1].status = "replied")
NeverReplay == ~(Len(checks) = 2 /\ checks[1].kind = "poll" /\ checks[1].issued
                 /\ checks[2].accepted /\ ~checks[2].issued)
NeverClosed == ~(Len(checks) = 1 /\ checks[1].kind = "closed" /\ checks[1].visible /\ passes = 0)
============================================================================
