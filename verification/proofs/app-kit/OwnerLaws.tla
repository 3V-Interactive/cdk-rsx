---------------------------- MODULE OwnerLaws ----------------------------
EXTENDS Naturals, Sequences, FiniteSets
LOCAL R == INSTANCE Rechain

\* Concatenate each subtree in preparation order. Declare the required
\* participants independently, so a dropped or reordered child is visible.
LOCAL Names(owners) == {owners[i] : i \in DOMAIN owners}
Wiring(memory, owners, required) ==
    /\ owners = required
    /\ Len(owners) > 0
    /\ Cardinality(Names(owners)) = Len(owners)
    /\ Names(owners) \subseteq DOMAIN memory

\* Check this at initialization and each reachable state. Private sees
\* just one slice. Only Joint can relate multiple owners.
State(memory, Private(_, _), Joint(_)) ==
    /\ DOMAIN memory # {}
    /\ \A key \in DOMAIN memory : Private(key, memory[key])
    /\ Joint(memory)

\* The app supplies independent commit laws, including any within-owner
\* frame. Every participant sees the same action and its own old slice.
LOCAL Commit(before, owners, action, after, Change(_, _, _, _), Together(_, _, _)) ==
    /\ DOMAIN after = DOMAIN before
    /\ \A key \in DOMAIN before :
           IF key \in Names(owners)
           THEN Change(key, before[key], action, after[key])
           ELSE after[key] = before[key]
    /\ Together(before, action, after)

\* Supply the actual image after all writers. Compare the whole result
\* with the ordered decision, including the first refusal and its reason.
Local(before, owners, required, action, Reduce(_, _, _), trap, actual,
      Change(_, _, _, _), Together(_, _, _)) ==
    /\ Wiring(before, owners, required)
    /\ IF actual.kind = "commit"
       THEN Commit(before, owners, action, actual.state, Change, Together)
       ELSE actual.state = before
    /\ actual = R!Transition(before, owners, action, Reduce, trap)

Recorded(before, owners, required, action, Reduce(_, _, _), admitted, trap, actual,
         Change(_, _, _, _), Together(_, _, _)) ==
    /\ Wiring(before.memory, owners, required)
    /\ R!Frame(before, owners, action, actual)
    /\ (actual.kind = "commit" =>
        Commit(before.memory, owners, action, actual.state.memory, Change, Together))
    /\ actual = R!Dispatch(before, owners, action, Reduce, admitted, trap)
===========================================================================
