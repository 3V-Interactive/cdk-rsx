--------------------------- MODULE ReceiptQueue ---------------------------
EXTENDS Naturals, Sequences
Q == INSTANCE OwnerSequences
CONSTANT Fault
VARIABLES now, receipts, effects, recent, replyOk, inTime, result
vars == <<now, receipts, effects, recent, replyOk, inTime, result>>

\* Each authorized request binds a sender, nonce, amount and absolute expiry.
\* A later expiry defines a different identity in this example.
Key(v) == <<v.sender, v.nonce, v.until>>
Expires(v) == v.until
Same(a, b) == a.amount = b.amount
Requests == {[sender |-> k, nonce |-> 1, amount |-> a, until |-> d] :
                 k \in 1..2, a \in 1..2, d \in 1..2}
Init ==
    /\ now = 0 /\ receipts = <<>> /\ effects = <<>> /\ recent = <<>>
    /\ replyOk = TRUE /\ inTime = TRUE /\ result = ""
Tick ==
    /\ now < 2 /\ now' = now + 1
    /\ UNCHANGED <<receipts, effects, recent, replyOk, inTime>>
    /\ result' = ""

Submit(r) ==
    LET proposal == [sender |-> r.sender, nonce |-> r.nonce, amount |-> r.amount,
                     until |-> r.until, serial |-> Len(effects) + 1]
        decision == Q!Admit(receipts, proposal, now, 2, Key, Expires, Same)
        charge == decision.kind = "new" \/ (Fault = "Late" /\ now = r.until)
                  \/ (Fault = "Repeat" /\ decision.kind = "duplicate")
        prior == SelectSeq(effects, LAMBDA v : Key(v) = Key(r))
        live == SelectSeq(effects, LAMBDA v : now < v.until)
        expected == IF now >= r.until THEN "expired"
                    ELSE IF Len(prior) > 0
                    THEN IF prior[1].amount = r.amount THEN "duplicate" ELSE "conflict"
                    ELSE IF Len(live) = 2 THEN "full" ELSE "new"
        reply == IF Fault = "Recompute" /\ decision.kind = "duplicate"
                 THEN <<proposal>> ELSE decision.receipt
    IN /\ UNCHANGED now
       /\ receipts' = IF Fault = "Evict" /\ decision.kind = "full"
                       THEN Tail(receipts) ELSE decision.state
       /\ effects' = IF charge THEN Append(effects, proposal) ELSE effects
       /\ recent' = IF charge THEN Q!Window(Append(recent, proposal), 2) ELSE recent
       /\ inTime' = (~charge \/ now < r.until)
       /\ result' = decision.kind
       /\ replyOk' = (decision.kind = expected /\
           reply = (IF expected = "duplicate" THEN prior
                    ELSE IF expected = "new" THEN <<proposal>> ELSE <<>>) /\
           (expected = "new" \/ decision.state = receipts))
Next == Tick \/ (\E r \in Requests : Submit(r))
Spec == Init /\ [][Next]_vars

NoExpired == inTime
NoRepeat == Q!Unique(effects, Key)
Replies == replyOk
Retention ==
    /\ Len(receipts) <= 2 /\ Q!Unique(receipts, Key)
    /\ SelectSeq(receipts, LAMBDA v : v.until > now) =
       SelectSeq(effects, LAMBDA v : v.until > now)
Recent ==
    /\ Len(recent) = IF Len(effects) < 2 THEN Len(effects) ELSE 2
    /\ \A i \in DOMAIN recent : recent[i] = effects[Len(effects) - Len(recent) + i]
NeverFull == result # "full"
NeverConflict == result # "conflict"
NeverReplay == ~(Len(receipts) = 2 /\ result = "duplicate")
NeverReuse == ~(Len(effects) = 4 /\ now = 1 /\ result = "new")
NeverExpired == ~(now = 2 /\ result = "expired")
=============================================================================
