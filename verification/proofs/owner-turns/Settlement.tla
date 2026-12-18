----------------------------- MODULE Settlement -----------------------------
EXTENDS Naturals, Sequences, FiniteSets
LOCAL T == INSTANCE OwnerTurns
LOCAL V == INSTANCE VaultOps
LOCAL R == INSTANCE Recovery
LOCAL IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES phase, policy, chain, peer, tickets, desk, upgrade, restored, sample
vars == <<phase, policy, chain, peer, tickets, desk, upgrade, restored, sample>>

\* A thunk checked authority before an await. Another message can revoke
\* and regrant before the thunk dispatches. Theme is an unrelated setting.
View(p) == <<p.enabled, p.epoch>>
Original == [enabled |-> TRUE, epoch |-> 0, dark |-> FALSE]
Permit(p, snapshot) ==
    /\ p.enabled
    /\ (Fault = "MissEpoch" \/ T!Fresh(snapshot, p, View))
    /\ (Fault # "HiddenRead" \/ ~p.dark)

Request == [peer |-> "issuer", nonce |-> 1, amount |-> 1, expires |-> 8]
NewDesk == [saved |-> R!Open, posts |-> 0, trusted |-> TRUE, winner |-> 0,
            watch |-> {Request.nonce}, cleaned |-> 0]
Init ==
    /\ phase = "Waiting" /\ policy = Original /\ chain = V!Start
    /\ peer = R!Open /\ tickets = {} /\ desk = NewDesk
    /\ upgrade = "None" /\ restored = TRUE /\ sample = ""

Resume ==
    /\ phase = "Waiting"
    /\ policy' \in {Original, [Original EXCEPT !.enabled = FALSE, !.epoch = 1],
                     [Original EXCEPT !.epoch = 2]}
    /\ phase' = "Checking"
    /\ UNCHANGED <<chain, peer, tickets, desk, upgrade, restored, sample>>

\* One IC message, two dispatches. A large Takt result blocks *after*
\* the thunk has run. The later workflow outcome is not a host trap.
Issue ==
    /\ phase = "Checking"
    /\ phase' \in IF Permit(policy, View(Original))
                  THEN {"Accept", "Refuse", "Busy", "Trap", "Abort", "Budget", "StorageLimit"}
                  ELSE {"Denied"}
    /\ LET mode == phase'
           partial == V!Run(chain, 1, mode).results[1].state
       IN chain' = CASE mode = "Denied" -> chain
                     [] Fault = "DropPartial" /\ mode = "Refuse" -> chain
                     [] Fault = "LeakPartial" /\ mode = "Trap" -> partial
                     [] Fault = "DropBlocked" /\ mode = "StorageLimit" -> chain
                     [] OTHER -> V!Post(chain, 1, mode)
    /\ UNCHANGED <<policy, peer, tickets, desk, upgrade, restored, sample>>

\* After a lost confirmation the caller has two outstanding read-only
\* probes of one peer decision. Either may return first.
Deliver ==
    /\ phase = "Accept" /\ phase' = "Probing"
    /\ \E available \in BOOLEAN :
        peer' = R!Receive(R!Open, Request, 1, available).row
    /\ tickets' = {1, 2}
    /\ UNCHANGED <<policy, chain, desk, upgrade, restored, sample>>

Apply(old, id, source, answer) ==
    LET prior == IF Fault = "PayAgain" THEN R!Open ELSE old.saved
        from == IF Fault = "Forged" THEN Request.peer ELSE source
        expected == IF Fault = "OtherNonce" THEN answer.request ELSE Request
        receipt == R!Resolve(prior, expected, from, answer)
    IN IF prior = receipt THEN old
       ELSE [old EXCEPT !.saved = receipt, !.watch = {}, !.winner = id,
                   !.trusted = source = Request.peer,
                   !.posts = IF receipt.kind = "Applied" THEN @ + 1 ELSE @]
Clean(old) == [old EXCEPT !.cleaned = @ + 1]
Handle ==
    /\ phase = "Probing"
    /\ \E id \in tickets, outcome \in {"Ok", "WrongPeer", "WrongNonce", "Trap", "DoubleTrap", "Skipped"} :
        LET source == IF outcome = "WrongPeer" THEN "other" ELSE Request.peer
            answer == IF outcome = "WrongNonce" THEN [peer EXCEPT !.request.nonce = 0] ELSE peer
            tentative == Apply(desk, id, source, answer)
            previous == IF Fault = "LeakCallback" /\ outcome = "Trap" THEN tentative ELSE desk
            actual == IC!HandleResponse(previous, tentative, Clean, outcome # "Skipped",
                            outcome \notin {"Trap", "DoubleTrap"}, outcome = "Trap")
        IN /\ desk' = actual
           /\ tickets' = tickets \ {id}
           /\ sample' = CASE outcome = "Trap" /\ actual # Clean(desk) -> "BadCleanup"
                          [] outcome \in {"DoubleTrap","Skipped"} /\ actual # desk -> "BadCleanup"
                          [] desk.winner # 0 /\ actual.winner # desk.winner -> "Reopened"
                          [] outcome = "Ok" /\ desk.winner = 3 /\ actual = desk -> "Late"
                          [] OTHER -> ""
    /\ UNCHANGED <<phase, policy, chain, peer, upgrade, restored>>

\* A fresh authenticated decision can race a late second callback.
Reconcile ==
    /\ phase = "Probing" /\ tickets # {1, 2} /\ desk.saved = R!Open
    /\ desk' = Apply(desk, 3, Request.peer, peer)
    /\ sample' = IF upgrade = "Kept" THEN "AfterKeep" ELSE ""
    /\ UNCHANGED <<phase, policy, chain, peer, tickets, upgrade, restored>>

\* A KEEP attempt after physical drain. Rebuild the recovery watch from
\* durable evidence. A failed install preserves the old application image.
Durable(d) == [decision |-> d.saved, posts |-> d.posts, winner |-> d.winner]
Volatile(d) == d.watch
Rebuild(d) == IF d.decision = R!Open THEN {Request.nonce} ELSE {}
Install ==
    /\ phase = "Probing" /\ tickets = {} /\ upgrade = "None"
    /\ upgrade' \in {"Kept", "Rejected"}
    /\ LET watch == IF Fault = "LostWatch" THEN {} ELSE Rebuild(Durable(desk))
           candidate == IF upgrade' = "Rejected" THEN NewDesk ELSE [desk EXCEPT !.watch = watch]
           actual == IC!Commit(desk, candidate, upgrade' = "Kept", TRUE)
       IN /\ desk' = actual
          /\ restored' = IF upgrade' = "Kept"
                         THEN T!Restored(desk, actual, Durable, Volatile, Rebuild)
                         ELSE actual = desk
    /\ UNCHANGED <<phase, policy, chain, peer, tickets, sample>>

Next == Resume \/ Issue \/ Deliver \/ Handle \/ Reconcile \/ Install \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars
Polling == Spec /\ WF_vars(Handle)
Available == Polling /\ WF_vars(Reconcile)
EventuallyResolved == (phase = "Probing") ~> (desk.saved # R!Open /\ tickets = {})

Selectors == phase = "Checking" =>
    T!Depends(policy, [policy EXCEPT !.dark = ~@], View(Original), View, Permit)
Authority == chain # V!Start => policy.epoch = 0 /\ policy.enabled
SameTurn ==
    /\ phase \in {"Denied", "Trap", "Abort", "Budget"} => chain = V!Start
    /\ phase \in {"Busy", "Refuse"} => chain.memory.held = {1} /\ chain.memory.notices = {}
    /\ phase \in {"StorageLimit", "Accept", "Probing"} => chain.memory.notices = {1}
OwnerState == V!Safe(chain)
Evidence == desk.saved # R!Open => desk.saved = peer /\ desk.trusted
Once == sample # "Reopened" /\ desk.posts = (IF desk.saved.kind = "Applied" THEN 1 ELSE 0)
CallbackRollback == sample # "BadCleanup"
Reopened == restored

NeverPartial == ~(phase = "Refuse" /\ Len(chain.history) = 1)
NeverBlocked == ~(phase = "StorageLimit" /\ Len(chain.history) = 2)
NeverRegrant == ~(phase = "Denied" /\ policy.enabled)
NeverFirst == ~(desk.winner = 1 /\ tickets = {2} /\ desk.posts = 1)
NeverRetry == ~(desk.winner = 2 /\ tickets = {1} /\ desk.posts = 1)
NeverLate == ~(sample = "Late" /\ desk.posts = 1)
NeverRecovered == ~(sample = "AfterKeep" /\ desk.cleaned = 2 /\ desk.posts = 1)
NeverRejected == ~(upgrade = "Rejected" /\ desk.posts = 1)
=============================================================================
