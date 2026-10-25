----------------------------- MODULE Scheduler -----------------------------
EXTENDS Naturals, FiniteSets

\* One local work quantum per pump models a cooperative batch boundary.
\* The implementation rotates after at most 32 synchronous commands; this
\* model abstracts the batch and does not claim command-by-command priority.
\* Jobs 1/2/3 have Control/Maintenance/Interactive priority, respectively.
\* Only eligible jobs compete; work is finite in the liveness configuration.
CONSTANTS IgnorePriority, DuplicateImmediateWake, ResetDeadlineOnUpgrade
Jobs == 1..3
Priority(j) == IF j = 1 THEN 1 ELSE IF j = 3 THEN 2 ELSE 3
Due(j) == IF j = 1 THEN 3 ELSE IF j = 3 THEN 2 ELSE 0
Horizon == 3
NoDeadline == 7

VARIABLES now, done, deadlines, immediate, timer, upgraded,
          lastChosen, lastEligible
vars == <<now, done, deadlines, immediate, timer, upgraded,
          lastChosen, lastEligible>>

Ready == {j \in Jobs \ done : deadlines[j] <= now}
Future == {deadlines[j] : j \in {k \in Jobs \ done : deadlines[k] > now}}
Earliest(future) == IF future = {} THEN NoDeadline
                   ELSE CHOOSE d \in future : \A other \in future : d <= other
Arm == IF DuplicateImmediateWake /\ immediate > 0 THEN 2 ELSE 1

Init ==
  /\ now = 0 /\ done = {}
  /\ deadlines = [j \in Jobs |-> Due(j)]
  /\ immediate = 1 /\ timer = 2 /\ upgraded = FALSE
  /\ lastChosen = 0 /\ lastEligible = {}

AdvanceClock == /\ now < Horizon
                /\ now' = now + 1
                /\ UNCHANGED <<done, deadlines, immediate, timer, upgraded,
                                lastChosen, lastEligible>>

Notify == /\ Ready # {}
          /\ immediate' = Arm
          /\ UNCHANGED <<now, done, deadlines, timer, upgraded,
                          lastChosen, lastEligible>>

DeadlineFires == /\ timer <= now
                 /\ immediate' = IF Ready # {} THEN Arm ELSE immediate
                 /\ timer' = Earliest(Future)
                 /\ UNCHANGED <<now, done, deadlines, upgraded,
                                 lastChosen, lastEligible>>

Pump(j) ==
  /\ immediate > 0 /\ j \in Ready
  /\ IgnorePriority \/ (\A other \in Ready : Priority(j) <= Priority(other))
  /\ done' = done \cup {j}
  /\ immediate' = IF Ready \ {j} = {} THEN 0 ELSE 1
  /\ lastChosen' = j /\ lastEligible' = Ready
  /\ UNCHANGED <<now, deadlines, timer, upgraded>>

Upgrade ==
  /\ ~upgraded
  /\ upgraded' = TRUE
  /\ deadlines' = IF ResetDeadlineOnUpgrade
                   THEN [j \in Jobs |-> Due(j) + now] ELSE deadlines
  /\ LET ready == {j \in Jobs \ done : deadlines'[j] <= now}
         future == {deadlines'[j] : j \in {k \in Jobs \ done : deadlines'[k] > now}}
     IN /\ immediate' = IF ready # {} THEN 1 ELSE 0
        /\ timer' = Earliest(future)
  /\ UNCHANGED <<now, done, lastChosen, lastEligible>>

Next == AdvanceClock \/ Notify \/ DeadlineFires \/ Upgrade
        \/ (\E j \in Jobs : Pump(j))
Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ WF_vars(AdvanceClock) /\ WF_vars(DeadlineFires)
                /\ WF_vars(\E j \in Jobs : Pump(j))

TypeOK == /\ now \in 0..Horizon /\ done \subseteq Jobs
          /\ deadlines \in [Jobs -> 0..6] /\ immediate \in 0..2
          /\ timer \in 0..7 /\ upgraded \in BOOLEAN
          /\ lastChosen \in 0..3 /\ lastEligible \subseteq Jobs
PriorityRespected == lastChosen = 0 \/
  (\A other \in lastEligible : Priority(lastChosen) <= Priority(other))
ImmediateCoalesced == immediate <= 1
AbsoluteDeadlines == deadlines = [j \in Jobs |-> Due(j)]
ReadyHasWake == Ready # {} => (immediate > 0 \/ timer <= now)
EventuallyDone == <> (done = Jobs)
=============================================================================
