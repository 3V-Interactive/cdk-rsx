----------------------------- MODULE Bank -------------------------------
EXTENDS Naturals, Sequences
R == INSTANCE Rechain

\* Two independent owners see the same payment. Mode 1 traps after the
\* writes, mode 2 disables admission. History holds at most two commits.
Owners == <<"cash", "escrow">>
Memory == [cash |-> 3, escrow |-> 0, neighbor |-> 7]
GraphInitial == R!Start(Memory)
GraphActions == {<<amount, mode>> : amount \in 0..4, mode \in 0..2}

Reduce(owner, balance, action) ==
    CASE action[1] = 0 -> R!Refuse(1)
      [] owner = "cash" ->
            IF balance < action[1] THEN R!Refuse(2) ELSE R!Accept(balance - action[1])
      [] OTHER -> R!Accept(balance + action[1])

GraphStep(s, a) ==
    R!Dispatch(s, Owners, a, Reduce, a[2] # 2 /\ Len(s.history) < 2, a[2] = 1)

GraphInvariant(s) ==
    /\ s.memory.cash + s.memory.escrow = 3
    /\ s.memory.neighbor = 7
    /\ Len(s.history) <= 2
    /\ R!Replays(Memory, Owners, Reduce, s)

GraphProject(s) ==
    <<s.memory.cash, s.memory.escrow, s.memory.neighbor>> \o
    [i \in DOMAIN s.history |-> s.history[i][1]]
GraphLabel(a) == a
GraphResult(r) == IF r.kind = "refusal" THEN <<r.reason>> ELSE <<>>
========================================================================
