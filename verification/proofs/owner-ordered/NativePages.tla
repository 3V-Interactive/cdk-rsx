----------------------------- MODULE NativePages -----------------------------
EXTENDS Observations, Naturals, Sequences
O == INSTANCE OwnerOrdered
Before(x,y) == x[1] > y[1] \/ (x[1] = y[1] /\ x[2] < y[2])
Bid(i) == <<5 + (i % 5), i>>
Book(phase) ==
    LET populated == [k \in {Bid(i) : i \in 0..39} |-> 2 * k[2]]
        removed == O!Remove(populated, Bid(4))
    IN CASE phase = 0 -> O!Empty
         [] phase = 1 -> populated
         [] phase = 2 -> removed
         [] phase = 3 -> O!Put(O!Edit(removed, Bid(9), 0), Bid(44), 75)
Matches(d) ==
    LET m == Book(d[1])
        cursor == IF d[2] = 0 THEN <<>> ELSE <<Bid(d[2])>>
        above == {k \in DOMAIN m : k[1] >= d[3]}
        marked == {k \in above : k[2] % 3 # 0}
        ks == [i \in DOMAIN d[5] |-> <<d[5][i][1],d[5][i][2]>>]
        rows == [i \in DOMAIN d[5] |-> <<ks[i],d[5][i][3]>>]
    IN /\ O!PageOK(above, Before, cursor, d[4], ks)
       /\ O!Rows(m, ks) = rows
       /\ O!PageOK(marked, Before, cursor, d[4], d[6])
VARIABLE index
Init == index = 0
Next == index' = IF index < Len(Observed) THEN index + 1 ELSE index
Agreement == index = 0 \/ Matches(Observed[index])
=============================================================================
