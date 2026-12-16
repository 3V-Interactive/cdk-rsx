------------------------- MODULE DeliveryCluster --------------------------
EXTENDS Naturals, FiniteSets
IC == INSTANCE ICRules
CONSTANTS Capacity, Bug
VARIABLES jobs, logical, saved, watches, loan, inbox,
          ack, flight, packet, received, units, retry,
          receipts, effects, history, gate, version
vars == <<jobs, logical, saved, watches, loan, inbox,
          ack, flight, packet, received, units, retry,
          receipts, effects, history, gate, version>>

\* Three distinct executions of one operation. Two share a destination
\* and ordered lane. IDs 1,2 go to peer A and ID 3 to peer B.
Keys == 1..3
Peers == 1..2
Peer(i) == IF i = 3 THEN 2 ELSE 1
Lane(p) == {i \in Keys : Peer(i) = p}
Before(i) == {j \in Lane(Peer(i)) : j < i}
Bytes == << <<65,1>>, <<65,2>>, <<66,1>> >>
Owner(i) == <<Peer(i),"ops.remote",i>>
Active == {p \in Peers : flight[p] # 0}
Live(i) == jobs[i] \in {"calling","uncertain"}
Done(i) == jobs[i] \in {"done","late"}
IsSent(i) == ack[Peer(i)] < i /\ i <= flight[Peer(i)]
Pending(p) == {i \in Lane(p) : ack[p] < i /\ jobs[i] # "new"}
Ordered(i) == \A j \in Before(i) : Done(j)
Init ==
    /\ jobs = <<"new","new","new">> /\ logical = 0 /\ loan = FALSE
    /\ saved = << <<>>, <<>>, <<>> >>
    /\ watches = saved /\ inbox = saved
    /\ ack = <<0,0>> /\ flight = <<0,0>> /\ packet = saved
    /\ received = <<FALSE,FALSE>> /\ units = 0 /\ retry = << <<>>, <<>> >>
    /\ receipts = <<0,0,0>> /\ effects = <<0,0,0>>
    /\ history = 0 /\ gate = "open" /\ version = 1

\* Admit in key order. All admitted work may interleave with further
\* admissions, including an admission while a previous callback is pending.
Admit(i) ==
    /\ gate = "open" /\ jobs[i] = "new"
    /\ \A j \in 1..(i-1) : jobs[j] # "new"
    /\ jobs' = [jobs EXCEPT ![i] = "calling"] /\ logical' = logical + 1
    /\ saved' = [saved EXCEPT ![i] = Bytes[i]]
    /\ watches' = [watches EXCEPT ![i] = Owner(i)]
    /\ loan' = IC!EndScope(TRUE, TRUE)
    /\ UNCHANGED <<inbox, ack, flight, packet, received, units, retry,
                    receipts, effects, history, gate, version>>

\* Each lane sends its whole currently queued prefix. Retries may include
\* newer frames. Keys, receiver sequence and saved frame bytes do not change.
Launch(p) ==
    /\ gate = "open" /\ p \notin Active /\ retry[p] = <<>> /\ Pending(p) # {}
    /\ units + 2 <= Capacity \/ Bug = "Overbook"
    /\ LET last == IF 3 \in Pending(p) THEN 3 ELSE IF 2 \in Pending(p) THEN 2 ELSE 1
       IN flight' = [flight EXCEPT ![p] = last]
    /\ packet' = [i \in Keys |-> IF i \notin Pending(p) THEN packet[i]
                    ELSE IF Bug = "EditRetry" /\ receipts[i] # 0 THEN <<99>>
                    ELSE saved[i]]
    /\ loan' = IC!EndScope(TRUE, Bug # "LeakBatchLoan")
    /\ units' = units + 2
    /\ UNCHANGED <<jobs, logical, saved, watches, inbox, ack, received, retry,
                    receipts, effects, history, gate, version>>

Accept(p) ==
    /\ gate = "open" /\ p \in Active /\ ~received[p]
    /\ received' = [received EXCEPT ![p] = TRUE]
    /\ receipts' = [i \in Keys |->
        IF Peer(i) = p /\ IsSent(i) /\ (receipts[i] = 0 \/ Bug = "ForgetPrefix")
        THEN receipts[i] + 1 ELSE receipts[i]]
    \* Ghost history remembers a callback trap after the first effect (1),
    \* acceptance in a larger batch (2), and populated restore (3).
    /\ history' = IF history = 1 /\ p = 1 /\ flight[p] = 2 /\ ack[p] = 0
                  THEN 2 ELSE history
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, inbox, ack, flight,
                    packet, units, retry, effects, gate, version>>

\* The network can lose the acknowledgement, or the IC callback can trap
\* after staging the new watermark. Successful cleanup releases just the
\* physical permit and leaves the original prefix eligible for another send.
Release(old) == <<old[1], units - 2>>
Finish(p,kind) ==
    /\ gate = "open" /\ p \in Active /\ received[p]
    /\ LET success == kind = "ack"
           tentative == <<IF kind = "lost" THEN ack[p] ELSE flight[p], units - 2>>
           base == IF Bug = "KeepTrappedAck" THEN tentative ELSE <<ack[p],units>>
           result == IC!Callback(base, tentative, Release, kind # "trap", TRUE)
       IN /\ ack' = [ack EXCEPT ![p] = result[1]]
          /\ units' = result[2]
          \* Remember the previous watermark to check the rollback independently.
          /\ retry' = [retry EXCEPT ![p] = IF success THEN <<>> ELSE <<kind,ack[p]>>]
    /\ packet' = [i \in Keys |-> IF Peer(i) = p THEN <<>> ELSE packet[i]]
    /\ received' = [received EXCEPT ![p] = FALSE]
    /\ flight' = [flight EXCEPT ![p] = 0]
    /\ history' = IF kind = "trap" /\ p = 1 /\ flight[p] = 1 /\ effects[1] = 1
                  THEN 1 ELSE history
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, inbox,
                    receipts, effects, gate, version>>

RetryTick(p) ==
    /\ gate = "open" /\ retry[p] # <<>>
    /\ retry' = [retry EXCEPT ![p] = <<>>]
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, inbox, ack, flight,
                    packet, received, units, receipts, effects, history, gate, version>>

\* The receiver processes accepted entries in order. Effects and reverse
\* Control frames are distinct from transport acknowledgement. Model only
\* successful, readable replies, delivered in order within a peer lane.
Apply(i) ==
    /\ gate = "open" /\ effects[i] < receipts[i]
    /\ \A j \in Before(i) : effects[j] = 1
    /\ effects' = [effects EXCEPT ![i] = @ + 1]
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, inbox, ack, flight,
                    packet, received, units, retry, receipts, history, gate, version>>
QueueReply(i) ==
    /\ gate = "open" /\ effects[i] = 1 /\ Live(i) /\ inbox[i] = <<>>
    /\ \A j \in Before(i) : Done(j) \/ inbox[j] # <<>>
    /\ inbox' = [inbox EXCEPT ![i] = IF Bug = "CrossRoute" THEN Owner(3) ELSE Owner(i)]
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, ack, flight,
                    packet, received, units, retry, receipts, effects, history, gate, version>>
Complete(i) ==
    /\ gate = "open" /\ Ordered(i) /\ Live(i) /\ inbox[i] = watches[i]
    /\ inbox[i] # <<>>
    /\ logical' = IF jobs[i] = "calling" THEN logical - 1 ELSE logical
    /\ jobs' = [jobs EXCEPT ![i] = IF @ = "calling" THEN "done" ELSE "late"]
    /\ watches' = [watches EXCEPT ![i] = <<>>] /\ inbox' = [inbox EXCEPT ![i] = <<>>]
    /\ UNCHANGED <<saved, loan, ack, flight, packet, received, units, retry,
                    receipts, effects, history, gate, version>>

\* Operation 1 has a finite deadline. Until its positive late reply there
\* is no new business attempt. Transport retries still use the same key.
Deadline ==
    /\ gate = "open" /\ jobs[1] = "calling"
    /\ jobs' = [jobs EXCEPT ![1] = "uncertain"] /\ logical' = logical - 1
    /\ units' = IF Bug = "FreeOnDeadline" /\ IsSent(1) THEN units - 2 ELSE units
    /\ UNCHANGED <<saved, watches, loan, inbox, ack, flight, packet, received,
                    retry, receipts, effects, history, gate, version>>

\* Freeze a reachable V1 cut. No other application message can interrupt
\* the synchronous upgrade. A failed post-upgrade discards the detached
\* watches and changed version together. No synthetic KEEP initial states.
Drained == (\A p \in Peers : Pending(p) = {}) /\ Active = {}
Matched ==
    \A i \in Keys :
        IF Live(i) THEN jobs[i] = "calling" /\ watches[i] = Owner(i) /\ inbox[i] = Owner(i)
        ELSE watches[i] = <<>> /\ inbox[i] = <<>>
Eligible == Drained /\ Matched
Pause ==
    /\ gate = "open" /\ version = 1 /\ jobs[3] # "new"
    /\ gate' = "paused"
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, inbox, ack, flight,
                    packet, received, units, retry, receipts, effects, history, version>>
Upgrade(trap) ==
    /\ gate = "paused"
    /\ LET accepted == Eligible \/ Bug = "UnsafeUpgrade"
           restored == [i \in Keys |-> IF Live(i) THEN Owner(i) ELSE <<>>]
           next == IF trap \/ Bug = "ForgetWatch" THEN << <<>>, <<>>, <<>> >> ELSE restored
           install == IC!Commit(<<version,watches>>, <<2,next>>, accepted,
                               ~trap \/ Bug = "CommitFailedUpgrade")
       IN /\ history' = IF history = 2 /\ accepted /\ ~trap /\ logical = 3 THEN 3 ELSE history
          /\ gate' = IF ~accepted THEN "refused" ELSE IF trap THEN "reverted" ELSE "restored"
          /\ version' = install[1] /\ watches' = install[2]
    /\ UNCHANGED <<jobs, logical, saved, loan, inbox, ack, flight, packet,
                    received, units, retry, receipts, effects>>
Resume ==
    /\ gate \in {"refused","restored","reverted"} /\ gate' = "open"
    /\ UNCHANGED <<jobs, logical, saved, watches, loan, inbox, ack, flight,
                    packet, received, units, retry, receipts, effects, history, version>>
Rest == gate = "open" /\ Drained /\ (\A i \in Keys : Done(i)) /\ UNCHANGED vars
Next ==
    \/ \E i \in Keys : Admit(i) \/ Apply(i) \/ QueueReply(i) \/ Complete(i)
    \/ \E p \in Peers : Launch(p) \/ Accept(p) \/ RetryTick(p)
    \/ \E p \in Peers, k \in {"ack","lost","trap"} : Finish(p,k)
    \/ Deadline \/ Pause \/ (\E t \in BOOLEAN : Upgrade(t)) \/ Resume \/ Rest
Spec == Init /\ [][Next]_vars

ExactBytes ==
    \A i \in Keys :
        /\ saved[i] = IF jobs[i] = "new" THEN <<>> ELSE Bytes[i]
        /\ packet[i] = IF IsSent(i) THEN Bytes[i] ELSE <<>>
ScopeClosed == ~loan
Accounting ==
    /\ logical = Cardinality({i \in Keys : jobs[i] = "calling"})
    /\ units = 2 * Cardinality(Active) /\ units <= Capacity
OrderedOnce ==
    \A i \in Keys :
        /\ receipts[i] <= 1 /\ effects[i] <= receipts[i]
        /\ i <= ack[Peer(i)] => receipts[i] = 1
        /\ Done(i) => effects[i] = 1
AckRetained == \A p \in Peers : retry[p] # <<>> =>
    (Pending(p) # {} /\ ack[p] = retry[p][2] /\ p \notin Active)
SafeUpgrade ==
    /\ gate = "restored" => version = 2 /\ Eligible
    /\ gate \in {"refused", "reverted", "paused"} => version = 1
    /\ gate = "refused" => ~Eligible
    /\ gate = "reverted" => Eligible
Ownership ==
    \A i \in Keys :
        /\ watches[i] = IF Live(i) THEN Owner(i) ELSE <<>>
        /\ inbox[i] # <<>> => inbox[i] = watches[i] /\ effects[i] = 1
        /\ jobs[i] = "uncertain" => watches[i] # <<>>

NeverContended == ~(units = Capacity /\ 1 \in Active /\ 2 \notin Active /\ Pending(2) # {})
NeverConcurrent == units # 4
NeverRegrouped == history # 2
NeverOutOfOrder == ~(Done(3) /\ Live(1) /\ effects[1] = 1)
NeverLostAck == ~(retry[1] = <<"lost",0>> /\ effects[1] = 1 /\ ack[1] = 0 /\ jobs[2] = "new")
NeverReplyBeforeAck == ~(Done(1) /\ IsSent(1) /\ ack[1] = 0)
NeverTimedOutLive == ~(jobs[1] = "uncertain" /\ IsSent(1) /\ units >= 2)
NeverLateReply == ~(jobs[1] = "late" /\ logical = 0)
NeverRefusedLive == ~(gate = "refused" /\ units # 0)
NeverRefusedMissing == ~(gate = "refused" /\ Drained /\ jobs[1] = "calling" /\ inbox[1] = <<>>)
NeverRefusedUncertain == ~(gate = "refused" /\ Drained /\ jobs[1] = "uncertain"
                          /\ (\A i \in Keys : inbox[i] = Owner(i)))
NeverRollback == ~(gate = "reverted" /\ logical = 3)
NeverRestored == ~(gate = "restored" /\ logical = 3)
NeverLateAfterRestore == ~(version = 2 /\ jobs[1] = "late" /\ history = 3)
NeverFullCycle == ~(version = 2 /\ history = 3 /\ gate = "open" /\ (\A i \in Keys : Done(i)))
=============================================================================
