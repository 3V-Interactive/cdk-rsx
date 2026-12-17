------------------------------- MODULE Bids -------------------------------
EXTENDS Integers, Sequences
L == INSTANCE OwnerLaws
R == INSTANCE Rechain

CONSTANT WrongRelease
VARIABLES chain, outcome
Owners == <<"wallet">> \o <<"bids">>
Required == <<"wallet", "bids">>
Initial == [wallet |-> [free |-> 5, held |-> 0], bids |-> <<0,0>>, fee |-> 1]
Actions == [open : BOOLEAN, id : 1..2, price : 2..3]

\* Both branches conserve the wallet total. The fault returns the
\* other bid's amount when the two orders exhaust available funds.
Wallet(w,a) ==
    LET giveBack == IF WrongRelease /\ w.held = 5 THEN 5 - a.price ELSE a.price
    IN IF a.open THEN
        IF w.free < a.price THEN R!Refuse("funds")
        ELSE R!Accept([free |-> w.free - a.price, held |-> w.held + a.price])
    ELSE IF w.held < giveBack THEN R!Refuse("insufficient")
         ELSE R!Accept([free |-> w.free + giveBack, held |-> w.held - giveBack])

Book(b,a) ==
    IF a.open THEN
        IF b[a.id] # 0 THEN R!Refuse("active")
        ELSE R!Accept([b EXCEPT ![a.id] = a.price])
    ELSE IF b[a.id] # a.price THEN R!Refuse("mismatch")
         ELSE R!Accept([b EXCEPT ![a.id] = 0])

Reduce(k,x,a) == IF k = "wallet" THEN Wallet(x,a) ELSE Book(x,a)
Private(k,x) ==
    CASE k = "wallet" -> x.free >= 0 /\ x.held >= 0 /\ x.free + x.held = 5
      [] k = "bids" -> x \in [1..2 -> {0,2,3}]
      [] k = "fee" -> x = 1
Joint(m) == m.wallet.held = m.bids[1] + m.bids[2]
Any(m) == TRUE
\* This deliberately weak local law accepts either legal amount.
\* A stronger wallet rule could also check the exact price here.
Change(k,old,a,new) ==
    IF k = "wallet" THEN
        /\ new.free + new.held = old.free + old.held
        /\ (IF a.open THEN new.held - old.held ELSE old.held - new.held) \in 2..3
    ELSE /\ new[a.id] = (IF a.open THEN a.price ELSE 0)
         /\ new[3 - a.id] = old[3 - a.id]
Frame(old,a,new) == old.fee = new.fee

Room == Len(chain.history) < 3
Apply(a,trap) == R!Dispatch(chain,Owners,a,Reduce,Room,trap)
Init == chain = R!Start(Initial) /\ outcome = "start"
Next ==
   \E a \in Actions, t \in BOOLEAN :
        LET d == Apply(a,t)
        IN /\ chain' = d.state
           /\ outcome' = IF d.kind = "refusal" THEN d.reason ELSE d.kind
PrivateOnly ==
   /\ L!State(chain.memory,Private,Any)
   /\ R!Replays(Initial,Owners,Reduce,chain)
   /\ \A a \in Actions, t \in BOOLEAN :
       L!Recorded(chain,Owners,Required,a,Reduce,Room,t,Apply(a,t),Change,Frame)
Backed == L!State(chain.memory,Private,Joint)
AfterCancel ==
    /\ chain.history = << [open |-> TRUE, id |-> 1, price |-> 2],
                            [open |-> TRUE, id |-> 2, price |-> 3],
                            [open |-> FALSE, id |-> 1, price |-> 2] >>
    /\ chain.memory.bids = <<0, 3>>
NeverReleased == ~(AfterCancel /\ chain.memory.wallet = [free |-> 2, held |-> 3])
NeverUnderfunded == ~(AfterCancel /\ chain.memory.wallet = [free |-> 3, held |-> 2])
NeverMismatch == outcome # "mismatch"
NeverBusy == outcome # "busy"
NeverTrap == outcome # "trap"
NeverFunds == outcome # "funds"
=============================================================================
