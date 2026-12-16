------------------------------ MODULE Market ------------------------------
EXTENDS AsyncDelivery, Sequences
R == INSTANCE Rechain
Shop == INSTANCE MarketReducers
CONSTANT Fault
VARIABLES shop, outcome, frameOK
localVars == <<shop, outcome, frameOK>>
allVars == <<vars, localVars>>

\* SANY requires the entire call, including Reduce, to be constant-level.
\* TLC evaluates this concrete example before exploring any states. The
\* guest refusal must win even if admission would fail and the listener trap.
ASSUME LET image == R!Start(Shop!InitialMemory)
           guest == [id |-> 1, quantity |-> 1, caller |-> "Guest"]
       IN R!Dispatch(image, Shop!Owners, guest, Shop!Reduce, FALSE, TRUE)
          = [kind |-> "refusal", reason |-> "Unauthorized", state |-> image]

\* One admitted, immutable payment for order 1, buyer Mia and one unit.
\* The peer may charge while the receipt or the business reply is pending.
Open ==
    /\ Init
    /\ shop = R!Start(Shop!InitialMemory)
    /\ outcome = "new" /\ frameOK = TRUE

\* The thunk observes local selectors. The peer's effects counter is only
\* visible to the invariant and to the trusted reconciliation abstraction.
Ready ==
    \/ task.phase = "done"
    \/ Fault = "ShipOnAck" /\ ~tx.pending
    \/ Fault = "ShipOnTimeout" /\ task.phase = "blocked"

\* Deliberate competing writes for the kit's negative controls.
Observe(before, result) ==
    CASE Fault = "LeakRefusal" /\ result.kind = "refusal" ->
            [result EXCEPT !.state.memory.inventory.available = 0]
      [] Fault = "LeakTrap" /\ result.kind = "trap" ->
            [result EXCEPT !.state.history = <<[id |-> 1]>>]
      [] Fault = "Clobber" /\ result.kind = "commit" ->
            [result EXCEPT !.state.memory.unrelated = 0]
      [] Fault = "MissReserve" /\ result.kind = "commit" ->
            [result EXCEPT !.state.memory.inventory = before.memory.inventory]
      [] OTHER -> result

Settle(caller, admitted, trap) ==
    /\ Ready
    /\ LET action == [id |-> 1, quantity |-> 1, caller |-> caller]
           result == R!Dispatch(shop, Shop!Owners, action, Shop!Reduce, admitted, trap)
           actual == Observe(shop, result)
       IN /\ shop' = actual.state
          /\ outcome' = IF actual.kind = "refusal" THEN actual.reason ELSE actual.kind
          /\ frameOK' = R!Frame(shop, Shop!Owners, action, actual)
    /\ UNCHANGED vars

MarketNext ==
    \/ Next /\ UNCHANGED localVars
    \/ \E caller \in {"Mia", "Guest"}, admitted, trap \in BOOLEAN :
           Settle(caller, admitted, trap)
MarketSpec == Open /\ [][MarketNext]_allVars

Sold == 1 \in shop.memory.sales.settled
OwnerIsolation == frameOK
PaidBeforeSale == Sold => effects = 1
Confirmed == Sold => task.phase = "done"
Conservation ==
    LET stock == shop.memory.inventory
    IN /\ stock.available + stock.reserved = 2
       /\ stock.reserved = (IF Sold THEN 1 ELSE 0)
       /\ Len(shop.history) = stock.reserved
       /\ (Sold => shop.history[1].caller = "Mia")
Replay == R!Replays(Shop!InitialMemory, Shop!Owners, Shop!Reduce, shop)

\* Run these individually as negated reachability questions.
NeverSettled == ~Sold
NeverReconciledSale == ~(Sold /\ task.resolved)
NeverRejected == outcome # "Unauthorized"
NeverDuplicate == ~(Sold /\ outcome = "Duplicate")
NeverBusy == outcome # "busy"
NeverRolledBack == ~(outcome = "trap" /\ effects = 1 /\ ~Sold)
===========================================================================
