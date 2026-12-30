
\* Slots use the branch entry state id plus one. Branches are disjoint by
\* generator validation. Slot zero is the root. Re-entry allocates a fresh
\* ordinal so a deferred callback cannot acquire another visit's identity.
FS == INSTANCE FiniteSets
TL == INSTANCE TLC
Nodes == 0..(Len(StateData)-1)
State(id) == StateData[id+1]
Root == CHOOSE id \in Nodes : State(id).name = StartAt
Children(id) ==
    LET edges == State(id).edges
    IN IF State(id).kind # "Parallel" THEN <<>>
       ELSE [k \in 1..(Len(edges)-1) |-> edges[k+1].target + 1]
Slots == {0} \cup UNION {{Children(n)[k] : k \in DOMAIN Children(n)} : n \in Nodes}
Done == {"Succeeded","Failed"}
RetryCounts(id) == [k \in DOMAIN State(id).retries |-> 0]
NewLane(id, ordinal, parent, index) ==
    [pc |-> id, visit |-> ordinal, parent |-> parent, index |-> index,
     state |-> "Ready", attempt |-> 1, via |-> "", uncertain |-> FALSE,
     ruled |-> RetryCounts(id), child |-> "None", closed |-> FALSE, expired |-> FALSE, fenced |-> 0,
     savedNext |-> Len(StateData)]
IdleLane == [NewLane(Root,0,0,0) EXCEPT !.state = "Idle"]
NewExecution ==
    [lanes |-> [i \in Slots |-> IF i = 0 THEN NewLane(Root,1,0,0) ELSE IdleLane],
     visited |-> 1, committed |-> {}, held |-> {}, faults |-> 0]

VARIABLES runs, execution, node, slot, event, visit, attempt, detail, joined, registered, admissible
vars == <<runs, execution, node, slot, event, visit, attempt, detail, joined, registered, admissible>>
Phase(e) == runs[e].lanes[0].state
Committed(e,name) == \E n \in runs[e].committed : State(n).name = name
AtLimit(e) == \E i \in Slots : runs[e].lanes[i].state = "Limit"
Calls == {pair \in Executions \X Slots : runs[pair[1]].lanes[pair[2]].state \in {"Calling","Stranded"}}
LogicalCalls == FS!Cardinality(Calls)
PhysicalCalls ==
    FS!Cardinality({pair \in Calls : runs[pair[1]].lanes[pair[2]].via # "Reactor"})
    + FS!Cardinality(UNION {{<<e,key>> : key \in runs[e].held} : e \in Executions})
PendingAddresses ==
    FS!Cardinality({pair \in Executions \X Slots :
        LET l == runs[pair[1]].lanes[pair[2]]
        IN l.state = "Addressed" \/ (l.state = "Calling" /\ l.via = "Reactor")})
ChildBindings ==
    FS!Cardinality({pair \in Executions \X Slots :
        runs[pair[1]].lanes[pair[2]].child # "None"})
Observation ==
    [execution |-> execution, slot |-> slot, node |-> node, visit |-> visit,
     key |-> <<execution,slot,visit>>, event |-> event, attempt |-> attempt,
     name |-> State(node).name, kind |-> State(node).kind, detail |-> detail,
     safety |-> SafetyByNode[node+1], joined |-> joined, bindings |-> ChildBindings,
     phase |-> IF execution = 0 THEN "Init" ELSE Phase(execution),
     committed |-> IF execution = 0 THEN {} ELSE runs[execution].committed,
     logical |-> LogicalCalls, physical |-> PhysicalCalls, pending |-> PendingAddresses,
     runs |-> runs]
Init ==
    /\ runs = [e \in Executions |-> NewExecution]
    /\ execution = 0 /\ slot = 0 /\ node = Root /\ visit = 0
    /\ event = "Init" /\ attempt = 0 /\ detail = 0 /\ joined = <<>>
    /\ registered = FALSE /\ admissible = TRUE

\* Record the step's source even if the lane just advanced or was removed.
MergeRows(r,ids) ==
    [k \in DOMAIN ids |->
        LET j == ids[k]
            l == r.lanes[j]
        IN [slot |-> j, index |-> l.index, node |-> l.pc, visit |-> l.visit, state |-> l.state]]
\* Ready names a proposed attempt. Dispatch has not yet started it.
Started(l) == IF l.state = "Ready" THEN l.attempt - 1 ELSE l.attempt
ReplyOK(before,after,label,d) ==
    CASE label = "Accept" ->
             (d = 0 \/ d > before.fenced) /\ ~after.uncertain
      [] label = "Refuse" -> ~before.uncertain
      [] label = "UnconfirmedRefuse" -> before.uncertain /\ after.uncertain
      [] label = "ResolvedRefuse" ->
             ~after.uncertain /\ (before.visit = after.visit => after.fenced = Started(before))
      [] label = "Resolve" ->
             before.state = "Blocked" /\ before.attempt > before.fenced /\ ~after.uncertain
             /\ (before.via = "LocalSaved" => after.child = before.child)
      [] label = "Capacity" ->
             before.state \in {"Ready","Joining"} /\ before.via = "" /\ before.attempt = 1
             /\ after.state = "Failed"
      [] label = "Expired" ->
             IF before.state = "Ready" /\ before.attempt = 1
             THEN after.state = "Failed"
             ELSE IF before.uncertain
                  THEN after.state = "Blocked" /\ after.closed /\ after.uncertain
                  ELSE IF State(before.pc).onExhausted = "Pause" /\ before.fenced = 0
                       THEN after.state = "Blocked" /\ after.closed
                       ELSE after.state = "Failed" \/ after.visit # before.visit \/ after.state = "Limit"
      [] OTHER -> TRUE
Publish(e,i,id,v,a,label,d,r) ==
    /\ execution' = e /\ slot' = i /\ node' = id /\ visit' = v
    /\ attempt' = a /\ event' = label /\ detail' = d
    /\ admissible' = ReplyOK(runs[e].lanes[i],r.lanes[i],label,d)
    /\ registered' = IF label = "Signal" THEN
                     LET l == runs[e].lanes[i]
                     IN l.state = "Awaiting" /\ l.visit = v /\ l.pc = id
                        /\ l.child \in {"None","NoticeReady"}
                     ELSE FALSE
    /\ joined' = IF label \in {"Join","JoinFailed"} \/ (label = "Capacity" /\ runs[e].lanes[i].state = "Joining")
                  THEN MergeRows(runs[e],Children(id))
                  ELSE <<>>
    /\ runs' = [runs EXCEPT ![e] = r]
Step(e,i,label,d,r) ==
    LET l == runs[e].lanes[i]
    IN Publish(e,i,l.pc,l.visit,l.attempt,label,d,r)
Fault(e,i,label,d,r) ==
    /\ (FaultLimit = 0 \/ runs[e].faults < FaultLimit)
    /\ Step(e,i,label,d,IF FaultLimit = 0 THEN r ELSE [r EXCEPT !.faults = @ + 1])
Move(r,i,stage) == [r EXCEPT !.lanes[i].state = stage]
Close(r,i) == [r EXCEPT !.lanes[i].state = "Blocked", !.lanes[i].closed = TRUE]
Oversize(r,i) == [Close(r,i) EXCEPT !.lanes[i].uncertain = TRUE]
Go(r,i,target) ==
    LET l == r.lanes[i]
    IN IF r.visited = Len(StateData) THEN Move(r,i,"Limit")
       ELSE [r EXCEPT !.visited = @ + 1,
                      !.lanes[i] = NewLane(target,r.visited+1,l.parent,l.index)]
Finish(r,i) ==
    LET id == r.lanes[i].pc
    IN IF id \in HasNext THEN Go(r,i,State(id).edges[1].target)
       ELSE Move(r,i,"Succeeded")
RecordSuccess(r,i) ==
    [r EXCEPT !.committed = @ \cup {r.lanes[i].pc}, !.lanes[i].uncertain = FALSE]
Accept(r,i) ==
    LET id == r.lanes[i].pc
        after == Finish(RecordSuccess(r,i),i)
    IN IF State(id).kind = "ScheduleWorkflow" /\ after.lanes[i].state = "Ready"
       THEN [after EXCEPT !.lanes[i].child = "Scheduled"] ELSE after

\* Committed tracks task acceptance. A typed refusal or an oversized
\* result may also have performed a write. The app observes both events.
Catches(id) == {k \in DOMAIN State(id).edges : k > 1 \/ id \notin HasNext}
\* No matching edge and a Catch output over capacity both end the lane as
\* Failed. Neither case leaves an operator-resolvable attempt.
Decline(r,i,k) ==
    IF k = 0 THEN Move(r,i,"Failed") ELSE Go(r,i,State(r.lanes[i].pc).edges[k].target)
\* A retry proposes attempt 2. Expiry leaves the saved attempt at 1.
\* A settled error can take its original Catch edge without another call.
Expire(e,i,r,l) ==
    LET prior == [r EXCEPT !.lanes[i].attempt = 1]
    IN IF l.state = "Ready" /\ l.attempt = 1 THEN Fault(e,i,"Expired",0,Move(r,i,"Failed"))
       ELSE IF l.uncertain \/ (State(l.pc).onExhausted = "Pause" /\ l.fenced = 0)
            THEN Fault(e,i,"Expired",0,[Close(prior,i) EXCEPT !.lanes[i].expired = TRUE])
            ELSE \E edge \in {0} \cup Catches(l.pc) :
                     Fault(e,i,"Expired",0,Decline(prior,i,edge))
\* A timeout and a later resolved refusal can each spend a retry before
\* attempt two. Counters start at zero and stop at each literal budget.
CanRetry(l,k) ==
    IF k = 0 THEN FALSE ELSE TL!ToString(l.ruled[k]) # State(l.pc).retries[k].maxRetries
Retry(r,i,k) ==
    IF r.lanes[i].attempt = 2 THEN Move(r,i,"Limit")
    ELSE [r EXCEPT !.lanes[i].state = "RetryWait", !.lanes[i].ruled[k] = @ + 1]
HasDeadline(id) ==
    State(id).safeUntil # "" /\ (State(id).kind = "Local" \/ SafetyByNode[id+1] = "Idempotent")
ErrorResult(e,i,r,label) ==
    LET l == r.lanes[i]
        t == State(l.pc)
        offers == IF HasDeadline(l.pc) THEN BOOLEAN ELSE {TRUE}
    IN \E k \in {0} \cup DOMAIN t.retries, beforeDeadline \in offers :
        IF CanRetry(l,k) /\ ~l.closed /\ beforeDeadline THEN Fault(e,i,label,k,Retry(r,i,k))
        ELSE IF k # 0 /\ t.onExhausted = "Pause"
                /\ ~(label = "ResolvedRefuse" /\ l.expired)
             THEN Fault(e,i,label,k,Move(r,i,"Blocked"))
             ELSE \E edge \in {0} \cup Catches(l.pc) :
                     Fault(e,i,label,k,Decline(r,i,edge))
MarkUnknown(r,i) ==
    [r EXCEPT !.lanes[i].uncertain = SafetyByNode[r.lanes[i].pc+1] # "ReadOnly"]
Unconfirmed(r,i) ==
    LET l == r.lanes[i]
        mode == SafetyByNode[l.pc+1]
        t == State(l.pc)
        uncertain == mode # "ReadOnly"
        marked == MarkUnknown(r,i)
        k == IF t.retries = <<>> THEN 0 ELSE 1
        exhausted == IF uncertain \/ (k # 0 /\ t.onExhausted = "Pause")
                     THEN Move(marked,i,"Blocked") ELSE Move(marked,i,"Failed")
    IN IF CanRetry(l,k) /\ mode # "Reconcile"
       THEN {Retry(marked,i,k)} \cup (IF HasDeadline(l.pc) THEN {exhausted} ELSE {})
       ELSE {exhausted}
Unknown(e,i,r,label) == \E after \in Unconfirmed(r,i) : Fault(e,i,label,0,after)

\* A coordinator notice may be ready before AwaitEvent registers.
\* Publication does not establish that the child's work has completed.
Await(e,i,r,l) ==
    \/ /\ l.state = "Ready"
       /\ Step(e,i,"Await",0,Move(r,i,"Awaiting"))
    \/ /\ l.child = "Scheduled"
       /\ Step(e,i,"NoticeReady",0,[r EXCEPT !.lanes[i].child = "NoticeReady"])
    \/ \E seen \in {0,l.visit} :
         IF l.state = "Awaiting" /\ l.child # "Scheduled" /\ seen = l.visit
         THEN Step(e,i,"Signal",seen,Finish(r,i))
         ELSE Fault(e,i,"SignalRejected",seen,r)

\* Separate physical tickets outlive logical timeout. Reactor addresses
\* instead block the retry until retirement. A saved operation keeps
\* the same transport and visit on retry. Handler futures issue fresh calls.
Ticket(i,l,a) == <<i,l.pc,l.visit,a>>
Dispatch(e,i,r,l) ==
    LET via == State(l.pc).transport
        routes == IF l.via # "" THEN {l.via} ELSE IF via = "Operation"
                  THEN {"Native","Reactor"} ELSE {via}
    IN \E route \in routes :
        Step(e,i,"Call",0,[r EXCEPT !.lanes[i].state = "Calling", !.lanes[i].via = route])
\* Save the continuation before bounding a result that may follow writes.
\* Len(StateData) means the task has no Next edge, including in a branch.
SaveResult(r,i,l,kind) ==
    LET next == IF l.pc \in HasNext THEN State(l.pc).edges[1].target ELSE Len(StateData)
    IN [r EXCEPT !.lanes[i].via = kind, !.lanes[i].savedNext = next]
\* A preparation returning an immediate error retains the reply. A
\* subsequent attempt consumes that reply again without a new dispatch.
Prepare(e,i,r,l,t) ==
    LET fresh == l.attempt = 1 /\ t.transport # "Handler"
        cached(reply) == [r EXCEPT !.lanes[i].via = reply]
    IN \/ /\ l.via \notin {"Refused","Unknown"}
          /\ Dispatch(e,i,r,l)
       \/ /\ fresh
          /\ Step(e,i,"Accept",0,Accept(r,i))
       \/ /\ fresh
          \* No envelope or attempt exists. Generated Catch handles App only.
          /\ Fault(e,i,"Capacity",0,Move(r,i,"Failed"))
       \/ /\ fresh
          /\ Fault(e,i,"StorageLimit",0,Oversize(SaveResult(r,i,l,"Immediate"),i))
       \/ /\ fresh \/ l.via = "Refused"
          /\ ErrorResult(e,i,cached("Refused"),"Refuse")
       \/ /\ fresh \/ l.via = "Unknown"
          /\ Unknown(e,i,cached("Unknown"),"Unknown")
\* Only an authoritative refusal can discard an older unknown effect.
\* It also fences replies through the newest admitted attempt.
ResolveError(e,i,r,l) ==
    /\ l.attempt > l.fenced
    /\ ErrorResult(e,i,[r EXCEPT !.lanes[i].uncertain = FALSE,
                                  !.lanes[i].closed = l.expired,
                                  !.lanes[i].via = IF @ \in {"Unknown","Immediate"} THEN "Refused" ELSE @,
                                  !.lanes[i].fenced = l.attempt],"ResolvedRefuse")
LocalResult(e,i,r,l) ==
    LET saved == SaveResult(r,i,l,"LocalSaved")
        \* A successful enqueue can precede a size failure when the
        \* returned value is packed into the continuation's input type.
        bindings == IF State(l.pc).kind = "ScheduleWorkflow"
                    THEN {l.child,"Scheduled"} ELSE {l.child}
    IN \/ Step(e,i,"Accept",0,Accept(saved,i))
       \/ ErrorResult(e,i,saved,"Refuse")
       \/ \E binding \in bindings :
              Fault(e,i,"StorageLimit",0,[Oversize(saved,i) EXCEPT !.lanes[i].child = binding])
\* Supplying a fitting success consumes the retained continuation. Only
\* actually running ScheduleWorkflow can create a new child binding.
SavedResolution(e,i,r,l) ==
    /\ l.via \in {"LocalSaved","Immediate"} /\ l.attempt > l.fenced
    /\ \/ ResolveError(e,i,r,l)
       \/ LET success == RecordSuccess(r,i)
              after == IF l.savedNext \in Nodes THEN Go(success,i,l.savedNext)
                       ELSE Move(success,i,"Succeeded")
          IN Step(e,i,"Resolve",0,[after EXCEPT !.lanes[i].child = l.child])
Callback(e,i,r,l) ==
    LET known == [r EXCEPT !.lanes[i].uncertain = FALSE]
        old == Ticket(i,l,1)
        current == Ticket(i,l,l.attempt)
    IN \/ Step(e,i,"Accept",l.attempt,Accept(known,i))
       \/ IF l.uncertain THEN Unknown(e,i,r,"UnconfirmedRefuse")
          ELSE ErrorResult(e,i,r,"Refuse")
       \/ ResolveError(e,i,r,l)
       \/ Fault(e,i,"StorageLimit",l.attempt,Oversize(r,i))
       \/ Unknown(e,i,r,"Unknown")
       \/ IF l.via = "Reactor"
          THEN Fault(e,i,"Timeout",0,Move(MarkUnknown(r,i),i,"Addressed"))
          ELSE \/ Fault(e,i,"Timeout",0,Move(MarkUnknown([r EXCEPT !.held = @ \cup {current}],i),i,"Received"))
               \/ Unknown(e,i,r,"Cleanup")
               \/ Fault(e,i,"DoubleTrap",0,Move(r,i,"Stranded"))
       \/ /\ l.via \in {"Handler","Native"} /\ l.attempt = 2 /\ old \in r.held /\ l.fenced = 0
          /\ Step(e,i,"Accept",1,Accept([known EXCEPT !.held = (@ \ {old}) \cup {current}],i))
LateReply(e,i,r,l) ==
    \E a \in 1..Started(l) :
        LET key == Ticket(i,l,a)
            retired == [r EXCEPT !.held = @ \ {key}, !.lanes[i].attempt = Started(l)]
        IN /\ key \in r.held /\ a > l.fenced
           /\ \/ Step(e,i,"Accept",a,Accept(retired,i))
              \/ /\ a = Started(l)
                 /\ ResolveError(e,i,retired,retired.lanes[i])
Retire(e,r) ==
    \E key \in r.held :
        Publish(e,key[1],key[2],key[3],key[4],"Retire",0,[r EXCEPT !.held = @ \ {key}])

\* Fork and join use simultaneous assignment over all direct children.
\* The parent waits even after a failure. The first declared failing
\* index wins independent of the order in which children finish.
Spawn(r,i) ==
    LET ids == Children(r.lanes[i].pc)
        new == {ids[k] : k \in DOMAIN ids}
        lane(j) == LET k == CHOOSE n \in DOMAIN ids : ids[n] = j
                   IN NewLane(j-1,r.visited+k,i,k)
    IN IF r.visited + Len(ids) > Len(StateData) THEN Move(r,i,"Limit")
       ELSE [r EXCEPT !.visited = @ + Len(ids),
            !.lanes = [j \in Slots |-> IF j \in new THEN lane(j)
                        ELSE IF j = i THEN [r.lanes[j] EXCEPT !.state = "Joining"]
                        ELSE r.lanes[j]]]
Unfinished(r,ids) == {k \in DOMAIN ids : r.lanes[ids[k]].state \notin Done}
Errors(r,ids) == {k \in DOMAIN ids : r.lanes[ids[k]].state = "Failed"}
Join(e,i,r,l) ==
    LET ids == Children(l.pc)
        failed == Errors(r,ids)
        first == CHOOSE k \in failed : \A j \in failed : k <= j
        clean == [r EXCEPT !.lanes = [j \in Slots |->
                    IF j \in {ids[k] : k \in DOMAIN ids} THEN IdleLane ELSE r.lanes[j]]]
    IN /\ Unfinished(r,ids) = {}
       /\ IF failed = {}
          THEN \/ Step(e,i,"Join",0,Finish(clean,i))
               \/ Fault(e,i,"Capacity",0,Move(clean,i,"Failed"))
          ELSE Step(e,i,"JoinFailed",first,Move(clean,i,"Failed"))
InWindow(r,l) ==
    IF Window = 0 \/ l.index = 0 THEN TRUE ELSE
        LET ids == Children(r.lanes[l.parent].pc)
        IN FS!Cardinality({k \in Unfinished(r,ids) : k < l.index}) < Window

Start(e,i,r,l,t) ==
    \/ Fault(e,i,"Trap",0,r)
    \/ /\ t.kind \in {"Read","Transform","Choice","Fail","Parallel","Wait"}
       /\ Fault(e,i,"Capacity",0,Move(r,i,"Failed"))
    \/ /\ HasDeadline(l.pc)
       /\ Expire(e,i,r,l)
    \/ CASE t.kind = "Parallel" -> Step(e,i,"Fork",0,Spawn(r,i))
         [] t.kind = "Choice" ->
                \E k \in DOMAIN t.edges : Step(e,i,"Select",k,Go(r,i,t.edges[k].target))
         [] t.kind \in {"Read","Transform"} -> Step(e,i,"Advance",0,Finish(r,i))
         [] t.kind = "Succeed" -> Step(e,i,"Succeed",0,Move(r,i,"Succeeded"))
         [] t.kind = "Fail" -> Step(e,i,"Fail",0,Move(r,i,"Failed"))
         [] t.kind = "Wait" -> Step(e,i,"Wait",0,Move(r,i,"Waiting"))
         [] t.kind = "AwaitEvent" -> Await(e,i,r,l)
         [] t.kind = "Remote" -> Prepare(e,i,r,l,t)
         [] OTHER -> LocalResult(e,i,r,l)
Take(e,i,r) ==
    LET l == r.lanes[i]
        t == State(l.pc)
    IN /\ l.state \notin (Done \cup {"Idle","Limit","Stranded"})
       /\ InWindow(r,l)
       /\ CASE l.state = "Ready" -> Start(e,i,r,l,t) \/ LateReply(e,i,r,l)
            [] l.state = "Joining" -> Join(e,i,r,l)
            [] l.state = "Waiting" -> Step(e,i,"Wake",0,Finish(r,i))
            [] l.state = "Awaiting" -> Await(e,i,r,l)
            [] l.state = "Calling" -> Callback(e,i,r,l)
            [] l.state = "Received" ->
                  \/ \E after \in Unconfirmed(r,i) : Step(e,i,"ConsumeTimeout",0,after)
                  \/ LateReply(e,i,r,l)
            [] l.state = "Addressed" ->
                  \/ Step(e,i,"Release",0,Move(r,i,"Blocked"))
                  \/ Step(e,i,"Accept",l.attempt,Accept(r,i))
                  \/ ResolveError(e,i,r,l)
                  \/ Fault(e,i,"StorageLimit",l.attempt,Oversize(r,i))
            [] l.state = "Blocked" ->
                  \/ SavedResolution(e,i,r,l)
                  \/ /\ t.kind = "Remote" /\ l.via \notin {"","Immediate"} /\ l.attempt > l.fenced
                     /\ (Step(e,i,"Resolve",0,Accept(r,i)) \/ ResolveError(e,i,r,l))
                  \/ LateReply(e,i,r,l)
                  \/ /\ l.attempt = 1 /\ ~l.closed
                     /\ (~l.uncertain \/ SafetyByNode[l.pc+1] = "Idempotent")
                     /\ Step(e,i,"Manual",0,[r EXCEPT !.lanes[i].state = "RetryWait",
                                                  !.lanes[i].ruled = RetryCounts(l.pc)])
            [] l.state = "RetryWait" ->
                  \/ Step(e,i,"Retry",0,[r EXCEPT !.lanes[i].state = "Ready", !.lanes[i].attempt = 2])
                  \/ LateReply(e,i,r,l)
                  \/ /\ HasDeadline(l.pc)
                     /\ Expire(e,i,r,l)
\* Optional fairness projection. A no-op (including a repeated trap with
\* unchanged execution state) does not count as a scheduler advance.
\* This is never conjoined to Spec. The application chooses which steps
\* can fairly be expected, including any separately enabled retirements.
LaneAdvance(e,i) == Take(e,i,runs[e]) /\ runs'[e] # runs[e]
FairLane(e,i) == WF_vars(LaneAdvance(e,i))
Next ==
    \/ \E e \in Executions : (\E i \in Slots : Take(e,i,runs[e])) \/ Retire(e,runs[e])
    \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars

LaneOK(r,i) ==
    LET l == r.lanes[i]
    IN /\ l.pc \in Nodes /\ l.attempt \in 1..2 /\ l.fenced \in 0..l.attempt
       /\ l.state \in (Done \cup {"Ready","Waiting","Awaiting","Joining","Calling",
                            "Addressed","Received","RetryWait","Blocked","Idle","Limit","Stranded"})
       /\ (l.state \in {"Calling","Addressed","Stranded"} => State(l.pc).kind = "Remote")
       /\ (l.state = "Addressed" => l.via = "Reactor" /\ l.uncertain = (SafetyByNode[l.pc+1] # "ReadOnly"))
       /\ (l.closed => l.state \in (Done \cup {"Blocked","Limit"}))
       /\ (l.state = "Calling" => l.via \in {"Handler","Native","Reactor"})
       /\ (l.state = "Joining" =>
             \A k \in DOMAIN Children(l.pc) :
                 LET child == r.lanes[Children(l.pc)[k]]
                 IN child.state # "Idle" /\ child.parent = i /\ child.index = k)
       /\ (l.state # "Idle" /\ i # 0 =>
             r.lanes[l.parent].state = "Joining" /\ Children(r.lanes[l.parent].pc)[l.index] = i)
       /\ (l.state \in {"RetryWait","Ready","Calling"} /\ l.uncertain =>
              SafetyByNode[l.pc+1] = "Idempotent")
       /\ (l.state = "Calling" => Ticket(i,l,l.attempt) \notin r.held)
CompositionOK ==
    /\ execution \in 0..ExecutionCount /\ node \in Nodes
    /\ admissible
    /\ \A e \in Executions :
        LET r == runs[e]
        IN /\ r.committed \subseteq Nodes /\ r.visited \in 1..Len(StateData)
           /\ (FaultLimit # 0 => r.faults <= FaultLimit)
           /\ \A i \in Slots : LaneOK(r,i)
SignalBound == event = "Signal" => registered /\ detail = visit /\ State(node).kind = "AwaitEvent"
\* Compare the successor to the source graph independently of the saved
\* value used to route the operator's success, including in nested slots.
LocalContinuation ==
    event = "Resolve" =>
        LET r == runs[execution]
            l == r.lanes[slot]
        IN /\ node \in r.committed
           /\ IF node \notin HasNext THEN l.state = "Succeeded"
              ELSE \/ l.state = "Limit" /\ r.visited = Len(StateData)
                   \/ l.state = "Ready" /\ l.visit > visit /\ l.pc = State(node).edges[1].target
JoinOrder ==
    (event \in {"Join","JoinFailed"} \/ joined # <<>>) =>
        /\ Len(joined) = Len(Children(node))
        /\ \A k \in DOMAIN joined : joined[k].slot = Children(node)[k]
                  /\ joined[k].index = k /\ joined[k].state \in Done
        /\ IF event # "JoinFailed"
           THEN detail = 0 /\ \A k \in DOMAIN joined : joined[k].state = "Succeeded"
           ELSE detail \in DOMAIN joined /\ joined[detail].state = "Failed"
                /\ \A k \in 1..(detail-1) : joined[k].state = "Succeeded"
NeverComposedProgress == \A e \in Executions : runs[e].lanes = NewExecution.lanes
====
