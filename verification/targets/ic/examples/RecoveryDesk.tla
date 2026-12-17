--------------------------- MODULE RecoveryDesk ---------------------------
EXTENDS Naturals
R == INSTANCE Recovery
IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES issuer, desk, pending, seeking, reply, now, sample
vars == <<issuer, desk, pending, seeking, reply, now, sample>>

\* Two prepaid voucher orders compete for two units at the issuer.
\* Each pending copy stands for the original immutable request bytes.
Orders == 1..2
Request(i) == [peer |-> "Issuer", caller |-> "Desk", id |-> i, units |-> i, expires |-> 1]
Issued == issuer[1].effects + 2 * issuer[2].effects
Held(i) == desk[i].proof = R!Open
Init ==
    /\ issuer = [i \in Orders |-> [row |-> R!Open, effects |-> 0, late |-> FALSE]]
    /\ desk = [i \in Orders |-> [proof |-> R!Open, source |-> "", paid |-> 0, refund |-> 0]]
    /\ pending = <<2, 1>> /\ seeking = {} /\ reply = [i \in Orders |-> R!Open]
    /\ now = 0 /\ sample = "none"

\* Peer turns. A full single reply slot drops the newer response.
\* sample records a trace event and never enables a protocol action.
Deliver(i) ==
    /\ pending[i] > 0
    /\ LET req == Request(i)
           old == issuer[i].row
           space == Issued + req.units <= 2
           forget == (Fault = "IgnoreFence" /\ old.kind = "Fenced")
                  \/ (Fault = "IgnoreReceipt" /\ old.kind = "Applied")
           result == R!Receive(IF forget THEN R!Open ELSE old, req,
                               IF Fault = "SkipExpiry" THEN 0 ELSE now,
                               space \/ Fault = "Overbook")
       IN /\ issuer' = [issuer EXCEPT ![i].row = result.row,
                                     ![i].effects = IF result.apply THEN @ + 1 ELSE @,
                                     ![i].late = @ \/ (result.apply /\ now >= req.expires)]
          /\ reply' = [reply EXCEPT ![i] = IF @ = R!Open THEN R!Inspect(result.row, req) ELSE @]
          /\ sample' = CASE desk[i].refund > 0 /\ now < req.expires /\ space -> "afterRefund"
                         [] old.kind = "Applied" -> "duplicate"
                         [] old # R!Open -> sample
                         [] now >= req.expires -> "expired"
                         [] ~space -> "contended"
                         [] OTHER -> sample
    /\ pending' = [pending EXCEPT ![i] = @ - 1]
    /\ UNCHANGED <<desk, seeking, now>>

\* A standing recovery request can be served repeatedly after a lost
\* response. An ordinary lookup may also race an in-flight delivery.
Lookup(i) ==
    /\ i \in seeking /\ reply[i] = R!Open /\ issuer[i].row = R!Open
    /\ reply' = [reply EXCEPT ![i] = R!Inspect(issuer[i].row, Request(i))]
    /\ UNCHANGED <<issuer, desk, pending, seeking, now, sample>>

Seal(i) ==
    /\ i \in seeking /\ reply[i] = R!Open
    /\ LET row == R!Fence(issuer[i].row, Request(i))
       IN /\ issuer' = [issuer EXCEPT ![i].row = row]
          /\ reply' = [reply EXCEPT ![i] = R!Inspect(row, Request(i))]
    /\ UNCHANGED <<desk, pending, seeking, now, sample>>

\* The desk can start recovery without cancelling any outstanding copy.
Timeout(i) ==
    /\ Held(i) /\ i \notin seeking
    /\ seeking' = seeking \cup {i}
    /\ UNCHANGED <<issuer, desk, pending, reply, now, sample>>

Lose(i) ==
    /\ reply[i] # R!Open
    /\ sample' = IF reply[i].kind = "Applied" /\ Held(i) /\ pending[i] = 0
                 THEN "lost" ELSE sample
    /\ reply' = [reply EXCEPT ![i] = R!Open]
    /\ UNCHANGED <<issuer, desk, pending, seeking, now>>

\* Local business decisions see only the saved request and incoming
\* evidence. A callback trap consumes the reply and rolls back settlement.
Settle(i, answer, source) ==
    LET req == Request(i)
        saved == IF Fault = "RepeatLocal" THEN R!Open ELSE desk[i].proof
        proof == CASE Fault = "RefundOnMiss" /\ answer.kind = "Unseen" ->
                          R!Decision(req, "Fenced")
                   [] Fault = "TrustMismatch" /\ source = req.peer /\ answer.kind = "Applied" -> answer
                   [] Fault = "TrustOtherPeer" -> R!Resolve(saved, req, req.peer, answer)
                   [] OTHER -> R!Resolve(saved, req, source, answer)
    IN IF saved # R!Open \/ proof = R!Open THEN desk
       ELSE [desk EXCEPT ![i].proof = proof, ![i].source = source,
                         ![i].paid = IF proof.kind = "Applied" THEN @ + req.units ELSE @,
                         ![i].refund = IF proof.kind = "Fenced" THEN @ + req.units ELSE @]

Keep(image) == image
Callback(i, mode) ==
    /\ reply[i] # R!Open
    /\ LET answer == IF mode = "mismatch" THEN [reply[i] EXCEPT !.request.units = @ + 1]
                     ELSE reply[i]
           source == IF mode = "wrongPeer" THEN "Other" ELSE "Issuer"
           next == IC!Callback(desk, Settle(i, answer, source), Keep, mode # "trap", TRUE)
       IN /\ desk' = next
          /\ seeking' = IF next[i].proof = R!Open THEN seeking ELSE seeking \ {i}
          /\ sample' = CASE mode = "trap" /\ answer.kind = "Applied" /\ Held(i) -> "trap"
                         [] mode = "mismatch" /\ answer.kind = "Applied" /\ Held(i) -> "mismatch"
                         [] mode = "wrongPeer" /\ answer.kind = "Applied" /\ Held(i) -> "wrongPeer"
                         [] OTHER -> sample
    /\ reply' = [reply EXCEPT ![i] = R!Open]
    /\ UNCHANGED <<issuer, pending, now>>

Expire ==
    /\ now = 0 /\ now' = 1
    /\ UNCHANGED <<issuer, desk, pending, seeking, reply, sample>>

Done == \A i \in Orders : ~Held(i)
Next ==
    \/ Expire
    \/ \E i \in Orders :
        \/ Deliver(i) \/ Timeout(i) \/ Lookup(i) \/ Seal(i) \/ Lose(i)
        \/ \E mode \in {"ok", "mismatch", "wrongPeer", "trap"} : Callback(i, mode)
    \/ Done /\ UNCHANGED vars

Spec == Init /\ [][Next]_vars
Scheduled == Spec /\ \A i \in Orders : WF_vars(Timeout(i)) /\ SF_vars(Seal(i))
AvailableSpec == Scheduled /\ \A i \in Orders : SF_vars(Callback(i, "ok"))
EventuallyClassified == <>Done

AtMostOnce == \A i \in Orders : issuer[i].effects <= 1
Capacity == Issued <= 2
NoExpiredEffect == \A i \in Orders : ~issuer[i].late
NoFalseRefund == \A i \in Orders : desk[i].refund > 0 => issuer[i].effects = 0
BoundEvidence == \A i \in Orders : ~Held(i) => desk[i].proof.request = Request(i)
TrustedSource == \A i \in Orders : ~Held(i) => desk[i].source = Request(i).peer
RefundRequiresFence ==
    \A i \in Orders : desk[i].refund > 0 => issuer[i].row = R!Decision(Request(i), "Fenced")
PaidRequiresEffect ==
    \A i \in Orders : desk[i].paid > 0 =>
        issuer[i].effects = 1 /\ issuer[i].row = R!Decision(Request(i), "Applied")
Conservation ==
    \A i \in Orders :
        /\ desk[i].proof.kind \in {"Open", "Applied", "Fenced"}
        /\ desk[i].paid = (IF desk[i].proof.kind = "Applied" THEN i ELSE 0)
        /\ desk[i].refund = (IF desk[i].proof.kind = "Fenced" THEN i ELSE 0)

NeverLostChargeRecovered == ~(sample = "lost" /\ Done /\ Issued > 0)
NeverLateAfterRefund == sample # "afterRefund"
NeverMismatched == sample # "mismatch"
NeverWrongPeer == sample # "wrongPeer"
NeverContended == ~(sample = "contended" /\ Done)
NeverDuplicate == sample # "duplicate"
NeverExpired == sample # "expired"
NeverTrapped == sample # "trap"
NeverStaleMiss == ~(\E i \in Orders : reply[i].kind = "Unseen" /\ issuer[i].effects > 0)
===========================================================================
