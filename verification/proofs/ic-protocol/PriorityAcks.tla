--------------------------- MODULE PriorityAcks ---------------------------
EXTENDS Naturals, Sequences
IC == INSTANCE ICRules
CONSTANT Bug
VARIABLES issued, queue, ack, cursor, effects, packet, receipt, units, expected, history
vars == <<issued, queue, ack, cursor, effects, packet, receipt, units, expected, history>>

\* Control (1) has first choice of four frame slots. Each lane uses its
\* own sequence numbering. Frame bytes identify both lane and sequence.
Lanes == 1..2
Empty == << <<>>, <<>> >>
Frame(p,i) == <<p, i>>
Pending(p,start,stop) == [i \in 1..(stop-start) |-> Frame(p,start+i)]
Min(a,b) == IF a < b THEN a ELSE b
Max(a,b) == IF a > b THEN a ELSE b
Last(p) == ack[p] + Len(packet[p])
Init ==
    /\ issued = 2 /\ queue = [p \in Lanes |-> Pending(p,0,2)]
    /\ ack = <<0,0>> /\ cursor = ack /\ expected = ack
    /\ effects = << <<0,0,0>>, <<0,0,0>> >>
    /\ packet = Empty /\ receipt = <<>> /\ units = 0 /\ history = 0

\* A concurrent enqueue never changes an owned flight or receipt.
Grow ==
    /\ issued = 2 /\ issued' = 3
    /\ queue' = [p \in Lanes |-> Append(queue[p], Frame(p,3))]
    /\ UNCHANGED <<ack, cursor, effects, packet, receipt, units, expected, history>>
Prepare ==
    /\ packet = Empty /\ queue # Empty
    /\ LET slots == 4 - Len(queue[1])
           prefix == SubSeq(queue[2], 1, Min(slots, Len(queue[2])))
           data == IF Bug = "ReplaceBytes" /\ prefix # <<>> /\ cursor[2] > ack[2]
                   THEN [prefix EXCEPT ![1] = Frame(1,1)] ELSE prefix
       IN packet' = <<queue[1],data>>
    /\ units' = units + 2
    /\ UNCHANGED <<issued, queue, ack, cursor, effects, receipt, expected, history>>

\* Only new frames use admission budget. A shorter duplicate prefix
\* reports at most its own last sequence without rewinding the peer.
Receive(budget) ==
    /\ packet # Empty /\ receipt = <<>>
    /\ LET take(p,n) == Min(n, Max(Last(p),cursor[p]) - cursor[p])
           control == take(1,budget)
           next == <<cursor[1] + control, cursor[2] + take(2,budget-control)>>
           reply == [p \in Lanes |-> Min(next[p],Last(p))]
       IN /\ receipt' = reply
          /\ cursor' = IF Bug = "RewindCursor" THEN reply ELSE next
          /\ effects' = [p \in Lanes |-> [i \in 1..3 |->
              IF i <= reply[p] /\ (i > cursor[p] \/ (Bug = "ApplyDuplicate" /\ i > ack[p]))
              THEN effects[p][i] + 1 ELSE effects[p][i]]]
    /\ UNCHANGED <<issued, queue, ack, packet, units, expected, history>>

\* Callback rollback restores both prefixes and retained frame bytes.
\* Successful cleanup releases just the exchange permit. A lost ACK
\* represents a callback without usable confirmation.
Clean(old) == <<old[1], old[2], 0>>
FinishExchange(how) ==
    /\ receipt # <<>>
    /\ LET target == CASE how = "lost" -> ack
                      [] Bug = "WholeFlight" -> <<Last(1), Last(2)>>
                      [] Bug = "MixLanes" -> <<receipt[1], Max(ack[2],receipt[1])>>
                      [] OTHER -> receipt
           rest == [p \in Lanes |-> SubSeq(queue[p],target[p]-ack[p]+1, Len(queue[p]))]
           plan == <<target,rest,0>>
           initial == IF Bug = "CommitAckOnTrap" THEN plan ELSE <<ack,queue,units>>
           result == IC!Callback(initial, plan, Clean, how # "trap", TRUE)
       IN /\ ack' = result[1] /\ queue' = result[2]
          /\ units' = IF Bug = "LeakOnLoss" /\ how = "lost" THEN units ELSE result[3]
    /\ expected' = IF how = "ack" THEN receipt ELSE ack
    /\ history' = CASE how = "lost" /\ issued = 3 /\ receipt = <<2,2>>
                        /\ ack = <<0,0>> /\ Last(1) = 2 -> 1
                     [] history = 1 /\ how = "ack" /\ receipt = <<2,1>>
                        /\ ack = <<0,0>> /\ Last(1) = 3 -> 2
                     [] history = 2 /\ how = "ack" /\ receipt = <<3,3>> -> 3
                     [] how = "trap" /\ receipt = <<2,1>> /\ ack = <<0,0>> -> 4
                     [] OTHER -> history
    /\ packet' = Empty /\ receipt' = <<>>
    /\ UNCHANGED <<issued, cursor, effects>>

Rest == UNCHANGED vars
Next ==
    \/ Grow \/ Prepare \/ (\E n \in 0..4 : Receive(n))
    \/ (\E how \in {"ack","lost","trap"} : FinishExchange(how)) \/ Rest
Spec == Init /\ [][Next]_vars

LanePrefixes == ack = expected
SavedBytes ==
    /\ Len(packet[1]) + Len(packet[2]) <= 4
    /\ \A p \in Lanes :
        /\ queue[p] = Pending(p,ack[p],issued)
        /\ packet[p] = Pending(p,ack[p],Last(p))
        /\ Last(p) <= issued
LaneEffects ==
    \A p \in Lanes :
        /\ ack[p] <= cursor[p] /\ cursor[p] <= issued
        /\ \A i \in 1..3 : effects[p][i] = (IF i <= cursor[p] THEN 1 ELSE 0)
LaneReply ==
    receipt # <<>> => (\A p \in Lanes : receipt[p] = Min(Last(p),cursor[p]))
OneExchange == units = (IF packet = Empty THEN 0 ELSE 2)
NeverShorterRetry == ~(history = 2 /\ ack = <<2,1>> /\ cursor = <<2,2>>)
NeverMixedDrain == ~(history = 3 /\ queue = Empty /\ units = 0)
NeverPartialTrap == ~(history = 4 /\ ack = <<0,0>> /\ cursor = <<2,1>> /\ units = 0)
=============================================================================
