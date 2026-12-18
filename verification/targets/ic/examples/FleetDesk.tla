---------------------------- MODULE FleetDesk -----------------------------
EXTENDS Integers, Sequences, TLC
LOCAL M == INSTANCE ICManagement
LOCAL O == INSTANCE ICObservations
CONSTANT Fault
VARIABLES phase, row
vars == <<phase, row>>

\* Supervisor 1, worker 2, deleted 3 and another worker 4.
\* Principals 7,8 live on b and 11,12 are users.
Home == O!View("a", {1,7,11}, {1,2,4})
Worker == M!Target(2, "a", M!Policy({4,8,12}, Home.admins, {}, TRUE), 100)
Probe(mode, who, source, valid, subnet) ==
    LET origin == IF Fault = "ForeignComposite" /\ mode = "composite" THEN "query" ELSE mode
        c == O!Caller(origin, who, source)
        allowed(m) == O!Allowed(Home, c, m, valid \/ Fault = "IgnoreDecode", Worker,
                                IF Fault = "Misroute" THEN "a" ELSE subnet)
        methods == {m \in O!Methods : allowed(m)}
        extra == IF Fault = "PublicStatus" /\ M!CanRead(Worker, who) /\ valid /\ mode = "canister"
                 THEN {"canister_metrics"} ELSE {}
        list == IF Fault = "ListAsController" /\ who = 4 /\ valid /\ mode = "canister"
                THEN {"list_canisters"} ELSE {}
    IN [mode |-> mode, who |-> who, source |-> source, valid |-> valid, subnet |-> subnet,
        methods |-> methods \cup extra \cup list]

\* At execution height 20, count and net are from 19, bytes from 10.
\* A refund decreases net consumption. The management response keeps the
\* old gauge even for a hypothetical V30 certified tree.
Old == O!Close(19, 3, 2, 8, 9, 9, 4, 1000000)
New == O!Close(20, Old.bytes, 3, 10, 7, 11, 5, 1000001)
Report(version, remote, late) ==
    LET prior == O!Metrics(Old)
        latest == O!Metrics(New)
        tree == O!TreeCycles(New, version)
        delivered == IF late THEN prior ELSE latest
        h == IF late THEN latest.height ELSE prior.height
        ok == O!Accept("a", IF Fault = "ForgetHeight" THEN 0 ELSE h,
                       IF remote /\ Fault # "CompareAcross" THEN "b" ELSE "a", delivered)
    IN [version |-> version, remote |-> remote, late |-> late, accepted |-> ok,
        tree |-> tree, count |-> prior.count,
        bytes |-> IF Fault = "AttachLiveBytes" THEN latest.bytes ELSE prior.bytes,
        oldNet |-> prior.consumed, net |-> IF Fault = "TreeAsNet" THEN tree ELSE latest.consumed,
        millions |-> IF Fault = "Truncate" THEN New.instructions \div 1000000 ELSE latest.millions]

\* Day 1 is evicted. Node n has a gap at 59 and reappears on day 60.
Daily(t) == O!Sample(t, [n |-> O!Counts(t,0)])
Prior == O!Rollover([i \in 1..58 |-> Daily(i)],
                     O!Sample(59, Daily(58).nodes), O!Sample(60, [n |-> O!Counts(1,0)]))
Days == O!Rollover(SubSeq(Prior, 1, 59), Prior[60], O!Sample(61, [n |-> O!Counts(0,1)]))
Window(since) ==
    LET days == O!History(Days, IF Fault = "Exclusive" THEN since+1 ELSE since)
        shown == IF Fault = "Running" /\ since <= 61 THEN Append(days, Days[60]) ELSE days
        work == IF Fault = "BridgeGap" THEN Days[59].nodes.n.proposed - Days[57].nodes.n.proposed
                ELSE O!Delta(Days[57], Days[58], "n").proposed + O!Delta(Days[58], Days[59], "n").proposed
    IN [since |-> since, count |-> Len(shown), first |-> IF Len(shown) = 0 THEN 0 ELSE shown[1].time,
        work |-> work]

\* A healthy-looking worker is a candidate. Until the owner applies
\* the reservation, another job can take the slot or revoke the lease.
\* Neither action requires a registry change. One metric is sampled.
Poll ==
    LET ranges == O!Ranges(IF Fault = "FillGap" THEN [Home EXCEPT !.hosted = 1..4] ELSE Home)
        member(i) == IF Fault = "HalfOpen" THEN \E r \in ranges : r.start <= i /\ i < r.end
                     ELSE O!Member(ranges, i)
    IN [known |-> {i \in 1..4 : member(i)}, info |-> O!Info("v1", 4), metrics |-> O!Canister([instructions |-> 3]),
        free |-> TRUE, lease |-> TRUE, granted |-> FALSE]
Reserve(s) ==
    LET same == O!Info("v1", 4) = s.info
        capacity == s.free \/ (Fault = "RelyOnCounter" /\ s.metrics.instructions = 3)
        authority == s.lease \/ (Fault = "TrustRegistry" /\ same)
    IN [s EXCEPT !.granted = (2 \in s.known /\ capacity /\ authority)]

Init == /\ phase = "start" /\ row = <<>>
Next ==
    \/ /\ phase = "start" /\ phase' = "check"
       /\ \E mode \in {"canister","composite","query","ingress"}, who \in {1,2,4,7,8,11,12},
             source, sub \in {"a","b"}, valid \in BOOLEAN :
               /\ IF mode \in {"query","ingress"}
                  THEN who \in {11,12} /\ source = "a"
                  ELSE IF source = "a" THEN who \in {1,2,4} ELSE who \in {7,8}
               /\ row' = Probe(mode, who, source, valid, sub)
    \/ /\ phase = "start" /\ phase' = "report"
       /\ \E version \in {29,30}, remote, late \in BOOLEAN : row' = Report(version, remote, late)
    \/ /\ phase = "start" /\ phase' = "history"
       /\ \E since \in {0,2,59,60,61} : row' = Window(since)
    \/ /\ phase = "start" /\ phase' = "sample" /\ row' = Poll
    \/ /\ phase = "sample" /\ phase' = "changed"
       /\ \E free, lease \in BOOLEAN : row' = [row EXCEPT !.free = free, !.lease = lease]
    \/ /\ phase = "changed" /\ phase' = "decision" /\ row' = Reserve(row)
    \/ /\ phase \in {"check","history","report","decision"} /\ UNCHANGED vars

Access == phase = "check" =>
    LET local == row.source = "a"
        owner == row.who \in {1,4,7,8,11,12}
        can == row.mode = "canister"
        list == row.who \in {1,7,11} /\ (row.mode = "query" \/ (local /\ row.mode \in {"canister","composite"}))
        metrics == owner /\ (row.mode # "composite" \/ local)
    IN /\ ("list_canisters" \in row.methods) = (row.valid /\ list)
       /\ ("canister_metrics" \in row.methods) = (row.valid /\ metrics)
       /\ \A m \in {"node_metrics_history","subnet_metrics","subnet_info"} :
              (m \in row.methods) = (row.valid /\ can /\ row.subnet = "a")
Route == phase = "report" => row.accepted = (~row.remote /\ ~row.late)
Lag == phase = "report" => row.count = 2 /\ row.bytes = 3 /\ row.millions = 2
Refund == phase = "report" =>
    row.net = 7 /\ row.net < row.oldNet /\ row.tree = (IF row.version = 29 THEN 7 ELSE 11)
Samples == phase = "history" =>
    /\ row.count = (IF row.since <= 2 THEN 59 ELSE 61-row.since)
    /\ row.first = (IF row.since <= 2 THEN 2 ELSE IF row.since = 61 THEN 0 ELSE row.since)
    /\ row.work = 1
    /\ Days[58].nodes = <<>> /\ Days[59].nodes.n = O!Counts(1,0)
    /\ Days[60].nodes.n = O!Counts(1,1)
Roster == phase = "sample" => row.known = {1,2,4}
Lease == phase = "decision" => row.granted = (row.free /\ row.lease)

NeverLocal == ~(phase = "check" /\ row.mode = "composite" /\ row.methods = {"canister_metrics","list_canisters"})
NeverRemote == ~(phase = "check" /\ row.mode = "canister" /\ row.source = "b" /\ row.who = 7
                 /\ "subnet_info" \in row.methods /\ "list_canisters" \notin row.methods)
NeverOnlyController == ~(phase = "check" /\ row.mode = "ingress" /\ row.who = 12 /\ row.methods = {"canister_metrics"})
NeverTruncated == ~(phase = "history" /\ row.since = 0 /\ row.count = 59 /\ row.work = 1)
NeverEmpty == ~(phase = "history" /\ row.since = 61 /\ row.count = 0)
NeverRefund == ~(phase = "report" /\ row.accepted /\ row.net < row.oldNet /\ row.tree # row.net)
NeverOld == ~(phase = "report" /\ row.late /\ ~row.remote /\ ~row.accepted)
NeverGranted == ~(phase = "decision" /\ row.granted)
NeverBusy == ~(phase = "decision" /\ ~row.free /\ row.lease /\ ~row.granted)
NeverRevoked == ~(phase = "decision" /\ row.free /\ ~row.lease /\ ~row.granted)
==========================================================================
