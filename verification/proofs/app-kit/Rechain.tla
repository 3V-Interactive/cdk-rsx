---------------------------- MODULE Rechain -----------------------------
EXTENDS Naturals, Sequences, TLC
LOCAL IC == INSTANCE ICRules

\* An image of one recorded chain in one canister. Each participating owner
\* occurs once. The rest of the memory is part of the frame.
Start(memory) == [memory |-> memory, history |-> <<>>]
Accept(next) == [ok |-> TRUE, value |-> next]
Refuse(reason) == [ok |-> FALSE, value |-> reason]

LOCAL Names(owners) == {owners[i] : i \in DOMAIN owners}
LOCAL Prepare(memory, owners, action, Reduce(_, _, _)) ==
    LET RECURSIVE Visit(_, _)
        Visit(i, next) ==
            IF i > Len(owners) THEN Accept(next)
            ELSE LET owner == owners[i]
                     plan == Reduce(owner, memory[owner], action)
                 IN IF plan.ok
                    THEN Visit(i + 1, [next EXCEPT ![owner] = plan.value])
                    ELSE plan
    IN IF Assert(Names(owners) \subseteq DOMAIN memory /\
                 (\A i, j \in DOMAIN owners : owners[i] = owners[j] => i = j),
                 "Rechain requires distinct owners with private memory")
       THEN Visit(1, memory) ELSE Refuse("InvalidOwners")

\* A Store transition applies the same owner rules without consuming a
\* record or sequence number. Concatenate child sequences in dispatch order.
Transition(memory, owners, action, Reduce(_, _, _), trap) ==
    LET plan == Prepare(memory, owners, action, Reduce)
    IN IF ~plan.ok THEN [kind |-> "refusal", reason |-> plan.value, state |-> memory]
       ELSE [kind |-> IF trap THEN "trap" ELSE "commit", reason |-> "",
             state |-> IC!Commit(memory, plan.value, ~trap, TRUE)]

\* A business refusal wins before history admission. A trap after mutation
\* rolls back the complete local message, including history. Only this
\* dispatch writes the modeled image during the turn.
Dispatch(before, owners, action, Reduce(_, _, _), admitted, trap) ==
    LET plan == Prepare(before.memory, owners, action, Reduce)
        stopped(kind, reason) == [kind |-> kind, reason |-> reason, state |-> before]
    IN IF ~plan.ok THEN stopped("refusal", plan.value)
       ELSE IF ~admitted THEN stopped("busy", "")
       ELSE LET changed == [memory |-> plan.value, history |-> Append(before.history, action)]
            IN [kind |-> IF trap THEN "trap" ELSE "commit", reason |-> "",
                state |-> IC!Commit(before, changed, ~trap, TRUE)]

\* Reuse on an observed result or one modified by a competing writer.
Frame(before, owners, action, result) ==
    IF result.kind = "commit"
    THEN /\ result.state.history = Append(before.history, action)
         /\ DOMAIN result.state.memory = DOMAIN before.memory
         /\ \A other \in (DOMAIN before.memory) \ Names(owners) :
                 result.state.memory[other] = before.memory[other]
    ELSE /\ result.kind \in {"refusal", "busy", "trap"}
         /\ result.state = before

\* Replay original actions in order. A transformed or truncated record
\* requires the app's own decoding or checkpoint rule.
Replays(initial, owners, Reduce(_, _, _), current) ==
    LET RECURSIVE Replay(_, _)
        Replay(i, memory) ==
            IF i > Len(current.history) THEN memory = current.memory
            ELSE LET step == Prepare(memory, owners, current.history[i], Reduce)
                 IN IF step.ok THEN Replay(i + 1, step.value) ELSE FALSE
    IN Replay(1, initial)
===========================================================================
