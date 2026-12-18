----------------------------- MODULE ICInstall -----------------------------
EXTENDS Naturals, Sequences, TLC

\* Atomic install_code on a routed ordinary or rented subnet. Cloud
\* Engine administrators have additional authority outside this profile.
\* Heap, stable data and globals
\* are application projections. Timer 0 is inactive. Supply the actual
\* minimum pages and execution-mode bound (both 0 for no declared memory).
Code(id, marker, minimum, limit, heap, globals) ==
    [id |-> id, marker |-> marker, minimum |-> minimum, limit |-> limit,
     heap |-> heap, globals |-> globals]
Empty(id, blankStable) ==
    [id |-> id, installed |-> FALSE, code |-> Code("", "none", 0, 0, 0, 0),
     pages |-> 0, heap |-> 0, globals |-> 0, blank |-> blankStable,
     stable |-> blankStable, certified |-> <<>>, timer |-> 0, version |-> 0,
     callbacks |-> {}]

\* For canister senders only. Use {} or {version} at dispatch. Never
\* compare the supplied value to the target or recheck it at delivery.
SenderVersion(supplied, atSend) == supplied = {} \/ supplied = {atSend}
Request(mode, memory, skip) == [mode |-> mode, memory |-> memory, skip |-> skip]
LOCAL Marked(marker, profile) ==
    marker = "private" \/ (profile = "Replica" /\ marker = "public")
Persistence(old, candidate, memory, profile) ==
    /\ (Marked(old.marker, profile) => memory # "omitted")
    /\ (memory = "keep" => Marked(candidate.marker, profile))

\* Hook results are provisional. A trap discards even earlier stages.
\* Use Pass for missing hooks. Supply pure operators for pre, start,
\* init and post. Only pre and init/post can change timer or certified
\* data. Callback registrations belong to the system across all modes.
Hook(s, returned) == [image |-> s, returned |-> returned]
Pass(s) == Hook(s, TRUE)
LOCAL Returned(s, result, starting) ==
    LET x == result.image
    IN /\ result.returned
       /\ Assert(/\ x.id = s.id /\ x.installed = s.installed /\ x.code = s.code
                 /\ x.version = s.version /\ x.callbacks = s.callbacks /\ x.blank = s.blank
                 /\ x.pages \in s.pages..s.code.limit /\ x.timer \in Nat
                 /\ Len(x.certified) <= 32
                 /\ (starting => x.timer = s.timer /\ x.certified = s.certified),
                 "Invalid install hook projection")

LOCAL Rebuild(s, code, request) ==
    LET upgrade == request.mode = "upgrade"
        keep == upgrade /\ request.memory = "keep"
    IN [s EXCEPT !.installed = TRUE, !.code = code, !.version = @ + 1,
                 !.pages = IF keep THEN @ ELSE code.minimum,
                 !.heap = IF keep THEN @ ELSE code.heap,
                 !.globals = code.globals, !.timer = 0,
                 !.stable = IF upgrade THEN @ ELSE s.blank,
                 !.certified = IF upgrade THEN @ ELSE <<>>]

\* Supply the authenticated sender separately from the request and a
\* current ICManagement target. Assume decoded arguments, valid code,
\* stable routing and an available install slot. fits checks the final
\* resources, including the configured memory and freezing limits.
\* The outcome describes a management decision, not caller knowledge.
Apply(old, target, sender, request, code, profile, pre(_), start(_), init(_), post(_), fits(_)) ==
    LET upgrade == request.mode = "upgrade"
        valid == /\ old.id = target.id /\ old.version \in Nat
                 /\ profile \in {"Spec", "Replica"}
                 /\ request.mode \in {"install", "reinstall", "upgrade"}
                 /\ request.memory \in {"omitted", "keep", "replace"} /\ request.skip \in BOOLEAN
                 /\ (~upgrade => request.memory = "omitted" /\ ~request.skip)
                 /\ code.marker \in {"none", "private", "public"}
                 /\ code.limit \in Nat /\ code.minimum \in 0..code.limit
        fail(reason) == [image |-> old, outcome |-> reason]
    IN IF ~Assert(valid, "Invalid install_code model input") THEN fail("invalid")
       ELSE IF sender \notin target.policy.controllers THEN fail("authority")
       ELSE IF (request.mode = "install" /\ old.installed) \/ (upgrade /\ ~old.installed)
            THEN fail("mode")
       ELSE LET saved == IF upgrade /\ ~request.skip THEN pre(old) ELSE Pass(old)
            IN IF ~Returned(old, saved, FALSE) THEN fail("pre")
               ELSE IF upgrade /\ ~Persistence(old.code, code, request.memory, profile)
                    THEN fail("persistence")
               ELSE LET fresh == Rebuild(saved.image, code, request)
                    IN IF fresh.pages \notin code.minimum..code.limit THEN fail("geometry")
                       ELSE LET started == start(fresh)
                            IN IF ~Returned(fresh, started, TRUE) THEN fail("start")
                               ELSE LET end == IF upgrade THEN post(started.image) ELSE init(started.image)
                                    IN IF ~Returned(started.image, end, FALSE)
                                       THEN fail(IF upgrade THEN "post" ELSE "init")
                                       ELSE IF ~fits(end.image) THEN fail("resources")
                                       ELSE [image |-> end.image, outcome |-> "ok"]
=============================================================================
