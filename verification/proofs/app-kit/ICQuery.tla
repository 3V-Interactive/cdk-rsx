----------------------------- MODULE ICQuery ------------------------------
EXTENDS Naturals, TLC
LOCAL Cy == INSTANCE ICCycles
LOCAL IC == INSTANCE ICRules

\* A snapshot maps canister IDs to images. For replicated queries supply
\* the state just before execution. For a user query choose one certified
\* snapshot for the graph. Model later changes to live state separately.
\* ready includes installation, running status and adequate funding.
Image(subnet, ready, wasm) == [subnet |-> subnet, ready |-> ready, wasm |-> wasm]
Admits(mode, kind, ready) ==
    ready /\ CASE mode = "query" -> kind \in {"ordinary", "composite"}
               [] mode \in {"replicated", "transform"} -> kind = "ordinary"
               [] OTHER -> FALSE

LOCAL Frame(profile, snapshot, mode, root, sender, target, kind, depth) ==
    [profile |-> profile, snapshot |-> snapshot, mode |-> mode, root |-> root,
     sender |-> sender, target |-> target, kind |-> kind, depth |-> depth,
     work |-> snapshot[target].wasm, callback |-> FALSE, pending |-> {}, outcome |-> "open"]

Enter(profile, snapshot, mode, root, sender, kind) ==
    IF Assert(profile \in {"Spec", "Replica"} /\ root \in DOMAIN snapshot /\
              Admits(mode, kind, snapshot[root].ready), "Inadmissible query entry")
    THEN Frame(profile, snapshot, mode, root, sender, root, kind, 0) ELSE FALSE

\* Availability of data_certificate_copy bytes. A recursive call back
\* to the root qualifies too. This says nothing about proof validity.
Certificate(f) == f.mode = "query" /\ f.target = f.root /\ ~f.callback

\* Spec prose gives query methods zero. The reviewed implementation
\* propagates the actual incoming deadline on a replicated query.
\* This is a transport deadline. It cannot authorize a business effect.
Deadline(f, incoming) ==
    IF f.mode = "replicated" /\ f.profile = "Replica" THEN incoming ELSE 0

\* A replicated query can accept incoming cycles before answering. It
\* discards Wasm writes even on a normal return or explicit rejection.
\* A successful execution requires a version bump. Other increments may
\* occur independently. Deliver or expire the returned attachment via ICCycles.
Replicated(f, attached, limit, returned, fits) ==
    LET c == Cy!Start(attached)
    IN IF Assert(f.mode = "replicated" /\ attached \in Nat /\ limit \in Nat,
                 "Expected a replicated query with a natural cycle amount")
       THEN [wasm |-> f.snapshot[f.target].wasm, bump |-> returned /\ fits,
             cycles |-> Cy!EndTurn(c, Cy!Accept(c, limit), returned, fits, TRUE)]
       ELSE FALSE

\* Use composite exports for portable code. The reviewed replica uses
\* the stateful query API for nested ordinary exports as well.
CanCall(f) ==
    /\ f.mode = "query" /\ f.outcome = "open"
    /\ f.kind = "composite" \/ (f.profile = "Replica" /\ f.depth > 0)

\* Dispatch one ordinary canister request from a composite graph. Calls
\* cannot attach cycles. Limit checks are abstract guards. A blocked
\* edge never invokes the child. Model malformed inputs and fees outside.
Route(f, target, kind, maxDepth, fits) ==
    IF ~CanCall(f) THEN "trap"
    ELSE IF ~fits \/ f.depth >= maxDepth THEN "limit"
    ELSE IF target \notin DOMAIN f.snapshot THEN "reject"
    ELSE IF f.snapshot[target].subnet # f.snapshot[f.root].subnet
         THEN IF f.profile = "Spec" THEN "abort" ELSE "reject"
    ELSE IF Admits("query", kind, f.snapshot[target].ready) THEN "invoke" ELSE "reject"

Child(f, target, kind, maxDepth, fits) ==
    IF Assert(Route(f, target, kind, maxDepth, fits) = "invoke", "Unavailable query child")
    THEN Frame(f.profile, f.snapshot, "query", f.root, f.target, target, kind, f.depth + 1)
    ELSE FALSE

\* Only calls addressed to aaaaa-aa. Check the decoded target on the
\* caller's subnet and authorization for the calling canister. For
\* list_canisters, local denotes the caller's own subnet inventory.
Management(f, method, local, authorized) ==
    /\ CanCall(f) /\ local /\ authorized
    /\ method \in {"canister_status", "canister_metrics", "canister_info",
                   "fetch_canister_logs", "list_canisters"}

\* The initial method returned without answering and sent the given
\* successful calls. Each suspended caller owns a different work image.
Wait(f, work, issued) ==
    IF Assert(CanCall(f) /\ f.pending = {} /\ issued # {}, "Expected fresh query calls")
    THEN [f EXCEPT !.work = work, !.pending = issued] ELSE f

\* Consume a child response (including a reject). An answer ends this
\* branch, abandoning siblings. The spec pseudocode ends the branch on a
\* callback trap too. In the reviewed replica a sibling may still answer
\* and observe successful cleanup. Never publish work to replicated state.
Resume(f, id, issued, work, answer, returned, cleanup(_), cleaned) ==
    LET remaining == (f.pending \ {id}) \cup (IF returned THEN issued ELSE {})
        result == CASE ~returned /\ (f.profile = "Spec" \/ remaining = {}) -> "failed"
                    [] returned /\ answer # "none" -> answer
                    [] remaining = {} -> "noReply"
                    [] OTHER -> "open"
    IN IF Assert(CanCall(f) /\ id \in f.pending /\ issued \cap f.pending = {} /\
                 answer \in {"reply", "reject", "none"}, "Invalid query callback")
       THEN [f EXCEPT !.callback = TRUE, !.outcome = result,
                !.work = IC!Callback(@, work, cleanup, returned, cleaned),
                !.pending = IF result = "open" THEN remaining ELSE {}]
       ELSE f
============================================================================
