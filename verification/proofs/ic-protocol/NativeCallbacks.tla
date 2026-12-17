--------------------------- MODULE NativeCallbacks ---------------------------
EXTENDS Naturals, FiniteSets
IC == INSTANCE ICRules
CONSTANT Bug
VARIABLES mode, attempt, net, effects, phase, answer, marker, logical, units,
          stage, winner, ownerWrite, published, gate, other
vars == <<mode, attempt, net, effects, phase, answer, marker, logical, units,
          stage, winner, ownerWrite, published, gate, other>>

\* One saved operation. Reconcile has one physical ticket and a queued
\* competitor. Idempotent can start a second ticket after the first times
\* out. The fixture peer retains the one exact receipt for both attempts.
Limit == IF mode = "Reconcile" THEN 1 ELSE 2
Tickets == 1..2
Idle == stage = <<>>
Image == <<phase, answer, marker, logical, units>>
Install(x) ==
    /\ phase' = x[1] /\ answer' = x[2] /\ marker' = x[3]
    /\ logical' = x[4] /\ units' = x[5]
Init ==
    /\ mode \in {"Reconcile", "Idempotent"}
    /\ attempt = 0 /\ net = <<"new","new">> /\ effects = 0
    /\ phase = "ready" /\ answer = 0 /\ marker = FALSE /\ logical = 0 /\ units = 0
    /\ stage = <<>> /\ winner = 0 /\ ownerWrite = FALSE /\ published = 0
    /\ gate = <<>> /\ other = "new"

Launch ==
    /\ Idle /\ phase \in {"ready", "blocked"}
    /\ attempt < Limit \/ (Bug = "RetrySkipped" /\ mode = "Reconcile" /\ attempt = 1 /\ net[1] = "skipped")
    /\ attempt' = attempt + 1 /\ net' = [net EXCEPT ![attempt'] = "sent"]
    /\ phase' = "calling" /\ logical' = 1 /\ units' = units + 2
    /\ UNCHANGED <<mode, effects, answer, marker, stage, winner, ownerWrite, published, gate, other>>
PeerCommit(i) ==
    /\ Idle /\ net[i] = "sent" /\ net' = [net EXCEPT ![i] = "reply"]
    /\ effects' = IC!Commit(effects, 1, TRUE, TRUE)
    /\ UNCHANGED <<mode, attempt, phase, answer, marker, logical, units,
                    stage, winner, ownerWrite, published, gate, other>>
Deadline ==
    /\ Idle /\ phase = "calling" /\ phase' = "blocked" /\ logical' = 0
    /\ UNCHANGED <<mode, attempt, net, effects, answer, marker, units,
                    stage, winner, ownerWrite, published, gate, other>>

\* Mapping and capture are internal steps of one callback. The application
\* may reenter before capture. No other IC message interleaves. "owner"
\* deliberately writes from the losing mapper after a winner was saved.
MapReply(i,kind) ==
    /\ Idle /\ net[i] = "reply" /\ phase # "done"
    /\ CASE kind = "inner" -> answer = 0 /\ i = attempt
         [] kind = "owner" -> answer # 0
         [] OTHER -> TRUE
    /\ LET tentative == CASE kind = "inner" -> <<"received",88,marker,0,units>>
                          [] kind = "owner" \/ Bug = "Impure" -> [Image EXCEPT ![3] = TRUE]
                          [] OTHER -> Image
       IN stage' = <<i,kind,"mapped",tentative>>
    /\ UNCHANGED <<mode, attempt, net, effects, phase, answer, marker, logical,
                    units, winner, ownerWrite, published, gate, other>>
Value(i) == IF i = 1 THEN 42 ELSE 77
Capture ==
    /\ ~Idle /\ stage[3] = "mapped"
    /\ LET t == stage[4]
           next == IF t[2] = 0 \/ Bug = "OverwriteWinner"
                   THEN <<"received",Value(stage[1]),t[3],0,units>>
                   ELSE IF Bug = "UndoLosingMapper" THEN [t EXCEPT ![3] = marker] ELSE t
       IN stage' = [stage EXCEPT ![3] = "captured", ![4] = next]
    /\ UNCHANGED <<mode, attempt, net, effects, phase, answer, marker, logical,
                    units, winner, ownerWrite, published, gate, other>>

\* A successful cleanup reports Unknown on the current call and releases
\* only its ticket. A stale negative cannot erase a later answer. The
\* blocked state abstracts consumption of the failure with no automatic retry.
Release(x) == [x EXCEPT ![5] = @ - 2]
Cleanup(x) ==
    IF stage[1] = attempt /\ x[1] = "calling"
    THEN <<"blocked",0,x[3],0,x[5]-2>>
    ELSE Release(x)
FinishCallback(how) ==
    /\ ~Idle /\ stage[3] = "captured"
    /\ LET returned == how = "returned"
           old == IF Bug = "CommitTrappedMapper" THEN stage[4] ELSE Image
           result == IC!HandleResponse(old, Release(stage[4]), Cleanup,
                                       TRUE, returned, how = "cleaned")
       IN /\ Install(result)
          /\ net' = [net EXCEPT ![stage[1]] =
                 IF how = "cleaned" /\ stage[2] = "inner" THEN "innerCleaned" ELSE how]
          /\ winner' = IF winner # 0 \/ ~returned THEN winner
                       ELSE IF stage[2] = "inner" THEN 88 ELSE Value(stage[1])
          /\ ownerWrite' = (ownerWrite \/ (returned /\ stage[2] = "owner"))
    /\ stage' = <<>>
    /\ UNCHANGED <<mode, attempt, effects, published, gate, other>>

\* Once consumed without execution the system owes no callback. Neither
\* the mapper nor the physical exit can subsequently run on this ticket.
SkipResponse(i) ==
    /\ Idle /\ net[i] = "reply" /\ net' = [net EXCEPT ![i] = "skipped"]
    /\ Install(IC!HandleResponse(Image, Release(Image), Release,
                                  Bug = "ExitOnSkip", FALSE, TRUE))
    /\ UNCHANGED <<mode, attempt, effects, stage, winner, ownerWrite, published, gate, other>>
Reconcile ==
    /\ Idle /\ phase = "blocked" /\ mode = "Reconcile" /\ effects = 1
    /\ phase' = "received" /\ answer' = 77 /\ winner' = 77
    /\ units' = IF Bug = "ResolveReleases" THEN 0 ELSE units
    /\ UNCHANGED <<mode, attempt, net, effects, marker, logical,
                    stage, ownerWrite, published, gate, other>>
Consume ==
    /\ Idle /\ phase = "received" /\ phase' = "done" /\ published' = answer
    /\ UNCHANGED <<mode, attempt, net, effects, answer, marker, logical,
                    units, stage, winner, ownerWrite, gate, other>>
LateExit(i) ==
    /\ Idle /\ net[i] = "reply" /\ phase = "done"
    /\ net' = [net EXCEPT ![i] = "late"] /\ units' = units - 2
    /\ UNCHANGED <<mode, attempt, effects, phase, answer, marker, logical,
                    stage, winner, ownerWrite, published, gate, other>>

\* Probe a drained logical operation, then try the only competing dispatch.
\* Keep the occupancy at the instant KEEP was checked, even if a delayed
\* callback later runs. Stop at the competitor's first successful launch.
ProbeKeep ==
    /\ Idle /\ mode = "Reconcile" /\ phase = "done" /\ gate = <<>>
    /\ gate' = <<units = 0 \/ Bug = "LogicalKeep", units>>
    /\ UNCHANGED <<mode, attempt, net, effects, phase, answer, marker, logical,
                    units, stage, winner, ownerWrite, published, other>>
Compete ==
    /\ Idle /\ gate # <<>> /\ other \in {"new","queued"}
    /\ other = "new" \/ units = 0
    /\ LET available == units = 0 \/ Bug = "LogicalCapacity"
       IN /\ other' = IF ~available THEN "queued" ELSE IF other = "queued" THEN "awoken" ELSE "started"
          /\ units' = IF available THEN units + 2 ELSE units
    /\ UNCHANGED <<mode, attempt, net, effects, phase, answer, marker, logical,
                    stage, winner, ownerWrite, published, gate>>

Rest == UNCHANGED vars
Next ==
    \/ Launch \/ Deadline \/ Reconcile \/ Consume \/ ProbeKeep \/ Compete
    \/ \E i \in Tickets : PeerCommit(i) \/ LateExit(i) \/ SkipResponse(i)
    \/ \E i \in Tickets, k \in {"pure","owner","inner"} : MapReply(i,k)
    \/ Capture \/ (\E how \in {"returned","cleaned","stranded"} : FinishCallback(how))
    \/ Rest
Spec == Init /\ [][Next]_vars

Started == other \in {"started","awoken"}
Outstanding == {i \in Tickets : net[i] \in {"sent","reply","skipped","stranded"}}
AttemptLimit == attempt <= Limit
PhysicalSlots ==
    /\ units = 2 * Cardinality(Outstanding) + (IF Started THEN 2 ELSE 0)
    /\ units <= 2 * Limit
    /\ logical = (IF phase = "calling" THEN 1 ELSE 0)
KeepGate == gate = <<>> \/ gate[1] = (gate[2] = 0)
OneWinner ==
    /\ answer = winner
    /\ (winner # 0) = (phase \in {"received","done"})
    /\ published = (IF phase = "done" THEN winner ELSE 0)
    /\ winner # 0 => effects = 1
MapperCommit == marker = ownerWrite
Stuck == mode = "Reconcile" /\ net[1] = "skipped" /\ other = "queued" /\ units = 2
NeverStuck == ~Stuck
NeverDelayedWake == other # "awoken"
NeverInnerWins == ~(phase = "done" /\ published = 88)
NeverLosingEffect == ~(phase = "done" /\ marker /\ published = 77 /\ net = <<"returned","returned">>)
NeverOldWins == ~(phase = "done" /\ published = 42 /\ attempt = 2 /\ units = 0)
NeverDiscardedInner == ~(phase = "blocked" /\ net[1] = "innerCleaned" /\ winner = 0)

FairSpec == Spec /\ WF_vars(Compete)
AvailableProgress == (other = "queued" /\ units = 0) ~> Started
SkippedDrain == Stuck ~> (units = 0)
=============================================================================
