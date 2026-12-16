------------------------- MODULE MarketReducers -------------------------
EXTENDS Naturals
LOCAL R == INSTANCE Rechain

\* No variables or dependency on the protocol. Deterministic functions of
\* one owner's memory and an immutable action.
InitialMemory ==
    [inventory |-> [available |-> 2, reserved |-> 0],
     sales |-> [buyer |-> "Mia", settled |-> {}],
     unrelated |-> 7]
Owners == <<"inventory", "sales">>

Inventory(stock, order) ==
    IF stock.available < order.quantity THEN R!Refuse("SoldOut")
    ELSE R!Accept([stock EXCEPT !.available = @ - order.quantity,
                                !.reserved = @ + order.quantity])

Sales(book, order) ==
    IF order.caller # book.buyer THEN R!Refuse("Unauthorized")
    ELSE IF order.id \in book.settled THEN R!Refuse("Duplicate")
    ELSE R!Accept([book EXCEPT !.settled = @ \cup {order.id}])

Reduce(owner, mine, order) ==
    CASE owner = "inventory" -> Inventory(mine, order)
      [] owner = "sales" -> Sales(mine, order)
===========================================================================
