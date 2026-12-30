--------------------------- MODULE ICVisibility ---------------------------
EXTENDS Naturals, Sequences, TLC
LOCAL M == INSTANCE ICManagement

\* Use an ICManagement target with its current status policy. Its
\* effective admins are exceptionally privileged on cloud engines.
\* Keep log_visibility separate from status_visibility.
Access(target, logViewers, logPublic, cloudEngine, replicatedFetch) ==
    [target |-> target, viewers |-> logViewers, public |-> logPublic,
     cloud |-> cloudEngine, fetch |-> replicatedFetch]

LOCAL Available(a, method, origin, sameSubnet) ==
    CASE origin = "ingress" -> method = "canister_status"
      [] origin = "canister" -> method # "fetch_canister_logs" \/ a.fetch
      [] origin = "read_state" -> method = "metadataPath"
      [] origin \in {"query", "composite"} ->
          /\ origin = "query" \/ sameSubnet
          /\ method \in {"canister_info", "canister_status", "fetch_canister_logs"}

\* The authenticated sender and view of the target come from the service
\* that actually handles the request. Assume a correctly routed existing
\* target, an installed module and a valid section name. An allowed path
\* for a missing section does not imply a verified proof of absence.
Check(a, method, origin, sameSubnet, sender, section) ==
    LET t == a.target
        controller == sender \in t.policy.controllers
        privileged == controller \/ (a.cloud /\ sender \in t.policy.admins)
        valid == /\ method \in {"canister_info", "canister_status", "fetch_canister_logs",
                                 "canister_metadata", "metadataPath"}
                 /\ method \in {"canister_metadata", "metadataPath"} =>
                      section \in {"public", "private", "missing"}
    IN IF ~Assert(valid, "Unsupported visibility request") THEN "invalid"
       ELSE IF (method = "metadataPath") # (origin = "read_state")
               \/ ~Available(a, method, origin, sameSubnet) THEN "unsupported"
       ELSE CASE method = "canister_info" -> "info"
              [] method = "canister_status" -> IF M!CanRead(t, sender) THEN "status" ELSE "denied"
              [] method = "fetch_canister_logs" ->
                   IF privileged \/ a.public \/ sender \in a.viewers THEN "logs" ELSE "denied"
              [] method = "canister_metadata" ->
                   IF section = "missing" \/ (section = "private" /\ ~privileged)
                   THEN "notFound" ELSE "metadata"
              [] method = "metadataPath" ->
                   IF section = "private" /\ ~controller THEN "forbidden"
                   ELSE IF section = "missing" THEN "allowMissing" ELSE "metadata"

\* Representative fields returned when present. "history" includes
\* the requested bounded change records. Environment values are in status.
Fields(outcome) ==
    CASE outcome = "info" -> {"controllers", "moduleHash", "history"}
      [] outcome = "status" -> {"controllers", "moduleHash", "balance", "environment"}
      [] outcome = "logs" -> {"logRecords"}
      [] outcome = "metadata" -> {"section"}
      [] OTHER -> {}

\* Symbolic costs after any per-record truncation. Storage and response
\* sizes may differ. The per-message buffer charges the same byte count
\* as a fetch response. Supply records in execution order.
Entry(data, storage, response) == [data |-> data, storage |-> storage, response |-> response]
Empty(value, next) == [value |-> value, next |-> next, records |-> <<>>]

RECURSIVE Fit(_, _, _, _)
Fit(xs, budget, field, prefix) ==
    IF xs = <<>> THEN <<>>
    ELSE LET item == xs[IF prefix THEN 1 ELSE Len(xs)]
             cost == item[field]
         IN IF cost > budget THEN <<>>
            ELSE IF prefix THEN <<item>> \o Fit(Tail(xs), budget - cost, field, TRUE)
            ELSE Append(Fit(SubSeq(xs, 1, Len(xs) - 1), budget - cost, field, FALSE), item)

\* Model explicit or Wasm traps. Even when application writes roll back,
\* replicated execution can retain both debug records and the trap text.
\* A normal update which calls msg_reject commits its application writes.
Execute(s, mode, result, proposed, at, debug, trap, capacity) ==
    LET lines == IF result = "trap" THEN Append(debug, trap) ELSE debug
        valid == /\ mode \in {"update", "replicatedQuery", "query", "composite"}
                 /\ result \in {"reply", "reject", "trap"}
                 /\ {capacity, at, s.next} \subseteq Nat
                 /\ \A i \in DOMAIN lines : /\ {lines[i].storage, lines[i].response} \subseteq Nat
                                           /\ lines[i].storage > 0 /\ lines[i].response > 0
        added == [i \in DOMAIN lines |-> lines[i] @@ [idx |-> s.next + i - 1, time |-> at]]
        delta == Fit(added, capacity, "response", FALSE)
        \* A gap in the new indices invalidates the entire older prefix.
        prior == IF Len(delta) = Len(added) THEN s.records ELSE <<>>
    IN IF ~Assert(valid, "Invalid log execution") \/ mode \in {"query", "composite"} THEN s
       ELSE [value |-> IF mode = "update" /\ result # "trap" THEN proposed ELSE s.value,
             next |-> s.next + Len(lines),
             records |-> Fit(prior \o delta, capacity, "storage", FALSE)]

\* Call Check before inspecting the outcome. A denied read has an empty
\* payload and remains distinguishable from an authorized empty read.
Page(s, outcome, filter, start, end, budget) ==
    LET keep(r) == start <= r[filter] /\ r[filter] < end
    IN IF ~Assert(filter \in {"all", "idx", "time"} /\ {start, end, budget} \subseteq Nat,
                  "Invalid log range") \/ outcome # "logs" THEN <<>>
       ELSE IF filter = "all" THEN Fit(s.records, budget, "response", FALSE)
       ELSE Fit(SelectSeq(s.records, keep), budget, "response", TRUE)
==========================================================================
