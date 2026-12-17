----------------------------- MODULE ICClock ------------------------------
EXTENDS Naturals, TLC

\* One timestamp per canister. Model passage of time between entries.
\* Keep the chosen local value fixed for the entire execution, even
\* across slices. No relation between clocks or bound on drift is assumed.
Start(actors, origin) == [a \in actors |-> origin]
Now(clocks, actor) == clocks[actor]
Advance(clocks, actor, value) ==
    IF Assert(actor \in DOMAIN clocks /\ value \in Nat /\ clocks[actor] < value,
              "Advance one actor to a later time")
    THEN [clocks EXCEPT ![actor] = value] ELSE clocks

\* Example application policy. Check the original deadline at the party
\* authorizing the effect. IC timestamps alone do not prove settlement.
Live(clocks, actor, expiry) == Now(clocks, actor) < expiry
==========================================================================
