---------------------------- MODULE ApiDesk ------------------------------
EXTENDS TLC
A == INSTANCE ICSystemAPI
CONSTANT Fault
VARIABLE cell
Init == cell = [name |-> "", mode |-> "", width |-> 0, result |-> ""]
Classify(name, mode, width) ==
    IF Fault = "Legacy64" /\ width = 64 /\ name \in A!Legacy THEN "listed"
    ELSE IF Fault = "CallFromCleanup" /\ mode = "C" /\ name = "call_new" THEN "listed"
    ELSE IF Fault = "CompositePays" /\ mode = "CQ" /\ name = "call_cycles_add128" THEN "listed"
    ELSE IF Fault = "TrustQ" /\ mode = "TQ" /\ name = "msg_deadline" THEN "listed"
    ELSE A!Access(name, mode, width)
Next ==
    IF cell.name # "" THEN UNCHANGED cell
    ELSE \E n \in A!Imports, c \in A!Contexts, w \in {32,64} :
        cell' = [name |-> n, mode |-> c, width |-> w, result |-> Classify(n, c, w)]
Geometry == cell.width = 64 /\ cell.name \in A!Legacy => cell.result = "absent"
Cleanup == cell.mode \in {"C","CC"} /\ cell.name \in {"call_new","msg_reply"} => cell.result = "trap"
Payments == cell.mode \in {"CQ","CRy","CRt"} /\ cell.name = "call_cycles_add128" => cell.result = "trap"
Unresolved == cell.name = "msg_deadline" /\ cell.mode \in {"RQ","NRQ","TQ"} => cell.result = "ambiguous"
Transform == cell.mode = "TQ" /\ cell.width = 32 /\ cell.name \in A!CallerInfo =>
    /\ A!TransformInfo("Spec", cell.name) = "trap"
    /\ A!TransformInfo("Replica", cell.name) = "empty"
    /\ (IF Fault = "AssumeEmpty" THEN "empty" ELSE cell.result) = "trap"
NeverComposite == ~(cell.mode = "CQ" /\ cell.name = "call_new" /\ cell.result = "listed")
NeverLegacy == ~(cell.width = 64 /\ cell.name = "stable_read" /\ cell.result = "absent")
NeverCleanupTimer == ~(cell.mode = "C" /\ cell.name = "global_timer_set" /\ cell.result = "listed")
NeverQueryPayment == ~(cell.mode = "RQ" /\ cell.name = "msg_cycles_accept128" /\ cell.result = "listed")
NeverTransform == ~(cell.mode = "TQ" /\ cell.width = 32 /\ cell.name = "msg_caller_info_data_copy" /\
                    cell.result = "trap" /\ A!TransformInfo("Replica", cell.name) = "empty")
Matrix == cell.name = "" \/ PrintT(<<"IMPORT", cell.name, cell.mode, cell.width, cell.result>>)
==========================================================================
