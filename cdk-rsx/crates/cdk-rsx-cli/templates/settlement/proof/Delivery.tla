----------------------------- MODULE Delivery -----------------------------
EXTENDS WorkflowLifecycle
Selected == task.pointer = "/States/Credit"
NoSecondAttempt == Selected => attempt <= 1
Refused == Selected /\ safety = "Reconcile" /\ phase = "Blocked"
           /\ uncertain /\ ~pending /\ retry = "UnsafeRetry"
NeverRefused == ~Refused

\* Bind observations from one execution to ordered states on a single path.
\* Credit is the only Remote, with one effect worth 37 test units.
TraceSteps == <<"Blocked", "Denied", "Paid">>
Matches(o) ==
    /\ o.order = 7 /\ o.available = 63 /\ o.credited = 37 * effects /\ effects = 1
    /\ o.available + o.held + o.settled = 100
    /\ IF o.step = "Paid"
       THEN /\ phase = "Succeeded" /\ Committed("Credit") /\ Committed("Settle")
            /\ o.succeeded /\ ~o.blocked /\ o.settled = o.credited
       ELSE /\ Selected /\ phase = "Blocked" /\ uncertain /\ result = "Unknown"
            /\ ~o.succeeded /\ o.blocked /\ o.attempts = attempt /\ o.held = o.credited
            /\ IF o.step = "Denied" THEN Refused /\ o.retry = "Unsafe" ELSE ~Refused
==========================================================================
