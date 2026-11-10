------------------------------- MODULE Slots -------------------------------
EXTENDS Naturals, FiniteSets

\* Each ID names a physical exchange. Its immutable callback footprint includes
\* launch helpers/self-calls, if present. These weights are model inputs, not
\* measurements of any particular Motoko lowering. Business operation IDs are
\* held by the typed owner and reused by retries; they are not new identities.
CONSTANTS Attempts, DoubleAttempts, Peers, Cap, FreeOnTimeout
VARIABLES started, live, charged, owner, timedOut, completed
vars == <<started, live, charged, owner, timedOut, completed>>
Weight(a) == IF a \in DoubleAttempts THEN 2 ELSE 1
Cost(attempts) == Cardinality(attempts \ DoubleAttempts)
                 + 2 * Cardinality(attempts \cap DoubleAttempts)

Init ==
  /\ started = {}
  /\ live = {}
  /\ charged = {}
  /\ owner = [a \in Attempts |-> "none"]
  /\ timedOut = {}
  /\ completed = {}

Launch(a, peer) ==
  /\ a \notin started
  /\ Cost(charged) + Weight(a) <= Cap
  /\ \A prior \in charged : owner[prior] # peer
  /\ started' = started \cup {a}
  /\ live' = live \cup {a}
  /\ charged' = charged \cup {a}
  /\ owner' = [owner EXCEPT ![a] = peer]
  /\ UNCHANGED <<timedOut, completed>>

LogicalTimeout(a) ==
  /\ a \in live \ timedOut
  /\ timedOut' = timedOut \cup {a}
  /\ charged' = IF FreeOnTimeout THEN charged \ {a} ELSE charged
  /\ UNCHANGED <<started, live, owner, completed>>

TransportReturns(a) ==
  /\ a \in live
  /\ live' = live \ {a}
  /\ charged' = charged \ {a}
  /\ completed' = completed \cup {a}
  /\ UNCHANGED <<started, owner, timedOut>>

Next == (\E a \in Attempts, peer \in Peers : Launch(a, peer))
     \/ (\E a \in Attempts : LogicalTimeout(a) \/ TransportReturns(a))
Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ \A a \in Attempts :
  WF_vars(TransportReturns(a))
  /\ SF_vars(\E peer \in Peers : Launch(a, peer))

TypeOK ==
  /\ started \subseteq Attempts
  /\ live \subseteq started
  /\ charged \subseteq live
  /\ owner \in [Attempts -> Peers \cup {"none"}]
  /\ timedOut \subseteq started
  /\ completed = started \ live
CallbackCap == Cost(live) <= Cap
OnePhysicalPerPeer == \A a, b \in live : a # b => owner[a] # owner[b]
ExactAccounting == charged = live
EventuallyAllComplete == <> (completed = Attempts)
=============================================================================
