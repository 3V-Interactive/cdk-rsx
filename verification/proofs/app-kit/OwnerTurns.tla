--------------------------- MODULE OwnerTurns ----------------------------
EXTENDS Naturals, Sequences

\* Two candidate images that agree on all declared selectors must give
\* the same decision. Compare actions and replies, not the whole next image.
Depends(before, other, request, View(_), Decide(_, _)) ==
    View(before) = View(other) => Decide(before, request) = Decide(other, request)

\* Snapshot the projection itself before suspension. Include a generation
\* in the view if revoke followed by regrant must invalidate the snapshot.
Fresh(snapshot, current, View(_)) == snapshot = View(current)

\* Each request can choose its action from the latest tentative state.
\* Dispatch returns at least kind and state, as in Rechain!Dispatch or
\* Rechain!Transition. Keep tentative results for checking each prefix.
\* A failed write aborts the *entire* synchronous turn. A business refusal
\* may stop or continue the thunk without undoing earlier writes.
RunWhile(before, requests, Dispatch(_, _), Continue(_)) ==
    LET done(state, results, trapped) ==
            [state |-> state, results |-> results, trapped |-> trapped]
        RECURSIVE Step(_, _, _)
        Step(i, state, results) ==
            IF i > Len(requests) THEN done(state, results, FALSE)
            ELSE LET result == Dispatch(state, requests[i])
                     more == Append(results, result)
                 IN IF result.kind = "trap" THEN done(before, more, TRUE)
                    ELSE IF Continue(result) THEN Step(i + 1, result.state, more)
                    ELSE done(result.state, more, FALSE)
    IN Step(1, before, <<>>)

Run(before, requests, Dispatch(_, _)) ==
    LET proceed(result) == result.kind = "commit"
    IN RunWhile(before, requests, Dispatch, proceed)

\* A host may still roll back the completed thunk. Supply the host rule,
\* e.g. ICRules!Commit. fits is the host message budget, not Takt payload size.
Finish(before, run, returned, fits, Commit(_, _, _, _)) ==
    Commit(before, run.state, returned /\ ~run.trapped, fits)

\* Projection of the supported durable contract and separately rebuilt
\* transient data. Rebuild must not inspect the observed volatile state.
Restored(before, after, Durable(_), Volatile(_), Rebuild(_)) ==
    /\ Durable(after) = Durable(before)
    /\ Volatile(after) = Rebuild(Durable(before))
===========================================================================
