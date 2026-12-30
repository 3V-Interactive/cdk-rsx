
\* One admitted sequential execution. A path visits at most Len(StateData)
\* nodes, with at most two attempts per task. Limit stops exploration without
\* treating the search bound as an error or as exhaustion of a retry policy.
IC == INSTANCE ICRules
FS == INSTANCE FiniteSets
Nodes == 0..(Len(StateData) - 1)
VARIABLES retained, handlerRace, raceOpen, node, visit, safety, phase, route, committed, waited, effects, priorEffects, interleaved,
          attempt, used, transport, saved, issued, pending, physical, uncertain, late,
          expired, retry, result, resolvedThrough, lateCatch
here == <<node, visit, safety, priorEffects, lateCatch>>
markers == <<route, committed, waited, effects, interleaved>>
race == <<handlerRace, raceOpen>>
events == <<markers, race>>
history == <<events, retained>>
request == <<attempt, used, transport, saved, issued>>
account == <<pending, physical, uncertain, late, resolvedThrough>>
current == <<here, request, account, expired, retry, result>>
vars == <<current, history, phase>>
PhysicalSlots == FS!Cardinality(retained) + (IF physical THEN 1 ELSE 0)
task == StateData[node + 1]
Committed(name) == \E i \in committed : StateData[i + 1].name = name
Waited(name) == \E i \in waited : StateData[i + 1].name = name
Polling == phase \in {"Handling", "Resuming"}
Logical == Polling \/ phase \in {"Calling", "Callback", "Suspended", "Stranded"}
\* Only saved Remote requests have a peer-effect projection. A handler
\* may issue zero, one or many internal calls in its own Rust future.
TaskEffects == effects - priorEffects
Init ==
    /\ retained = {} /\ handlerRace = <<>> /\ raceOpen = FALSE
    /\ node \in Nodes /\ task.name = StartAt /\ visit = 1 /\ phase = "Ready"
    /\ committed = {} /\ waited = {} /\ effects = 0 /\ route = <<>> /\ interleaved = FALSE
    /\ safety = SafetyByNode[node + 1] /\ priorEffects = 0
    /\ attempt = 0 /\ used = 0 /\ transport = "" /\ saved = 0 /\ issued = 0
    /\ pending = FALSE /\ physical = FALSE /\ uncertain = FALSE /\ late = FALSE
    /\ resolvedThrough = 0 /\ lateCatch = Len(StateData)
    /\ expired = FALSE /\ retry = "" /\ result = ""

\* Track a typed error from the same attempt after its logical deadline.
\* For an opaque Operation, exercise the outstanding-address path.
LateError ==
    /\ retry = "LateResolvedError" /\ result = "AppError" /\ ~uncertain
    /\ ~pending /\ ~physical /\ attempt = 1 /\ resolvedThrough = attempt
    /\ issued = saved /\ issued # 0 /\ (task.transport = "Native" \/ transport = "Reactor")

\* The generator emits Next first, followed by ordered Catch or Routes edges.
\* A selector index denotes all earlier predicates failing. If no selector
\* matches, Choice traps. Rust payloads are not evaluated.
Enter(i) ==
    /\ node' = task.edges[i].target /\ visit' = visit + 1 /\ safety' = SafetyByNode[node' + 1]
    /\ attempt' = 0 /\ used' = 0 /\ transport' = "" /\ saved' = 0 /\ issued' = 0
    /\ pending' = FALSE /\ physical' = FALSE /\ uncertain' = FALSE /\ late' = FALSE
    /\ resolvedThrough' = 0 /\ lateCatch' = IF LateError THEN node ELSE Len(StateData)
    /\ priorEffects' = effects
    /\ expired' = FALSE /\ retry' = "" /\ result' = ""
    /\ phase' = IF visit < Len(StateData) THEN "Ready" ELSE "Limit"
Finish(status) == phase' = status /\ UNCHANGED current
Branch ==
    /\ phase = "Ready" /\ task.kind = "Choice"
    /\ \E i \in DOMAIN task.edges : Enter(i) /\ route' = <<node, i - 1>>
    /\ UNCHANGED <<committed, waited, effects, interleaved, retained, race>>
Simple ==
    /\ phase = "Ready"
    /\ CASE task.kind \in {"Transform", "Read"} -> Enter(1)
         [] task.kind = "Wait" -> Finish("Waiting") \/ Finish("Failed")
         [] task.kind = "Succeed" -> Finish("Succeeded")
         [] task.kind = "Fail" -> Finish("Failed")
         [] OTHER -> FALSE
    /\ UNCHANGED history
Deadline == phase = "Waiting" /\ Finish("Due") /\ UNCHANGED history
Wake ==
    /\ phase = "Due" /\ Enter(1) /\ waited' = waited \cup {node}
    /\ UNCHANGED <<route, committed, effects, interleaved, retained, race>>
OtherUpdate ==
    /\ phase \in {"Waiting", "Calling", "Callback", "Suspended"} /\ ~interleaved
    /\ interleaved' = TRUE
    /\ UNCHANGED <<current, phase, route, committed, waited, effects, retained, race>>

\* Local replies and short-circuit preparation replies require no IC dispatch.
\* A retry of a cached preparation reply consumes the same result.
Immediate ==
    /\ phase = "Ready" /\ ~expired /\ task.kind \in {"Local", "Remote"}
    /\ task.transport # "Handler"
    /\ result' \in (IF task.kind = "Local" THEN {"Ok", "AppError"}
                    ELSE IF attempt = 0 THEN {"Ok", "AppError", "Unknown"}
                    ELSE {result})
    /\ uncertain' = (safety \in {"Reconcile", "Idempotent"} /\ result' = "Unknown")
    /\ attempt' = attempt + 1 /\ phase' = "Received"
    /\ UNCHANGED <<here, history, used, transport, saved, issued, pending,
                   physical, late, resolvedThrough, expired, retry>>
Prepare ==
    /\ phase = "Ready" /\ ~expired /\ task.kind = "Remote" /\ attempt = 0
    /\ transport' \in (IF task.transport = "Operation" THEN {"Native", "Reactor"}
                       ELSE {task.transport})
    \* A symbolic byte token paired with the current visit identifies a request.
    /\ saved' \in (IF transport' = "Handler" THEN {0} ELSE {2 * visit, 2 * visit + 1}) /\ phase' = "Queued"
    /\ UNCHANGED <<here, history, attempt, used, issued, account, expired, retry, result>>
\* Local tasks have an idempotent retry policy and no peer declaration.
HasDeadline == (task.kind = "Local" \/ safety = "Idempotent") /\ task.safeUntil # ""
Expire ==
    /\ phase \in {"Ready", "Queued", "Received", "Blocked", "RetryWait"}
    /\ HasDeadline /\ ~expired
    /\ expired' = TRUE
    /\ UNCHANGED <<here, history, request, account, phase, retry, result>>
ExpiredReplay ==
    /\ phase \in {"Ready", "Queued", "RetryWait"} /\ expired
    /\ Finish(IF attempt = 0 THEN "Failed" ELSE IF uncertain THEN "Blocked" ELSE "Received")
    /\ UNCHANGED history
\* A generated handler publishes a ticket and starts a fresh owned future.
\* It has no saved peer bytes or Reactor address. Returning without any
\* suspension is legal. Resume can suspend again on the same Takt attempt.
LaunchHandler ==
    /\ phase = "Queued" /\ transport = "Handler" /\ ~expired
    /\ phase' = "Handling" /\ physical' = TRUE /\ attempt' = attempt + 1
    /\ result' = ""
    /\ UNCHANGED <<here, history, used, transport, saved, issued, pending,
                   uncertain, late, resolvedThrough, expired, retry>>
SuspendHandler == Polling /\ Finish("Suspended") /\ UNCHANGED history
ResumeHandler == phase = "Suspended" /\ Finish("Resuming") /\ UNCHANGED history

Dispatch(status) ==
    /\ phase = "Queued" /\ ~expired /\ transport # "Handler"
    /\ LET sent == IC!Dispatched(TRUE, status, TRUE, TRUE)
       IN /\ phase' = IF sent THEN "Calling" ELSE "Received"
          /\ issued' = IF sent THEN saved ELSE 0
          /\ pending' = (sent /\ transport = "Reactor")
          /\ physical' = (sent /\ transport = "Native")
          /\ result' = IF sent THEN "" ELSE IF transport = "Reactor" /\ ~uncertain
                                            THEN "AppError" ELSE "Unknown"
          /\ uncertain' = (uncertain \/ (~sent /\ transport = "Native" /\ safety # "ReadOnly"))
    /\ attempt' = attempt + 1
    /\ UNCHANGED <<here, history, used, transport, saved, late, resolvedThrough, expired, retry>>
Peer ==
    /\ phase = "Calling" \/ late
    \* No deduplication assumption, even when Idempotent was declared.
    /\ \E writes \in BOOLEAN :
        effects' = IC!Commit(effects, effects + 1, writes /\ safety # "ReadOnly", TRUE)
    /\ phase' = IF late THEN phase ELSE "Callback"
    /\ late' = FALSE
    /\ UNCHANGED <<here, request, pending, physical, uncertain, resolvedThrough, expired, retry, result,
                   route, committed, waited, interleaved, retained, race>>

\* A Reactor result is an addressed business reply, never a transport ACK.
\* NativeGuard cleanup reports Unknown. A second trap retains the native slot.
Replies == {"Ok", "AppError", "Unknown", "ResolvedOk", "ResolvedError"}
Resolved(reply) == reply \in {"ResolvedOk", "ResolvedError"}
MapReply(reply) ==
    CASE reply = "ResolvedOk" -> "Ok"
      [] reply = "ResolvedError" -> "AppError"
      [] reply = "AppError" /\ uncertain -> "Unknown"
      [] OTHER -> reply
Cleanup(old) ==
    [old EXCEPT !.reply = "Unknown", !.uncertain = safety # "ReadOnly", !.physical = FALSE]
\* One admitted execution, two attempts. A retained ticket from another
\* visit or at/below the resolution fence cannot win this task.
Overlap ==
    /\ transport = "Handler" /\ physical /\ attempt = 2
    /\ <<visit, 1>> \in retained /\ 1 > resolvedThrough /\ result # "Ok"
Win(winner) == handlerRace' = <<node, visit, winner>> /\ raceOpen' = TRUE
Receive ==
    /\ (phase = "Callback" \/ Polling) /\ attempt > resolvedThrough
    /\ \E reply \in Replies :
        \E outcome \in (IF physical /\ phase # "Handling" THEN {"Return", "Trap", "DoubleTrap"} ELSE {"Return"}) :
          LET before == [reply |-> result, uncertain |-> uncertain,
                         physical |-> physical, pending |-> pending]
              mapped == MapReply(reply)
              tentative == [reply |-> mapped, uncertain |-> mapped = "Unknown" /\ safety # "ReadOnly",
                            physical |-> FALSE, pending |-> FALSE]
              actual == IC!Callback(before, tentative, Cleanup,
                                    outcome = "Return", outcome = "Trap")
          IN /\ phase' = IF actual.physical THEN "Stranded" ELSE "Received"
             /\ result' = actual.reply /\ pending' = actual.pending
             /\ physical' = actual.physical /\ uncertain' = actual.uncertain
             /\ resolvedThrough' = IF outcome = "Return" /\ Resolved(reply)
                                    THEN attempt ELSE resolvedThrough
             /\ retry' = IF outcome = "Trap" THEN "Cleanup"
                        ELSE IF phase = "Resuming" /\ outcome = "Return" THEN "Resumed" ELSE retry
             /\ IF Overlap /\ actual.reply = "Ok" THEN Win(attempt) ELSE UNCHANGED race
    /\ UNCHANGED <<here, markers, retained, request, late, expired>>

\* The old generated handler completes during a suspension of attempt 2.
\* apply_reply_to consumes the current logical call and cancels its wake.
\* Only handler_exit for the returning ticket retires physical capacity.
\* A Resolved(Ok) fences through the latest started attempt, even here.
LateHandlerSuccess ==
    /\ phase = "Suspended" /\ Overlap
    /\ Win(1)
    /\ phase' = "Received" /\ result' = "Ok" /\ uncertain' = FALSE
    /\ \E reply \in {"Ok", "ResolvedOk"} :
        resolvedThrough' = IF Resolved(reply) THEN attempt ELSE resolvedThrough
    /\ physical' = FALSE
    /\ retained' = (retained \ {<<visit, 1>>}) \cup {<<visit, attempt>>}
    /\ UNCHANGED <<here, markers, request, pending, late, expired, retry>>

\* The logical deadline does not cancel a physical call or an external address.
\* This search serializes retirement of a timed-out native attempt before retry.
Timeout ==
    /\ phase \in {"Calling", "Callback", "Suspended"}
    /\ phase' = IF pending THEN "Blocked" ELSE "Overdue"
    /\ result' = "Timeout" /\ uncertain' = (safety # "ReadOnly")
    /\ late' = (phase = "Calling")
    /\ UNCHANGED <<here, history, request, pending, physical, resolvedThrough, expired, retry>>
\* apply_reply_to ignores ordinary negative replies once Calling has ended.
\* A resolved error on this unfenced attempt clears uncertainty and can
\* select a typed retry or Catch. The address or slot retires in either case.
LateReply ==
    /\ phase = "Overdue" \/ (phase = "Blocked" /\ pending)
    /\ ~late /\ attempt > resolvedThrough
    /\ \E reply \in Replies :
        LET accepted == reply = "Ok" \/ Resolved(reply)
        IN /\ phase' = IF accepted \/ physical THEN "Received" ELSE "Blocked"
           /\ result' = IF accepted THEN MapReply(reply) ELSE result
           /\ uncertain' = (uncertain /\ ~accepted)
           /\ resolvedThrough' = IF Resolved(reply) THEN attempt ELSE resolvedThrough
           /\ retry' = IF reply = "ResolvedError" THEN "LateResolvedError" ELSE retry
    /\ pending' = FALSE /\ physical' = FALSE
    /\ UNCHANGED <<here, history, request, late, expired>>

\* A committed task marker means the workflow accepted a successful result.
\* The concrete writes of a Rust handler, including on Err, remain opaque.
Accept ==
    /\ phase = "Received" /\ result = "Ok"
    /\ IF node \in HasNext THEN Enter(1) ELSE Finish("Succeeded")
    /\ committed' = committed \cup {node}
    /\ UNCHANGED <<route, waited, effects, interleaved, retained, race>>
CatchOrFail ==
    \/ Finish("Failed")
    \/ /\ result = "AppError"
       /\ \E i \in DOMAIN task.edges : (i > 1 \/ node \notin HasNext) /\ Enter(i)
Rules ==
    IF result = "AppError" THEN 0..Len(task.retries)
    ELSE IF task.retries = <<>> THEN {0} ELSE {1}
Budget(i) ==
    IF i = 0 THEN FALSE
    ELSE task.retries[i].maxRetries # "0" /\ (used # i \/ task.retries[i].maxRetries # "1")
Safe == ~pending /\ ~expired /\ ~(uncertain /\ safety = "Reconcile")
Schedule(i) ==
    /\ phase' = IF attempt < 2 THEN "RetryWait" ELSE "Limit"
    /\ used' = i /\ retry' = "Automatic"
    /\ UNCHANGED <<here, attempt, transport, saved, issued, account, expired, result>>
Reject ==
    /\ phase = "Received" /\ result # "Ok"
    \* The proposed backoff can miss SafeUntil while a manual retry is still legal.
    /\ \E i \in Rules, fits \in (IF HasDeadline THEN BOOLEAN ELSE {TRUE}) :
       IF Safe /\ Budget(i) /\ fits THEN Schedule(i)
       ELSE IF uncertain \/ (i # 0 /\ task.onExhausted = "Pause"
                             /\ ~(expired /\ resolvedThrough = attempt))
            THEN Finish("Blocked") ELSE CatchOrFail
    /\ UNCHANGED history
Retry ==
    /\ phase \in {"Blocked", "RetryWait"}
    /\ IF Safe
       THEN /\ phase' = IF attempt = 2 THEN "Limit" ELSE IF saved = 0 /\ transport # "Handler" THEN "Ready" ELSE "Queued"
            /\ retry' = IF phase = "Blocked" THEN "Manual" ELSE "Automatic"
            /\ used' = IF phase = "Blocked" THEN 0 ELSE used
       ELSE /\ phase = "Blocked" /\ phase' = phase /\ used' = used
            /\ retry' = IF pending THEN "Pending" ELSE "UnsafeRetry"
    /\ UNCHANGED <<here, history, attempt, transport, saved, issued, account, expired, result>>
Reconcile ==
    /\ phase = "Blocked" /\ task.kind = "Remote" /\ ~pending /\ attempt > resolvedThrough
    /\ resolvedThrough' = attempt
    /\ result' \in {"Ok", "AppError"} /\ uncertain' = FALSE
    /\ phase' = "Received"
    /\ retry' = IF result = "Unknown" /\ retry = "UnsafeRetry" THEN "Reconciled" ELSE "Resolved"
    /\ UNCHANGED <<here, history, request, pending, physical, late, expired>>
\* A handler has no outstanding Reactor address. The timeout can be
\* consumed before the old future exits. Keep its physical identity across
\* later attempts and visits. RetireHandler covers noncontributing exits,
\* including either losing ticket after a positive result was accepted.
DetachHandler ==
    /\ phase = "Overdue" /\ transport = "Handler"
    /\ retained' = retained \cup {<<visit, attempt>>}
    /\ phase' = "Received" /\ physical' = FALSE
    /\ UNCHANGED <<here, events, request, pending, uncertain, late,
                   resolvedThrough, expired, retry, result>>
Loser == <<handlerRace[2], 3 - handlerRace[3]>>
RetireHandler ==
    /\ \E ticket \in retained :
        /\ retained' = retained \ {ticket}
        /\ raceOpen' = IF raceOpen THEN ticket # Loser ELSE FALSE
    /\ UNCHANGED <<current, markers, handlerRace, phase>>
Rest == phase \in {"Succeeded", "Failed", "Stranded", "Limit"} /\ UNCHANGED vars
\* Keep actions as top-level alternatives so TLC preserves their names in traces.
Next ==
    \/ Branch \/ Simple \/ Deadline \/ Wake \/ OtherUpdate \/ Immediate \/ Prepare
    \/ Expire \/ ExpiredReplay \/ (\E status \in {0, 1} : Dispatch(status))
    \/ LaunchHandler \/ SuspendHandler \/ ResumeHandler
    \/ Peer \/ Receive \/ Timeout \/ LateReply \/ Accept \/ Reject \/ Retry \/ Reconcile \/ Rest
    \/ DetachHandler \/ RetireHandler \/ LateHandlerSuccess
Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ node \in Nodes /\ task.id = node /\ safety = SafetyByNode[node + 1]
    /\ visit \in 1..(Len(StateData) + 1) /\ attempt \in 0..2
    /\ resolvedThrough \in 0..attempt /\ lateCatch \in 0..Len(StateData)
    /\ (physical \/ pending) => resolvedThrough < attempt
    /\ committed \subseteq Nodes /\ waited \subseteq Nodes /\ effects \in 0..(2 * visit)
    /\ phase \in {"Handling", "Resuming", "Suspended", "Ready", "Waiting", "Due", "Queued", "Calling", "Callback", "Received",
                  "Overdue", "Blocked", "RetryWait", "Succeeded", "Failed", "Stranded", "Limit"}
    /\ physical => transport \in {"Native", "Handler"} /\ (Logical \/ phase = "Overdue")
    /\ Logical => pending \/ physical
    /\ late => phase = "Overdue" \/ (phase = "Blocked" /\ pending)
    /\ TaskEffects \in 0..attempt
PendingPreserved ==
    pending => /\ transport = "Reactor" /\ saved = issued /\ saved # 0
               /\ (Logical \/ (phase = "Blocked" /\ result = "Timeout"))
               /\ (phase = "Blocked" => uncertain = (safety # "ReadOnly"))
ReplaySafe ==
    /\ phase = "Blocked" => attempt > 0
    /\ issued # 0 => issued = saved /\ saved \in {2 * visit, 2 * visit + 1}
    /\ phase \in {"Calling", "Callback"} => ~expired /\ ~(uncertain /\ safety = "Reconcile")
    /\ phase \in {"Queued", "RetryWait"} => ~pending /\ ~physical
UnknownAfterDispatch(id) ==
    /\ node = id /\ issued # 0 /\ ~pending /\ result = "Unknown"
    /\ IF safety = "Reconcile"
       THEN phase = "Blocked" /\ uncertain /\ retry = "UnsafeRetry"
       ELSE phase = "Received" /\ uncertain = (safety # "ReadOnly")
PendingRead(id) ==
    /\ node = id /\ safety = "ReadOnly" /\ pending /\ phase = "Blocked"
    /\ result = "Timeout" /\ ~uncertain /\ retry = "Pending" /\ attempt = 1
Recovered(id) ==
    /\ node = id /\ interleaved /\ safety = "Reconcile" /\ TaskEffects = 1
    /\ phase = "Received" /\ result = "Ok" /\ retry = "Reconciled" /\ issued # 0
Repeated(id) ==
    /\ node = id /\ safety = "Idempotent" /\ phase = "Callback" /\ uncertain
    /\ attempt = 2 /\ issued = saved /\ TaskEffects = 2
LateRejected(id) ==
    LET taskEdges == StateData[id + 1].edges
        firstCatch == IF id \in HasNext THEN 2 ELSE 1
    IN IF Len(taskEdges) < firstCatch
       THEN node = id /\ phase = "Failed" /\ LateError
       ELSE /\ lateCatch = id
            /\ \E i \in firstCatch..Len(taskEdges) : node = taskEdges[i].target
            /\ task.kind = "Fail" => phase = "Failed"

\* Generated Handler futures call their sink after the final poll. Lower-level
\* custom Definition implementations may call it early and use a different model.
HandlerAccounting ==
    /\ retained \subseteq ((1..visit) \X (1..2))
    /\ \A ticket \in retained : ticket[1] = visit =>
        (ticket[2] <= attempt /\ (physical => ticket[2] # attempt))
    /\ IF handlerRace = <<>> THEN ~raceOpen
       ELSE /\ handlerRace[1] \in Nodes /\ handlerRace[2] \in 1..visit /\ handlerRace[3] \in 1..2
            /\ <<handlerRace[2], handlerRace[3]>> \notin retained
            /\ raceOpen = (Loser \in retained)
            /\ handlerRace[2] = visit =>
                /\ node = handlerRace[1] /\ result = "Ok" /\ attempt = 2
                /\ resolvedThrough \in {0, 2} /\ ~Logical /\ ~physical /\ ~uncertain
    /\ (Polling \/ phase = "Suspended") => transport = "Handler"
    /\ transport = "Handler" =>
          /\ task.transport = "Handler" /\ saved = 0 /\ issued = 0 /\ ~pending
          /\ physical = (Logical \/ phase = "Overdue")
          /\ (Polling \/ phase = "Suspended") => ~expired /\ ~(uncertain /\ safety = "Reconcile")
HandlerDetached(id) ==
    /\ node = id /\ phase = "Received" /\ result = "Timeout" /\ ~physical
    /\ <<visit, attempt>> \in retained /\ PhysicalSlots > 0
HandlerReturned(id) ==
    /\ node = id /\ phase = "Received" /\ result = "Ok" /\ retry = "Resumed" /\ ~physical
HandlerTimedOut(id) ==
    /\ node = id /\ phase = "Overdue" /\ physical /\ ~Logical /\ result = "Timeout"
HandlerCleaned(id) ==
    /\ node = id /\ phase = "Received" /\ retry = "Cleanup" /\ result = "Unknown"
    /\ ~physical /\ ~Logical /\ uncertain = (safety # "ReadOnly")
HandlerStranded(id) == node = id /\ phase = "Stranded" /\ physical
HandlerDenied(id) ==
    /\ node = id /\ safety = "Reconcile" /\ phase = "Blocked" /\ uncertain
    /\ retry = "UnsafeRetry" /\ result = "Unknown" /\ attempt = 1
HandlerWon(id, winner) ==
    IF handlerRace = <<>> THEN FALSE ELSE handlerRace[1] = id /\ handlerRace[3] = winner
HandlerLoserHeld(id) ==
    IF handlerRace = <<>> THEN FALSE ELSE handlerRace[1] = id /\ Loser \in retained
HandlerRaceReceived(id, winner) ==
    /\ node = id /\ phase = "Received" /\ used = 1 /\ attempt = 2
    /\ handlerRace = <<id, visit, winner>> /\ HandlerLoserHeld(id)
    /\ IF winner = 1 THEN retry = "Automatic" ELSE retry = "Resumed"
