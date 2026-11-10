----------------------------- MODULE RoundTrip -----------------------------
EXTENDS Naturals, FiniteSets

\* Two peers each have an active parent, a synchronous command in flight, and
\* two later child requests competing for the parent's active-work capacity.
\* The command publishes an event before its result on the Control stream.
\* Event application needs the command result, but a saved
\* landing slot can own the event before its future wait becomes ready.
\*
\* One physical exchange per directed peer pair, separate request/Control
\* sequence spaces, shared bounded inbox, prefix acks, lost acks and retries.
\* Processing command 1 atomically consumes its request and creates both bounded
\* Control obligations. Owed output is protected, never rejected for capacity.
CONSTANTS InboxCapacity, ControlReserve, LandingSlots
Peers == 1..2
Other(p) == 3 - p
RequestCount == 3
ControlCount == 2

VARIABLES requestAcked, requestStored, requestProcessed,
          controlAcked, controlStored, controlDeposited, eventApplied,
          phase
vars == <<requestAcked, requestStored, requestProcessed,
          controlAcked, controlStored, controlDeposited, eventApplied,
          phase>>

\* Request maps are indexed by original sender. Control maps are indexed by
\* their intended parent, so each peer sends Control for Other(peer).
RequestsAt(p) == requestStored[Other(p)] - Cardinality(requestProcessed[Other(p)])
ControlsAt(p) == controlStored[p] - Cardinality(controlDeposited[p])
InboxAt(p) == RequestsAt(p) + ControlsAt(p)
ControlProduced(p) == IF 1 \in requestProcessed[p] THEN ControlCount ELSE 0
ParentWaiting(p) == 2 \notin controlDeposited[p]
RequestRoom(p) == /\ RequestsAt(p) < InboxCapacity - ControlReserve
                  /\ InboxAt(p) < InboxCapacity
ControlRoom(p) == InboxAt(p) < InboxCapacity
ControlPending(p) == controlAcked[Other(p)] < ControlProduced(Other(p))

Init ==
  /\ requestAcked = [p \in Peers |-> 0]
  /\ requestStored = [p \in Peers |-> 0]
  /\ requestProcessed = [p \in Peers |-> {}]
  /\ controlAcked = [p \in Peers |-> 0]
  /\ controlStored = [p \in Peers |-> 0]
  /\ controlDeposited = [p \in Peers |-> {}]
  /\ eventApplied = {}
  /\ phase = [p \in Peers |-> "idle"]

Send(p, kind) ==
  /\ phase[p] = "idle"
  /\ IF kind = "control" THEN ControlPending(p)
     ELSE /\ requestAcked[p] < RequestCount /\ ~ControlPending(p)
  /\ phase' = [phase EXCEPT ![p] = kind]
  /\ UNCHANGED <<requestAcked, requestStored, requestProcessed,
                  controlAcked, controlStored, controlDeposited, eventApplied>>

SendAny(p) == Send(p, "request") \/ Send(p, "control")

\* This composition model collapses receiving a bounded prefix and completion
\* of its physical exchange into one action; acknowledged = FALSE covers a
\* lost reply after storage. Delivery.tla checks the separate receive/ACK phases.
ReceiveRequest(p, n, acknowledged) ==
  /\ phase[p] = "request"
  /\ n \in requestStored[p]..RequestCount
  /\ n - Cardinality(requestProcessed[p]) <= InboxCapacity - ControlReserve
  /\ InboxAt(Other(p)) + n - requestStored[p] <= InboxCapacity
  /\ requestStored' = [requestStored EXCEPT ![p] = n]
  /\ requestAcked' = IF acknowledged THEN [requestAcked EXCEPT ![p] = n] ELSE requestAcked
  /\ phase' = [phase EXCEPT ![p] = "idle"]
  /\ UNCHANGED <<requestProcessed, controlAcked, controlStored,
                  controlDeposited, eventApplied>>

ReceiveControl(p, n, acknowledged) ==
  /\ phase[p] = "control"
  /\ n \in controlStored[Other(p)]..ControlCount
  /\ InboxAt(Other(p)) + n - controlStored[Other(p)] <= InboxCapacity
  /\ controlStored' = [controlStored EXCEPT ![Other(p)] = n]
  /\ controlAcked' = IF acknowledged THEN [controlAcked EXCEPT ![Other(p)] = n] ELSE controlAcked
  /\ phase' = [phase EXCEPT ![p] = "idle"]
  /\ UNCHANGED <<requestAcked, requestStored, requestProcessed,
                  controlDeposited, eventApplied>>

ReceiveAny(p) == \E n \in 0..RequestCount, ack \in BOOLEAN :
                  ReceiveRequest(p, n, ack) \/ ReceiveControl(p, n, ack)
ReceiveProgress(p) == \E n \in 0..RequestCount, ack \in BOOLEAN :
  (n > requestStored[p] /\ ReceiveRequest(p, n, ack))
  \/ (n > controlStored[Other(p)] /\ ReceiveControl(p, n, ack))
ReceiveAcknowledged(p) == \E n \in 0..RequestCount :
  ReceiveRequest(p, n, TRUE) \/ ReceiveControl(p, n, TRUE)

LoseTransport(p) ==
  /\ phase[p] # "idle"
  /\ phase' = [phase EXCEPT ![p] = "idle"]
  /\ UNCHANGED <<requestAcked, requestStored, requestProcessed,
                  controlAcked, controlStored, controlDeposited, eventApplied>>

ProcessRequest(p, i) ==
  /\ i \in (1..requestStored[p]) \ requestProcessed[p]
  \* Command 1 is a synchronous dispatch; later workflow admissions must wait
  \* while this receiver's own parent occupies its one active workflow slot.
  /\ i = 1 \/ ~ParentWaiting(Other(p))
  /\ requestProcessed' = [requestProcessed EXCEPT ![p] = @ \cup {i}]
  /\ UNCHANGED <<requestAcked, requestStored, controlAcked, controlStored,
                  controlDeposited, eventApplied, phase>>

DepositControl(p, i) ==
  /\ i \in (1..controlStored[p]) \ controlDeposited[p]
  \* The buggy policy holds an early event in the wire inbox until its parent
  \* can apply it, instead of depositing into the pre-registered owned slot.
  /\ LandingSlots \/ i = 2 \/ ~ParentWaiting(p)
  /\ controlDeposited' = [controlDeposited EXCEPT ![p] = @ \cup {i}]
  /\ UNCHANGED <<requestAcked, requestStored, requestProcessed,
                  controlAcked, controlStored, eventApplied, phase>>

ApplyEvent(p) ==
  /\ p \notin eventApplied /\ controlDeposited[p] = 1..ControlCount
  /\ eventApplied' = eventApplied \cup {p}
  /\ UNCHANGED <<requestAcked, requestStored, requestProcessed,
                  controlAcked, controlStored, controlDeposited, phase>>

ProcessAny(p) == (\E i \in 1..RequestCount : ProcessRequest(p, i))
               \/ (\E i \in 1..ControlCount : DepositControl(p, i)) \/ ApplyEvent(p)
Next == \E p \in Peers : SendAny(p) \/ ReceiveAny(p)
                         \/ LoseTransport(p) \/ ProcessAny(p)
Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ \A p \in Peers :
  WF_vars(SendAny(p)) /\ WF_vars(ProcessAny(p))
  /\ SF_vars(ReceiveProgress(p)) /\ SF_vars(ReceiveAcknowledged(p))

TypeOK ==
  /\ requestAcked \in [Peers -> 0..RequestCount]
  /\ requestStored \in [Peers -> 0..RequestCount]
  /\ requestProcessed \in [Peers -> SUBSET (1..RequestCount)]
  /\ controlAcked \in [Peers -> 0..ControlCount]
  /\ controlStored \in [Peers -> 0..ControlCount]
  /\ controlDeposited \in [Peers -> SUBSET (1..ControlCount)]
  /\ eventApplied \subseteq Peers
  /\ phase \in [Peers -> {"idle", "request", "control"}]
Ownership == \A p \in Peers :
  /\ requestAcked[p] <= requestStored[p]
  /\ requestProcessed[p] \subseteq 1..requestStored[p]
  /\ controlAcked[p] <= controlStored[p]
  /\ controlStored[p] <= ControlProduced(p)
  /\ controlDeposited[p] \subseteq 1..controlStored[p]
SharedInboxBound == \A p \in Peers : InboxAt(p) <= InboxCapacity
ControlSpaceProtected == \A p \in Peers : RequestsAt(p) <= InboxCapacity - ControlReserve
NoEarlyApplication == \A p \in eventApplied : controlDeposited[p] = 1..ControlCount
Done == /\ eventApplied = Peers
        /\ \A p \in Peers : requestAcked[p] = RequestCount
                            /\ requestProcessed[p] = 1..RequestCount
                            /\ controlAcked[p] = ControlCount

\* Pure storage-level feasibility, independent of transient network phases.
\* Unlike raw Next-enabledness, retrying an empty prefix cannot hide deadlock.
CanMakeDurableProgress == Done \/ \E p \in Peers :
  \/ requestAcked[p] < requestStored[p]
  \/ controlAcked[p] < controlStored[p]
  \/ (requestStored[p] < RequestCount /\ RequestRoom(Other(p)))
  \/ (controlStored[p] < ControlProduced(p) /\ ControlRoom(p))
  \/ (\E i \in (1..requestStored[p]) \ requestProcessed[p] :
         i = 1 \/ ~ParentWaiting(Other(p)))
  \/ (\E i \in (1..controlStored[p]) \ controlDeposited[p] :
         LandingSlots \/ i = 2 \/ ~ParentWaiting(p))
  \/ (p \notin eventApplied /\ controlDeposited[p] = 1..ControlCount)
EventuallyDone == <> Done
=============================================================================
