------------------------------ MODULE Recovery ------------------------------
EXTENDS Naturals

\* One durable row per authenticated business key. Include peer, payload,
\* expiry and all other immutable parameters in the saved request.
Open == [kind |-> "Open"]
Decision(request, kind) == [kind |-> kind, request |-> request]

\* Reading an empty row gives a snapshot. Fencing an empty row writes a
\* terminal decision which every future delivery must respect.
Inspect(row, request) ==
    IF row = Open THEN Decision(request, "Unseen")
    ELSE IF row.request = request THEN row ELSE Decision(request, "Conflict")

Fence(row, request) ==
    IF row = Open THEN Decision(request, "Fenced") ELSE row

\* Commit the returned row and the indicated effect in ONE peer turn.
\* A business refusal is final here. A transient failure must leave the
\* entire image unchanged. Look up prior decisions even after expiry.
Receive(row, request, now, available) ==
    LET apply == row = Open /\ now < request.expires /\ available
    IN [row |-> IF apply THEN Decision(request, "Applied") ELSE Fence(row, request),
        apply |-> apply]

\* Use the authenticated source of the callback, separate from its body.
\* Record the returned decision and settle once in the same local turn.
Resolve(saved, request, source, answer) ==
    IF saved = Open /\ source = request.peer
       /\ answer.kind \in {"Applied", "Fenced"} /\ answer.request = request
    THEN answer ELSE saved
=============================================================================
