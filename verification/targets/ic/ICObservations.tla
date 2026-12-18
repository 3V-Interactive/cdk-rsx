------------------------- MODULE ICObservations ---------------------------
EXTENDS Integers, Sequences, TLC
LOCAL M == INSTANCE ICManagement

\* Choose the view of the subnet handling this request. Supply only
\* effective admins. canister_metrics uses the selected target, which
\* must still exist in this view. The callers of list_canisters provide
\* no argument. Direct queries use the authenticated effective route.
Methods == {"list_canisters", "canister_metrics", "subnet_metrics",
            "node_metrics_history", "subnet_info"}
Caller(origin, who, home) == [origin |-> origin, who |-> who, home |-> home]
View(id, admins, hosted) == [id |-> id, admins |-> admins, hosted |-> hosted]
Allowed(view, caller, method, decoded, target, requestedSubnet) ==
    LET local == caller.home = view.id
        can == caller.origin = "canister"
        admin == caller.who \in view.admins
    IN /\ Assert(method \in Methods /\ caller.origin \in {"canister","composite","query","ingress"},
                 "Invalid observation method or origin")
       /\ decoded
       /\ (caller.origin = "composite" => local)
       /\ CASE method = "list_canisters" ->
                   admin /\ (caller.origin = "query" \/ (local /\ (can \/ caller.origin = "composite")))
            [] method = "canister_metrics" ->
                   /\ target.id \in view.hosted /\ target.subnet = view.id
                   /\ Assert(target.policy.admins = view.admins, "Inconsistent subnet admins")
                   /\ M!CanManage(target, caller.who)
            [] OTHER -> can /\ requestedSubnet = view.id

\* Set of inclusive intervals on finite numeric canister IDs. Keep gaps.
\* Use the current hosted IDs, never the entire assigned routing range.
Ranges(view) ==
    LET ids == view.hosted
        run(i) == {j \in ids : j >= i /\ i..j \subseteq ids /\ j+1 \notin ids}
    IN {[start |-> i, end |-> CHOOSE j \in run(i) : TRUE] : i \in {k \in ids : k-1 \notin ids}}
Member(ranges, id) == \E r \in ranges : id \in r.start..r.end

\* The local replica keeps at most 60 samples, including one running
\* entry. Append one new observed UTC day. Supply the previous running
\* row and the first batch of the next day. A node is removed iff BOTH
\* its counters equal the last completed row. Missing nodes restart.
Sample(time, nodes) == [time |-> time, nodes |-> nodes]
Counts(proposed, failed) == [proposed |-> proposed, failed |-> failed]
LOCAL Get(nodes, n) == IF n \in DOMAIN nodes THEN nodes[n] ELSE Counts(0,0)
Rollover(completed, last, first) ==
    LET previous == IF Len(completed) = 0 THEN <<>> ELSE completed[Len(completed)].nodes
        retained == {i \in DOMAIN last.nodes : i \notin DOMAIN previous \/ previous[i] # last.nodes[i]}
        final == [i \in retained |-> last.nodes[i]]
        running == [i \in retained \cup DOMAIN first.nodes |->
                    LET old == Get(final,i)
                        more == Get(first.nodes,i)
                    IN Counts(old.proposed+more.proposed, old.failed+more.failed)]
        all == Append(Append(completed, Sample(last.time, final)), Sample(first.time, running))
    IN IF Assert(Len(completed) < 60 /\ last.time < first.time,
                 "Expected consecutive observed days")
       THEN IF Len(all) > 60 THEN Tail(all) ELSE all
       ELSE <<>>
History(series, since) ==
    IF Assert(since \in Nat /\ Len(series) <= 60, "Invalid history request or snapshot count")
    THEN IF Len(series) < 2 THEN <<>>
         ELSE SelectSeq(SubSeq(series, 1, Len(series)-1), LAMBDA r : r.time >= since)
    ELSE <<>>
\* Both cumulative fields between adjacent completed samples. An omitted
\* node had no change and starts a fresh counter when it reappears.
\* Never use this across a truncated or unobserved baseline.
Delta(a, b, node) ==
    LET x == Get(a.nodes,node)
        y == Get(b.nodes,node)
    IN IF node \notin DOMAIN b.nodes THEN Counts(0,0)
       ELSE IF Assert(x.proposed <= y.proposed /\ x.failed <= y.failed, "Invalid node counters")
            THEN Counts(y.proposed-x.proposed, y.failed-x.failed) ELSE Counts(0,0)

\* Supply monotonic per-use-case counters. Missing uses report zero.
Canister(counters) ==
    [k \in {"memory", "compute", "ingress", "instructions", "transmission", "uninstall",
           "creation", "http", "burned"} |-> IF k \in DOMAIN counters THEN counters[k] ELSE 0]
Info(replica, registry) == [replica |-> replica, registry |-> registry]
\* Supply raw counters at round end. net includes refunds and can fall.
\* v30 is the alternative certified aggregate. Pass symbolic amounts
\* within TLC Int and start the byte gauge at zero.
Close(h, previousBytes, count, bytes, net, v30, updates, instructions) ==
    [height |-> h, count |-> count, bytes |-> IF h % 10 = 0 THEN bytes ELSE previousBytes,
     net |-> net, v30 |-> v30, updates |-> updates, instructions |-> instructions]
TreeCycles(s, version) ==
    CASE version = 29 -> s.net [] version = 30 -> s.v30
Metrics(s) ==
    [height |-> s.height+1, count |-> s.count, bytes |-> s.bytes, consumed |-> s.net,
     updates |-> s.updates, millions |-> IF s.instructions = 0 THEN 0
                                     ELSE ((s.instructions-1) \div 1000000) + 1]

\* Application policy. A sample from another subnet has no comparable
\* height. Attach the destination from the exact outstanding request.
Accept(expectedSubnet, height, destination, sample) ==
    expectedSubnet = destination /\ sample.height > height
==========================================================================
