------------------------------ MODULE ICRules ------------------------------
\* Message effects are staged until the message returns and fits its budget.
\* The old image includes already committed peer effects only by reference.
\* Rollback here never rewinds the peer, elapsing time or the cycles spent.
Commit(old, proposed, returns, fits) ==
    IF returns /\ fits THEN proposed ELSE old

\* Only a successful call_perform in a committed message creates a
\* callback obligation. This does not guarantee that Wasm will run.
Dispatched(performed, status, returns, fits) ==
    Commit(FALSE, performed /\ status = 0, returns, fits)

\* A trapping callback and its optional cleanup run with no intervening
\* application message. Cleanup reads the image from BEFORE the callback.
Callback(old, tentative, clean(_), returned, cleaned) ==
    IF returned THEN tentative
    ELSE Commit(old, clean(old), cleaned, TRUE)

\* Consume a response once. The caller supplies its application image
\* after system bookkeeping. If execution cannot start, even a registered
\* cleanup gets no opportunity to release the application's reservation.
HandleResponse(old, tentative, clean(_), canExecute, returned, cleaned) ==
    IF canExecute THEN Callback(old, tentative, clean, returned, cleaned)
    ELSE old

\* Sender-side Store scopes are synchronous. Rust may continue immediately
\* after a poll. Suspending with a live view is a contract violation.
EndScope(borrowed, drop) == IF drop THEN FALSE ELSE borrowed
=============================================================================
