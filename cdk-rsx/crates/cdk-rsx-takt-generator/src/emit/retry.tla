
\* One unknown outcome for a selected Remote task. The first call may have
\* committed. Keep that worst case for every mutating participant. Decisions
\* vary by safety and optional expiry because both are Rust values. Time is
\* partitioned relative to the saved deadline. offer is the due time including
\* backoff for an automatic retry, or now for a manual retry after blocking.
CONSTANT Mode
Before == 1
At == 2
After == 3
Times == Before..After
Remotes == {i \in 0..(Len(StateData) - 1) : StateData[i + 1].kind = "Remote"}
Modes == {"Reconcile", "Idempotent", "ReadOnly"}
VARIABLES node, safety, hasExpiry, retryAvailable, pending, offer, phase,
          now, issuedAt, effects
task == StateData[node + 1]
inputs == <<node, safety, hasExpiry, retryAvailable, pending, offer>>
vars == <<inputs, phase, now, issuedAt, effects>>
Init ==
    /\ node \in Remotes
    /\ safety \in Modes
    /\ hasExpiry \in (IF task.safeUntil = "" THEN {FALSE} ELSE BOOLEAN)
    \* Both a remaining and an exhausted budget, including opaque Rust rules.
    /\ retryAvailable \in (IF task.automatic = "disabled" THEN {FALSE} ELSE BOOLEAN)
    /\ pending \in BOOLEAN
    /\ offer \in Times
    /\ phase = "Unknown"
    /\ now = Before
    /\ issuedAt = 0
    /\ effects = IF safety = "ReadOnly" THEN 0 ELSE 1

Expired(t) == safety = "Idempotent" /\ hasExpiry /\ t >= At
CanSchedule ==
    /\ retryAvailable /\ ~pending /\ safety # "Reconcile"
    /\ (~Expired(offer) \/ (Mode = "RetryAtExpiry" /\ offer = At))
Paused == (Len(task.retries) > 0 \/ task.automatic = "unknown") /\ task.onExhausted = "Pause"
ResolveUnknown ==
    /\ phase = "Unknown"
    /\ phase' = (IF CanSchedule THEN "RetryWait"
                 ELSE IF safety # "ReadOnly" \/ Paused
                      THEN "Blocked" ELSE "Finished")
    /\ UNCHANGED <<inputs, now, issuedAt, effects>>

\* An automatic wake can arrive late. Both paths recheck the saved expiry.
Wake ==
    /\ phase \in {"RetryWait", "Blocked"}
    /\ now' \in (IF phase = "RetryWait" THEN offer..After ELSE {offer})
    /\ phase' = (IF phase = "RetryWait" THEN "Automatic" ELSE "Manual")
    /\ UNCHANGED <<inputs, issuedAt, effects>>
CanIssue ==
    /\ ~pending /\ ~Expired(now)
    /\ (safety # "Reconcile" \/ (Mode = "BlindRetry" /\ phase = "Manual"))
Retry ==
    /\ phase \in {"Automatic", "Manual"}
    /\ phase' = (IF CanIssue THEN "Issued" ELSE "Denied")
    /\ issuedAt' = (IF CanIssue THEN now ELSE 0)
    /\ UNCHANGED <<inputs, now, effects>>

\* The positive case assumes peer deduplication through *delivery*, even
\* after a legal last-moment dispatch. The mutant drops the receipt at At.
Deliver ==
    /\ phase = "Issued"
    /\ now' \in now..After
    /\ effects' = (IF safety = "ReadOnly" THEN 0
                   ELSE IF safety = "Idempotent" /\ (Mode # "ShortReceipt" \/ now' < At)
                        THEN effects ELSE effects + 1)
    /\ phase' = "Delivered"
    /\ UNCHANGED <<inputs, issuedAt>>
Terminal == phase \in {"Delivered", "Finished", "Denied"} /\ UNCHANGED vars
Next == ResolveUnknown \/ Wake \/ Retry \/ Deliver \/ Terminal
Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ node \in Remotes /\ task.id = node /\ safety \in Modes
    /\ hasExpiry \in BOOLEAN /\ retryAvailable \in BOOLEAN /\ pending \in BOOLEAN
    /\ offer \in Times /\ now \in Times /\ issuedAt \in 0..After /\ effects \in 0..2
    /\ phase \in {"Unknown", "RetryWait", "Blocked", "Finished", "Automatic",
                   "Manual", "Issued", "Denied", "Delivered"}
NoBlindRetry == issuedAt # 0 => ~pending /\ safety # "Reconcile"
NoExpiredSchedule == phase = "RetryWait" => ~Expired(offer)
NoExpiredReplay == issuedAt # 0 => ~Expired(issuedAt)
SingleEffect == effects <= 1

\* Negated coverage targets. The runner requires the named counterexample.
NeverBlocked == ~(phase = "Denied" /\ safety = "Reconcile" /\ ~pending)
Timed == hasExpiry /\ safety = "Idempotent" /\ ~pending
NeverBeforeExpiry == ~(Timed /\ phase = "Delivered" /\ issuedAt = Before /\ now = After)
NeverAtExpiry == ~(Timed /\ phase = "Denied" /\ now = At)
NeverAfterExpiry == ~(Timed /\ phase = "Denied" /\ now = After)
NeverAutomatic == ~(task.automatic = "enabled" /\ phase = "Issued" /\
                    safety = "Idempotent" /\ retryAvailable)
====
