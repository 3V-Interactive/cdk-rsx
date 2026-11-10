--------------------------- MODULE Subscription ---------------------------
EXTENDS Naturals

\* One child starts at a known future parent waiting visit. Child commit can
\* happen synchronously during admission. Notification bytes become durable
\* atomically with the commit listener. Transport is factored into Delivery.
CONSTANT SubscribeLate
VARIABLES subscribed, childStarted, childCommitted, notice, entered, resumed
vars == <<subscribed, childStarted, childCommitted, notice, entered, resumed>>

Init == /\ subscribed = FALSE
        /\ childStarted = FALSE
        /\ childCommitted = FALSE
        /\ notice = FALSE
        /\ entered = FALSE
        /\ resumed = FALSE

Start == /\ ~childStarted
         /\ childStarted' = TRUE
         /\ subscribed' = ~SubscribeLate
         /\ UNCHANGED <<childCommitted, notice, entered, resumed>>

LateSubscribe == /\ SubscribeLate /\ childStarted /\ ~subscribed
                 /\ subscribed' = TRUE
                 /\ UNCHANGED <<childStarted, childCommitted, notice, entered, resumed>>

Commit == /\ childStarted /\ ~childCommitted
          /\ childCommitted' = TRUE
          /\ notice' = subscribed
          /\ subscribed' = FALSE
          /\ UNCHANGED <<childStarted, entered, resumed>>

\* The child may complete while the parent is still Ready at AwaitEvent.
\* Retaining its notification is required until the parent enters that visit.
EnterWait == /\ childStarted /\ ~entered
             /\ entered' = TRUE
             /\ UNCHANGED <<subscribed, childStarted, childCommitted, notice, resumed>>

Resume == /\ notice /\ entered /\ ~resumed
          /\ resumed' = TRUE
          /\ notice' = FALSE
          /\ UNCHANGED <<subscribed, childStarted, childCommitted, entered>>

Next == Start \/ LateSubscribe \/ Commit \/ EnterWait \/ Resume
Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ WF_vars(Start) /\ WF_vars(Commit)
                /\ WF_vars(EnterWait) /\ WF_vars(Resume)

TypeOK == /\ subscribed \in BOOLEAN /\ childStarted \in BOOLEAN
          /\ childCommitted \in BOOLEAN /\ notice \in BOOLEAN
          /\ entered \in BOOLEAN /\ resumed \in BOOLEAN
NoMissedCompletion == childCommitted => (notice \/ resumed)
ResumeHasEvidence == resumed => (childCommitted /\ entered)
EventuallyResumed == <> resumed
=============================================================================
