-------------------------- MODULE OwnerSequences --------------------------
EXTENDS Naturals, Sequences, TLC

\* A private Vec or Queue projects to a sequence in logical iteration order.
\* Offsets are zero-based. Get and the two pops return options as <<>> or
\* <<value>>, including when value is itself a record or sequence.
Take(s, n) ==
    IF Assert(n \in Nat, "Take needs a natural count") /\ n < Len(s)
    THEN SubSeq(s, 1, n) ELSE s
Drop(s, n) ==
    IF Assert(n \in Nat, "Drop needs a natural count") /\ n < Len(s)
    THEN SubSeq(s, n + 1, Len(s)) ELSE <<>>
Get(s, i) == IF i \in 0..(Len(s) - 1) THEN <<s[i + 1]>> ELSE <<>>
Insert(s, i, v) ==
    IF Assert(i \in 0..Len(s), "Insert past end")
    THEN Append(Take(s, i), v) \o Drop(s, i) ELSE s
Remove(s, i) ==
    IF Assert(i \in 0..(Len(s) - 1), "Remove outside sequence")
    THEN Take(s, i) \o Drop(s, i + 1) ELSE s
Replace(s, i, v) ==
    IF Assert(i \in 0..(Len(s) - 1), "Replace outside sequence")
    THEN [s EXCEPT ![i + 1] = v] ELSE s
PushFront(s, v) == <<v>> \o s
PushBack(s, v) == Append(s, v)
PopFront(s) == [state |-> Drop(s, 1), reply |-> Take(s, 1)]
PopBack(s) ==
    IF s = <<>> THEN [state |-> s, reply |-> <<>>]
    ELSE [state |-> Take(s, Len(s) - 1), reply |-> <<s[Len(s)]>>]

\* Stop at the first rejection, even if a later entry would pass.
RetireFront(s, budget, Accept(_)) ==
    LET scan == Take(s, budget)
        n == CHOOSE k \in 0..Len(scan) :
                 /\ \A i \in 1..k : Accept(scan[i])
                 /\ k = Len(scan) \/ ~Accept(scan[k + 1])
    IN [state |-> Drop(s, n), retired |-> Take(s, n)]

\* A suffix policy for lossy histories. For receipts, protect live entries
\* with a separate admission policy such as Admit below.
Window(s, limit) ==
    IF Assert(limit \in Nat, "Window needs a natural limit") /\ limit < Len(s)
    THEN Drop(s, Len(s) - limit) ELSE s

Live(s, now, Expires(_)) == SelectSeq(s, LAMBDA v : now < Expires(v))
Unique(s, Key(_)) == \A i, j \in DOMAIN s : Key(s[i]) = Key(s[j]) => i = j

\* Optional transaction policy. The key must bind the original expiry,
\* or a separate replay fence must prevent reuse with a later deadline.
\* Only a new effect changes memory. Replay returns the original receipt.
LOCAL Admission(s, item, now, limit, Key(_), Expires(_), Same(_, _), fifo) ==
    LET lookup == IF fifo THEN s ELSE Live(s, now, Expires)
        matches == SelectSeq(lookup, LAMBDA v : Key(v) = Key(item))
        kept == IF fifo /\ s # <<>> /\ Len(s) = limit /\ now >= Expires(Head(s))
                THEN Tail(s) ELSE lookup
        stop(kind) == [kind |-> kind, state |-> s, receipt |-> <<>>]
    IN IF Assert(Len(s) <= limit /\ Unique(s, Key), "Invalid receipt history")
       THEN IF now >= Expires(item) THEN stop("expired")
            ELSE IF Len(matches) > 0
            THEN IF Expires(matches[1]) = Expires(item) /\ Same(matches[1], item)
                 THEN [kind |-> "duplicate", state |-> s, receipt |-> matches]
                 ELSE stop("conflict")
            ELSE IF Len(kept) >= limit THEN stop("full")
                 ELSE [kind |-> "new", state |-> PushBack(kept, item),
                       receipt |-> <<item>>]
       ELSE stop("invalid")

Admit(s, item, now, limit, Key(_), Expires(_), Same(_, _)) ==
    Admission(s, item, now, limit, Key, Expires, Same, FALSE)

\* Remove only the oldest receipt, and only if a fresh insertion needs
\* that slot. A live head blocks reuse of an expired tail. A changed
\* deadline on a still-retained key conflicts even if its old copy expired.
AdmitFIFO(s, item, now, limit, Key(_), Expires(_), Same(_, _)) ==
    Admission(s, item, now, limit, Key, Expires, Same, TRUE)
=============================================================================
