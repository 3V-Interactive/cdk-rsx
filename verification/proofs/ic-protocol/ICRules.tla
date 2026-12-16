------------------------------ MODULE ICRules ------------------------------
\* Message effects are staged until the message returns and fits its budget.
\* The old image includes already committed peer effects only by reference.
\* Rollback here never rewinds the peer, elapsing time or the cycles spent.
Commit(old, proposed, returns, fits) ==
    IF returns /\ fits THEN proposed ELSE old

\* Only a successful call_perform in a committed message creates a
\* callback obligation. A subsequent system rejection still invokes it.
Dispatched(performed, status, returns, fits) ==
    Commit(FALSE, performed /\ status = 0, returns, fits)

\* A trapping callback and its optional cleanup run with no intervening
\* application message. Cleanup reads the image from BEFORE the callback.
Callback(old, tentative, clean(_), returned, cleaned) ==
    IF returned THEN tentative
    ELSE Commit(old, clean(old), cleaned, TRUE)

\* Sender-side Store scopes are synchronous. Rust may continue immediately
\* after a poll. Suspending with a live view is a contract violation.
EndScope(borrowed, drop) == IF drop THEN FALSE ELSE borrowed
=============================================================================
