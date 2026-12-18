---------------------------- MODULE DrawDesk -----------------------------
EXTENDS Naturals, TLC
R == INSTANCE ICRandom
IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES roster, service, seen, saved, late, retried, prizes
vars == <<roster, service, seen, saved, late, retried, prizes>>

\* Two draws were locked in one update. The coordinator sent raw_rand
\* twice, in order, for the current pairs of entrants. Only the first
\* uses bounded wait. The service chooses each result independently of
\* the frozen pair. We check all pairs of labels, including collisions.
IDs == 1..2
Locked == [i \in IDs |-> <<i*10 + 1, i*10 + 2>>]
Ticket(i) == R!Ticket("desk", "subnet", i, IF i = 1 THEN 7 ELSE 0, "organizer", 3)
Blocked == [state |-> "blocked", winner |-> 0, source |-> 0]
Init ==
    /\ roster = Locked
    /\ service = [i \in IDs |-> 0]
    /\ seen = [i \in IDs |-> "pending"]
    /\ saved = [i \in IDs |-> [state |-> "locked", winner |-> 0, source |-> 0]]
    /\ late = FALSE /\ retried = FALSE
    /\ prizes = [i \in IDs |-> [winner |-> 0, issues |-> 0]]

Enroll ==
    /\ roster = Locked /\ seen[1] = "pending"
    /\ roster' = [i \in IDs |-> <<i*10 + 3, i*10 + 4>>]
    /\ UNCHANGED <<service, seen, saved, late, retried, prizes>>

\* 0 means no response yet, 3 is a dropped first request. 1 and 2
\* represent the two possible values of a selected bit plus one.
Generate(i, label) ==
    /\ service[i] = 0 /\ (i = 1 \/ service[1] # 0)
    /\ (label # 3 \/ (i = 1 /\ seen[1] = "unknown"))
    /\ service' = [service EXCEPT ![i] = label]
    /\ UNCHANGED <<roster, seen, saved, late, retried, prizes>>

\* A callback that traps consumes its address but leaves the app's lock
\* in place. A decoding failure or SYS_UNKNOWN commits a blocked draw.
Handle(i, outcome) ==
    /\ seen[i] = "pending"
    /\ IF outcome = "unknown" THEN i = 1 ELSE service[i] \in IDs
    /\ LET t == Ticket(i)
           msg == IF outcome = "unknown" THEN R!Unknown(t) ELSE R!Answer(t, service[i])
           target == IF Fault = "UseLatest" /\ outcome = "reply" THEN 2 ELSE i
           admitted == R!Usable(msg, outcome # "decode") \/ Fault = "UseBadResult"
           entrants == IF Fault = "LiveRoster" THEN roster ELSE Locked
           pick == IF msg.value = 0 THEN 1 ELSE msg.value
           next == IF admitted THEN [state |-> "ready", winner |-> entrants[target][pick], source |-> i]
                   ELSE Blocked
       IN /\ R!Matches(t, TRUE, msg)
          /\ seen' = [seen EXCEPT ![i] = outcome]
          /\ saved' = IC!Commit(saved, [saved EXCEPT ![target] = next],
                                outcome # "trap" \/ Fault = "KeepTrapped", TRUE)
    /\ UNCHANGED <<roster, service, late, retried, prizes>>

LateReply ==
    /\ seen[1] = "unknown" /\ service[1] \in IDs /\ ~late
    /\ late' = TRUE
    /\ LET t == Ticket(1)
           use == R!Matches(t, seen[1] = "pending", R!Answer(t, service[1]))
       IN seen' = IF use \/ Fault = "SecondCallback" THEN [seen EXCEPT ![1] = "reply"] ELSE seen
    /\ UNCHANGED <<roster, service, saved, retried, prizes>>

\* A new raw_rand cannot recover the old answer. The desk refuses an
\* operator's request to reopen this same draw after uncertainty.
RequestAgain ==
    /\ saved[1].state = "blocked" /\ ~retried
    /\ retried' = TRUE
    /\ saved' = IF Fault = "Redraw" /\ seen[1] = "unknown"
                THEN [saved EXCEPT ![1].state = "locked"] ELSE saved
    /\ UNCHANGED <<roster, service, seen, late, prizes>>

\* A second canister accepts a prize instruction only from the desk.
\* The same instruction can arrive twice. The receipt key is the draw
\* ID, so equal randomness in two draws cannot merge their awards.
Award(i, sender) ==
    LET byDesk == sender = "desk"
        issue == (byDesk \/ Fault = "TrustStranger")
                 /\ (prizes[i].issues = 0 \/ Fault = "PayTwice")
        who == IF byDesk THEN saved[i].winner ELSE 99
    IN /\ byDesk => saved[i].state = "ready"
       /\ prizes' = IF issue THEN [prizes EXCEPT ![i].winner = who, ![i].issues = @ + 1]
                    ELSE prizes
       /\ UNCHANGED <<roster, service, seen, saved, late, retried>>

Next ==
    \/ Enroll \/ LateReply \/ RequestAgain
    \/ \E i \in IDs, n \in 1..3 : Generate(i, n)
    \/ \E i \in IDs, outcome \in {"reply", "trap", "decode", "unknown"} : Handle(i, outcome)
    \/ \E i \in IDs, sender \in {"desk", "stranger"} : Award(i, sender)

ServiceContract ==
    LET t == Ticket(1)
        m == R!Answer(t, 1)
    IN /\ R!Allowed("canister", "aaaaa-aa", "raw_rand", TRUE)
       /\ ~R!Allowed("ingress", "aaaaa-aa", "raw_rand", TRUE)
       /\ ~R!Allowed("canister", "aaaaa-aa", "raw_rand", FALSE)
       /\ ~R!Allowed("canister", "peer", "raw_rand", TRUE)
       /\ m.length = 32 /\ m.refund = 3 /\ R!Unknown(t).refund = 0
       /\ ~R!Usable([m EXCEPT !.length = 31], TRUE)
       /\ ~R!Matches(t, TRUE, [m EXCEPT !.binding.id = 2])
       /\ ~R!Matches(t, TRUE, [m EXCEPT !.binding.deadline = 0])
       /\ ~R!Matches(t, TRUE, [m EXCEPT !.binding.originator = "other"])
       /\ ~R!Matches(t, TRUE, [m EXCEPT !.binding.respondent = t.caller])
Callback ==
    /\ (late => seen[1] = "unknown")
    /\ \A i \in IDs :
       CASE seen[i] = "reply" -> saved[i].state = "ready" /\ saved[i].source = i
         [] seen[i] \in {"trap", "pending"} -> saved[i].state = "locked"
         [] OTHER -> saved[i] = Blocked
Eligibility == \A i \in IDs :
    saved[i].state = "ready" => service[i] \in IDs /\ saved[i].winner = Locked[i][service[i]]
Prize == \A i \in IDs :
    prizes[i].issues # 0 => prizes[i].issues = 1 /\ prizes[i].winner = saved[i].winner
                             /\ saved[i].state = "ready"

NeverReordered == ~(seen[1] = "pending" /\ prizes[2].issues = 1)
NeverCollision == ~(service[1] = service[2] /\ prizes[1].issues = 1 /\ prizes[2].issues = 1)
NeverEnrolled == ~(roster # Locked /\ prizes[1].winner = 12)
NeverDropped == ~(service[1] = 3 /\ retried /\ prizes[2].issues = 1)
NeverUnknown == ~(seen[1] = "unknown" /\ service[1] = 0)
NeverLate == ~(late /\ retried /\ prizes[2].issues = 1)
NeverTrapped == ~(seen[1] = "trap" /\ saved[1].state = "locked" /\ prizes[2].issues = 1)
NeverBadDecode == ~(seen[1] = "decode" /\ saved[1] = Blocked)
==========================================================================
