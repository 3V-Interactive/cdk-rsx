------------------------------ MODULE BookPages ------------------------------
EXTENDS Naturals, Sequences, FiniteSets
O == INSTANCE OwnerOrdered

\* Higher bids first. At equal price, earlier arrivals win.
Before(a,b) == a[1] > b[1] \/ (a[1] = b[1] /\ a[2] < b[2])
A == <<9,2>>
B == <<7,1>>
C == <<7,3>>
D == <<4,0>>
Gap == <<7,2>>
Universe == {A,B,C,D}
VARIABLE book
Init == book = O!Empty
Next ==
    \E k \in Universe :
        \/ \E v \in {0, 5} : book' = O!Put(book,k,v)
        \/ book' = O!Remove(book,k)

\* Independent price/time oracle for the finite domain. A zero value is
\* a real row. No packed key or direction flag enters the model.
Keys == DOMAIN book
Best == SelectSeq(<<A,B,C,D>>, LAMBDA k : k \in Keys)
OrderLaw ==
    /\ O!StrictOrder(Universe \cup {Gap}, Before)
    /\ ~O!StrictOrder(Universe, LAMBDA x,y : x[1] > y[1])
    /\ O!First(Keys, Before) = SubSeq(Best, 1, IF Keys = {} THEN 0 ELSE 1)
    /\ O!Page(Keys, Before, <<>>, 6) = Best
    /\ O!Page(Keys, Before, <<Gap>>, 2) = SelectSeq(<<C,D>>, LAMBDA k : k \in Keys)
BoundsLaw ==
    /\ O!Range(Keys, Before, O!Included(B), O!Excluded(D)) = Keys \cap {B,C}
    /\ O!Range(Keys, Before, O!Unbounded, O!Included(C)) = Keys \ {D}
    /\ O!Range(Keys, Before, O!Excluded(Gap), O!Unbounded) = Keys \cap {C,D}
    /\ O!Range(Keys, Before, O!Included(B), O!Included(B)) = Keys \cap {B}
    /\ O!Range(Keys, Before, O!Included(C), O!Excluded(C)) = {}
    /\ ~O!BoundsOK(Before, O!Included(D), O!Included(A))
    /\ ~O!BoundsOK(Before, O!Excluded(C), O!Excluded(C))
PageLaw ==
    /\ \A n \in 0..4, cursor \in {<<>>, <<A>>, <<B>>, <<Gap>>, <<D>>} :
          O!PageOK(Keys, Before, cursor, n, O!Page(Keys, Before, cursor, n))
    /\ LET front == O!Page(Keys, Before, <<>>, 2)
           cursor == IF Len(front) = 0 THEN <<>> ELSE <<front[Len(front)]>>
       IN front \o O!Page(Keys, Before, cursor, 2) = Best
WriteLaw ==
    \A k \in Universe :
        LET changed == O!Put(book,k,0)
            edited == O!Edit(book,k,5)
            rest == O!Remove(book,k)
        IN /\ O!Read(changed,k) = <<0>> /\ O!Read(rest,k) = <<>>
           /\ DOMAIN changed = Keys \cup {k} /\ DOMAIN rest = Keys \ {k} /\ DOMAIN edited = Keys
           /\ IF k \in Keys THEN O!Read(edited,k) = <<5>> ELSE edited = book
           /\ \A j \in Keys \ {k} : changed[j] = book[j] /\ edited[j] = book[j] /\ rest[j] = book[j]
\* Example owner policy. Skip zero-sized rows. Refuse when no funded bid
\* reaches the price floor. A successful claim removes the whole bid.
Claim(floor) ==
    LET eligible == {k \in Keys : k[1] >= floor /\ book[k] > 0}
        chosen == O!First(eligible, Before)
    IN IF chosen = <<>> THEN [kind |-> "refusal", state |-> book, reply |-> <<>>]
       ELSE [kind |-> "commit", state |-> O!Remove(book, chosen[1]), reply |-> O!Rows(book, chosen)]
ClaimLaw ==
    \A floor \in {0,7,9,10} :
        LET candidates == SelectSeq(Best, LAMBDA k : k[1] >= floor /\ book[k] > 0)
            actual == Claim(floor)
        IN IF candidates = <<>>
           THEN actual = [kind |-> "refusal", state |-> book, reply |-> <<>>]
           ELSE LET k == candidates[1]
                IN /\ actual.kind = "commit"
                   /\ actual.reply = <<<<k, book[k]>>>>
                   /\ actual.state = [j \in Keys \ {k} |-> book[j]]
Safety == OrderLaw /\ BoundsLaw /\ PageLaw /\ WriteLaw /\ ClaimLaw
NeverFull == Keys # Universe
NeverStoredZero == O!Read(book,B) # <<0>>
NeverRefused == ~(Keys # {} /\ Claim(7).kind = "refusal")
NeverClaimed == Claim(7).kind # "commit"
\* Each wrong observation must fail a separate check.
LateTie == {B,C} \subseteq Keys => O!PageOK(Keys \cap {B,C}, Before, <<>>, 1, <<C>>)
RepeatCursor == B \in Keys => O!PageOK(Keys, Before, <<B>>, 1, <<B>>)
SkipTail == {B,C} \subseteq Keys => O!PageOK(Keys \cap {B,C}, Before, <<>>, 2, <<B>>)
MissingZero == O!Read(book,B) = <<0>> => O!Read(book,B) = <<>>
==============================================================================
