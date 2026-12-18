------------------------------ MODULE VaultOps ------------------------------
EXTENDS Naturals, Sequences, FiniteSets
LOCAL R == INSTANCE Rechain
LOCAL L == INSTANCE OwnerLaws
LOCAL T == INSTANCE OwnerTurns
LOCAL IC == INSTANCE ICRules

\* Two credits. One dispatch atomically reserves a credit, the next
\* tries to register a notice. A duplicate cannot reserve another credit.
Empty == [cash |-> 2, held |-> {}, notices |-> {}]
Owners == <<"held", "cash", "notices">>
Start == R!Start(Empty)
Reduce(k, old, a) ==
    CASE k = "held" /\ a.kind = "Hold" ->
            IF a.id \in old THEN R!Refuse("Duplicate") ELSE R!Accept(old \cup {a.id})
      [] k = "cash" /\ a.kind = "Hold" ->
            IF old = 0 THEN R!Refuse("Empty") ELSE R!Accept(old - 1)
      [] k = "notices" /\ a.kind = "Notify" ->
            IF a.allowed THEN R!Accept(old \cup {a.id}) ELSE R!Refuse("Muted")
      [] OTHER -> R!Accept(old)

\* The selector runs again against the result of dispatch one.
Dispatch(chain, request) ==
    LET allowed == request.mode # "Refuse" /\ request.id \in chain.memory.held
        action == [kind |-> request.kind, id |-> request.id, allowed |-> allowed]
    IN R!Dispatch(chain, Owners, action, Reduce, request.mode # "Busy", request.mode = "Trap")

Requests(id, mode) ==
    <<[kind |-> "Hold", id |-> id, mode |-> "Accept"],
      [kind |-> "Notify", id |-> id, mode |-> mode]>>
Run(chain, id, mode) == T!Run(chain, Requests(id, mode), Dispatch)
Post(chain, id, mode) ==
    T!Finish(chain, Run(chain, id, mode), mode # "Abort", mode # "Budget", IC!Commit)

Private(k, v) == IF k = "cash" THEN v \in 0..2 ELSE Cardinality(v) <= 2
Joint(m) == m.cash + Cardinality(m.held) = 2 /\ m.notices \subseteq m.held
Safe(chain) ==
    /\ L!State(chain.memory, Private, Joint)
    /\ Len(chain.history) = Cardinality(chain.memory.held) + Cardinality(chain.memory.notices)
    /\ R!Replays(Empty, Owners, Reduce, chain)

\* --operations adapter for the composed graph. In this example Open is
\* the sole writer and runs in its own turn. An ordinary refusal may occur
\* before a write or in the second dispatch. A blocked oversized Takt
\* result does not undo a completed IC message.
Initial(first) == {Start}
Advance(chain, b, c) ==
    IF c.kind # "Local" \/ c.name # "Open" THEN {chain}
    ELSE LET post(mode) == Post(chain, c.execution, mode)
         IN CASE c.event = "Accept" -> {post("Accept")}
              [] c.event = "Refuse" -> {chain, post("Refuse"), post("Busy")}
              [] c.event = "StorageLimit" -> {chain, post("Accept"), post("Refuse")}
              [] c.event = "Trap" -> {post("Trap")}
              [] OTHER -> {chain}
=============================================================================
