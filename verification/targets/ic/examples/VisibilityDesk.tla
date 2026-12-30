-------------------------- MODULE VisibilityDesk --------------------------
EXTENDS Naturals, Sequences, TLC
LOCAL M == INSTANCE ICManagement
LOCAL V == INSTANCE ICVisibility
CONSTANT Fault
VARIABLES phase, row, turn
vars == <<phase, row, turn>>

\* Separate current controllers, two viewer lists, self and the subnet
\* admin. A cloud engine grants its admin broader management privileges.
Policy(profile) ==
    LET status == M!Policy({"owner"}, {"admin"}, {"ops"}, profile = "publicStatus")
    IN V!Access(M!Target("self", "home", status, 5), {"audit"}, profile = "publicLogs",
                profile = "cloud", profile # "disabled")
Inspect(p, who, route) ==
    LET policy == Policy(p)
        origin == IF route = "remote" THEN "composite" ELSE route
        ask(method, section) ==
            LET local == route # "remote" \/ (Fault = "SkipLocality" /\ method = "canister_status")
            IN V!Check(policy, method, origin, local, who, section)
        meta(section) == ask(IF route = "read_state" THEN "metadataPath" ELSE "canister_metadata", section)
        status == ask("canister_status", "")
        logs == ask("fetch_canister_logs", "")
        info == ask("canister_info", "")
    IN [profile |-> p, sender |-> who, via |-> route,
        status |-> status,
        logs |-> IF Fault = "StatusIsLogs" /\ status = "status" /\ route = "canister"
                 THEN "logs" ELSE logs,
        info |-> IF Fault = "HideInfo" /\ status = "denied" THEN "denied" ELSE info,
        public |-> meta("public"),
        private |-> IF Fault = "SelfPrivate" /\ who = "self" /\ route = "canister"
                    THEN "metadata"
                    ELSE IF Fault = "ConflatePath" /\ route = "read_state" /\ who # "owner"
                    THEN meta("missing") ELSE meta("private"),
        missing |-> meta("missing"),
        env |-> Fault # "HideEnvironment" /\ "environment" \in V!Fields(status)]

\* Start with one retained record. The example app emits a fixed tag,
\* even on failure. Two independent mutations include a private input.
Tag(v) == V!Entry(v, 1, 1)
Boot == V!Execute(V!Empty(0, 0), "update", "reply", 0, 4, <<Tag("boot")>>, Tag("unused"), 3)
\* Both new lines fit in storage, but their message buffer holds only
\* the last one. The gap also evicts the previously stored boot record.
ASSUME
    LET lines == <<V!Entry("first", 1, 2), V!Entry("last", 1, 2)>>
        after == V!Execute(Boot, "update", "reply", 1, 5, lines, Tag("unused"), 3)
    IN /\ after.next = 3 /\ Len(after.records) = 1
       /\ after.records[1].data = "last" /\ after.records[1].idx = 2

Run(mode, result) ==
    LET debug == IF Fault = "DebugSecret" THEN "secret" ELSE "attempt"
        trap == IF Fault = "TrapSecret" THEN "secret" ELSE "failed"
        s == V!Execute(Boot, IF Fault = "LogLocal" /\ mode = "query" THEN "replicatedQuery" ELSE mode,
                       result, 1, 7, <<Tag(debug)>>, V!Entry(trap, 1, 2), 3)
    IN [mode |-> mode, result |-> result, copy |-> <<>>,
        log |-> IF Fault = "DropTrap" /\ result = "trap" THEN Boot
                ELSE IF Fault = "CommitRejectLost" /\ result = "reject" THEN [s EXCEPT !.value = 0]
                ELSE s]

\* Read using the serving replica's view of log visibility. A later
\* revocation cannot erase what the observer has already copied.
Fetch(s, p) ==
    V!Page(s, V!Check(Policy(p), "fetch_canister_logs", "query", TRUE, "guest", ""), "all", 0, 0, 4)
Overwrite(s) ==
    V!Execute(s, "update", "reply", 2, 8, <<V!Entry("rotated", 3, 1)>>, Tag("unused"), 3)
Init == /\ phase = "start" /\ row = <<>> /\ turn = <<>>
Next ==
    \/ /\ phase = "start" /\ phase' = "observed" /\ UNCHANGED turn
       /\ \E p \in {"rented", "cloud", "disabled", "publicLogs", "publicStatus"},
             route \in {"ingress", "canister", "query", "composite", "remote", "read_state"},
             who \in {"owner", "ops", "audit", "admin", "self", "guest"} :
               /\ who = "self" => route \in {"canister", "composite", "remote"}
               /\ row' = Inspect(p, who, route)
    \/ /\ phase = "start" /\ phase' = "printed" /\ UNCHANGED row
       /\ \E mode \in {"update", "replicatedQuery", "query", "composite"},
             result \in {"reply", "reject", "trap"} : turn' = Run(mode, result)
    \/ /\ phase = "printed" /\ phase' = "shared" /\ UNCHANGED row
       /\ turn' = [turn EXCEPT !.copy = Fetch(turn.log, "publicLogs")]
    \/ /\ phase = "shared" /\ phase' = "revoked" /\ UNCHANGED row
       /\ turn' = [turn EXCEPT !.log = Overwrite(@),
                      !.copy = IF Fault = "ForgetReader" THEN <<>> ELSE @]
    \/ /\ phase \in {"observed", "revoked"} /\ UNCHANGED vars

Visible == row.via \in {"canister", "ingress", "composite", "query"}
Privileged == row.sender = "owner" \/ (row.profile = "cloud" /\ row.sender = "admin")
Status == phase = "observed" =>
    /\ (row.status = "status") =
         (Visible /\ (row.sender \in {"owner", "self", "admin", "ops"} \/ row.profile = "publicStatus"))
    /\ row.env = (row.status = "status")
Information == phase = "observed" =>
    /\ (row.info = "info") = (Visible /\ row.via # "ingress")
    /\ "environment" \notin V!Fields(row.info)
    /\ (row.info = "info" => "controllers" \in V!Fields(row.info))
Viewers == phase = "observed" =>
    (row.logs = "logs") =
        (Visible /\ row.via # "ingress" /\ (row.profile # "disabled" \/ row.via # "canister")
         /\ (Privileged \/ row.sender = "audit" \/ row.profile = "publicLogs"))
Metadata == phase = "observed" =>
    CASE row.via = "canister" ->
           /\ row.public = "metadata" /\ row.missing = "notFound"
           /\ row.private = (IF Privileged THEN "metadata" ELSE row.missing)
      [] row.via = "read_state" ->
           /\ row.public = "metadata" /\ row.missing = "allowMissing"
           /\ row.private = (IF row.sender = "owner" THEN "metadata" ELSE "forbidden")
      [] OTHER -> {row.public, row.private, row.missing} = {"unsupported"}

Replicated == turn.mode \in {"update", "replicatedQuery"}
Trap == Replicated /\ turn.result = "trap"
Log == turn.log
Values(lines) == [i \in DOMAIN lines |-> lines[i].data]
Commit == phase = "printed" =>
    Log.value = (IF turn.mode = "update" /\ turn.result # "trap" THEN 1 ELSE 0)
Privacy == phase = "shared" =>
    /\ \A i \in DOMAIN turn.copy : turn.copy[i].data # "secret"
    /\ turn.copy = Log.records
Persistence == phase = "printed" =>
    /\ Log.next = (IF Trap THEN 3 ELSE IF Replicated THEN 2 ELSE 1)
    /\ Len(Log.records) = Log.next
    /\ Fetch(Log, "rented") = <<>>
    /\ (~Replicated => Log = Boot)

Paging == phase = "printed" /\ Trap =>
    LET head == V!Page(Log, "logs", IF Fault = "TailPage" THEN "all" ELSE "idx", 0, 3, 2)
        tail == V!Page(Log, "logs", "all", 0, 0, 2)
        interval == V!Page(Log, "logs", "time", 4, 7, 4)
    IN /\ head = SubSeq(Log.records, 1, 2)
       /\ tail = SubSeq(Log.records, 3, 3)
       /\ interval = Boot.records
       /\ V!Page(Log, "logs", "idx", 1, 2, 4) = SubSeq(Log.records, 2, 2)
       /\ V!Page(Log, "logs", "time", 7, 8, 3) = SubSeq(Log.records, 2, 3)
Revocation == phase = "revoked" =>
    /\ Fetch(Log, "rented") = <<>> /\ Values(Log.records) = <<"rotated">>
    /\ Len(turn.copy) > 0 /\ Log.records[1].idx = Len(turn.copy)
    /\ turn.copy[1].data = "boot"

NeverHidden == ~(phase = "observed" /\ row.info = "info" /\ row.status = "denied")
NeverViewer == ~(phase = "observed" /\ row.sender = "audit" /\ row.logs = "logs" /\ row.status = "denied")
NeverEnvironment == ~(phase = "observed" /\ row.sender = "ops" /\ row.env /\ row.logs = "denied")
NeverCloud == ~(phase = "observed" /\ row.sender = "admin" /\ row.private = "metadata")
NeverPath == ~(phase = "observed" /\ row.private = "forbidden" /\ row.missing = "allowMissing")
NeverDisabled == ~(phase = "observed" /\ row.sender = "owner" /\ row.via = "canister" /\ row.logs = "unsupported")
NeverTrapped == ~(phase = "shared" /\ turn.mode = "update" /\ Trap /\ Log.value = 0
                  /\ Values(turn.copy) = <<"boot", "attempt", "failed">>)
NeverQuery == ~(phase = "shared" /\ turn.mode = "replicatedQuery" /\ Trap /\ Len(turn.copy) = 3)
NeverLocal == ~(phase = "shared" /\ turn.mode = "composite" /\ turn.result = "trap" /\ Log = Boot)
NeverCopy == ~(phase = "revoked" /\ Trap /\ Len(turn.copy) = 3 /\ Fetch(Log, "rented") = <<>>)
==========================================================================
