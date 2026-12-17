
\* After a successful fork, one slot per branch and a dormant continuation
\* in the last slot. The generator emits Next first, then Branches in order.
FS == INSTANCE FiniteSets
Nodes == 0..(Len(StateData) - 1)
State(id) == StateData[id + 1]
Root == CHOOSE id \in Nodes : State(id).name = StartAt
Continuation == Len(State(Root).edges)
Branches == 1..(Continuation - 1)
Slots == 1..Continuation
Entry(i) == State(Root).edges[IF i = Continuation THEN 1 ELSE i + 1].target
Successor(id) == State(id).edges[1].target

VARIABLES node, phase, cursor, progress, committed, remaining, joined, rejected
vars == <<node, phase, cursor, progress, committed, remaining, joined, rejected>>
Task(i) == State(cursor[i])
Safety(i) == SafetyByNode[cursor[i] + 1]
Committed(name) == \E id \in committed : State(id).name = name
Failed == {i \in Branches : progress[i] = "Failed"}
Settled == {i \in Branches : progress[i] \in {"Done", "Failed"}}
Active == IF phase = "Joining" THEN Branches ELSE IF phase = "Continuing" THEN {Continuation} ELSE {}
Init ==
    /\ node = Root /\ phase = "Joining"
    /\ cursor = [i \in Slots |-> Entry(i)]
    /\ progress = [i \in Slots |-> "Ready"]
    /\ committed = {} /\ remaining = FS!Cardinality(Branches)
    /\ joined = <<>> /\ rejected = 0

\* A remote dispatch represents one saved request for the task at cursor[i].
\* Calling and Retrying both permit other slots to advance. Retrying collapses
\* schedule, delay and accepted redispatch with the same task and request.
Dispatch(i) ==
    /\ progress[i] = "Ready" /\ Task(i).kind = "Remote"
    /\ progress' = [progress EXCEPT ![i] = "Calling"]
    /\ UNCHANGED <<cursor, phase, committed, remaining>>
Accept(i) ==
    /\ committed' = committed \cup {cursor[i]}
    /\ cursor' = [cursor EXCEPT ![i] = Successor(cursor[i])]
    /\ progress' = [progress EXCEPT ![i] = "Ready"]
    /\ UNCHANGED <<phase, remaining>>
Complete(i, success) ==
    /\ progress' = [progress EXCEPT ![i] = IF success THEN "Done" ELSE "Failed"]
    /\ remaining' = IF i = Continuation THEN remaining ELSE remaining - 1
    /\ phase' = IF i # Continuation THEN phase ELSE IF success THEN "Succeeded" ELSE "Failed"
    /\ UNCHANGED <<cursor, committed>>
Block(i, uncertain) ==
    /\ progress' = [progress EXCEPT ![i] = IF uncertain THEN "Uncertain" ELSE "Paused"]
    /\ phase' = IF i = Continuation THEN "Blocked" ELSE phase
    /\ UNCHANGED <<cursor, committed, remaining>>

\* Typed errors may match the rule or miss it. Unknown always selects
\* the first rule if present. A mutating Unknown cannot become a completed
\* failure, even with OnExhausted = Fail. Assume an open replay deadline.
Reject(i, unknown) ==
    LET uncertain == unknown /\ Safety(i) # "ReadOnly"
    IN IF Task(i).automatic = "enabled" /\ progress[i] # "Retrying"
          /\ ~(uncertain /\ Safety(i) = "Reconcile")
       THEN /\ progress' = [progress EXCEPT ![i] = "Retrying"]
            /\ UNCHANGED <<cursor, phase, committed, remaining>>
       ELSE IF uncertain \/ (Task(i).retries # <<>> /\ Task(i).onExhausted = "Pause")
            THEN Block(i, uncertain) ELSE Complete(i, FALSE)
Result(i) ==
    /\ (progress[i] \in {"Calling", "Retrying"} \/ (progress[i] = "Ready" /\ Task(i).kind = "Local"))
    /\ \/ Accept(i)
       \/ Complete(i, FALSE) \* unmatched, definitive application error
       \/ Task(i).retries # <<>> /\ Reject(i, FALSE)
       \/ Task(i).kind = "Remote" /\ Reject(i, TRUE)
Step(i) ==
    /\ node' = cursor[i]
    /\ UNCHANGED <<joined, rejected>>
    /\ \/ Dispatch(i)
       \/ Result(i)
       \/ progress[i] = "Ready" /\ Task(i).kind = "Succeed" /\ Complete(i, TRUE)

\* Each slot retains its terminal state id as the symbolic result. A join
\* folds these tokens in declaration order or propagates the first error.
Collect(bug) ==
    /\ phase = "Joining" /\ (remaining = 0 \/ (bug = "Early" /\ remaining = 1))
    /\ node' = Root
    /\ IF Failed = {} \/ bug = "Ignore"
       THEN /\ phase' = "Continuing" /\ rejected' = 0
            /\ joined' = [i \in Branches |-> cursor[IF bug = "Reverse" THEN Continuation - i ELSE i]]
       ELSE /\ phase' = "Failed" /\ joined' = <<>>
            /\ rejected' = CHOOSE i \in Failed : \A j \in Failed :
                  IF bug = "Last" THEN i >= j ELSE i <= j
    /\ UNCHANGED <<cursor, progress, committed, remaining>>
Rest ==
    /\ (Active = {} \/ (phase = "Joining" /\ remaining > 0
           /\ \A i \in Branches \ Settled : progress[i] \in {"Uncertain", "Paused"}))
    /\ UNCHANGED vars
Next(bug) == (\E i \in Active : Step(i)) \/ Collect(bug) \/ Rest
Spec == Init /\ [][Next("None")]_vars
EarlyJoinSpec == Init /\ [][Next("Early")]_vars
IgnoreFailureSpec == Init /\ [][Next("Ignore")]_vars
ReverseMergeSpec == Init /\ [][Next("Reverse")]_vars
LastFailureSpec == Init /\ [][Next("Last")]_vars

TypeOK ==
    /\ node \in Nodes /\ State(node).id = node /\ State(Root).kind = "Parallel"
    /\ phase \in {"Joining", "Continuing", "Failed", "Blocked", "Succeeded"}
    /\ committed \subseteq Nodes /\ cursor \in [Slots -> Nodes]
    /\ progress \in [Slots -> {"Ready", "Calling", "Retrying", "Uncertain", "Paused", "Done", "Failed"}]
    /\ remaining = FS!Cardinality(Branches \ Settled)
    /\ \A i \in Branches : (progress[i] = "Done" => Entry(i) \in committed)
Dormant ==
    /\ joined = <<>> /\ cursor[Continuation] = Entry(Continuation)
    /\ progress[Continuation] = "Ready"
WaitForAll == Settled # Branches => phase = "Joining" /\ Dormant
SuccessfulMerge == Failed # {} => Dormant /\ phase \in {"Joining", "Failed"}
SourceOrder == joined # <<>> => joined = [i \in Branches |-> Successor(Entry(i))]
FirstFailure ==
    (phase = "Failed" /\ joined = <<>>) =>
        rejected \in Failed /\ (\A i \in Failed : rejected <= i)

NeverParallelSuccess == phase # "Succeeded"
NeverParallelFailure == ~(phase = "Failed" /\ rejected = 1 /\ FS!Cardinality(Failed) >= 2)
NeverParallelReordered ==
    ~(phase = "Joining" /\ remaining = 0 /\ Failed = {} /\ node = Successor(Entry(1)))
NeverParallelOverlap == FS!Cardinality({i \in Branches : progress[i] = "Calling"}) < 2
NeverParallelRetry == ~(\E i \in Slots : progress[i] = "Retrying")
NeverParallelBlocked ==
    ~(\E i \in Slots : progress[i] = "Uncertain" /\ Safety(i) \in {"Idempotent", "Reconcile"})
====
