--------------------------- MODULE ICHttpOutcall ---------------------------
EXTENDS Naturals, FiniteSets, TLC

\* aaaaa-aa.http_request after a committed send. Normalize omitted fields
\* to replicated = TRUE, limit = 2000000 and version = 1. Sizes are bytes.
\* Keep the actual request key and the provider's state in the app.
Size(count, longestField, headerBytes, bodyBytes) ==
    [count |-> count, longest |-> longestField, headers |-> headerBytes, body |-> bodyBytes]
Fits(m, limit) ==
    /\ m.count \in 0..64 /\ m.longest \in 0..8192 /\ m.headers \in 0..49152
    /\ m.body \in Nat /\ m.headers + m.body <= limit /\ limit \in 0..2000000
Request(method, urlBytes, limit) ==
    [method |-> method, urlBytes |-> urlBytes, message |-> Size(0, 0, 0, 0),
     limit |-> limit, replicated |-> TRUE, transform |-> "none", version |-> 1]

\* Reviewed replica's response content bounds. Success allows Candid
\* overhead. A management HTTP reject message has its own bound, excluding
\* the reject code. This does not size arbitrary IC system errors.
ReplyBound(r) == r.limit + 1024
RejectMessageBound == 1024

\* Caller supplies the active schedule's quote for this request. Legacy
\* includes the response limit even for one delegated node. For v2 set
\* payg, base and maxUsage (total usage cap, excluding the base fee).
\* permittedCanister means a canister on the handling subnet or the NNS
\* subnet. Ingress cannot issue this management request.
Subnet(n, legacy) ==
    [size |-> n, enabled |-> TRUE, slot |-> TRUE, permittedCanister |-> TRUE,
     free |-> FALSE, legacy |-> legacy, payg |-> FALSE, base |-> 0, maxUsage |-> 0]

\* Inputs are decoded and sizes are truthful. URL parsing, HTTPS and
\* header syntax can still fail at the adapter AFTER admission.
Valid(r, env) ==
    /\ env.permittedCanister /\ env.enabled /\ env.slot /\ env.size > 0
    /\ r.transform \in {"none", "caller"} /\ r.urlBytes \in 0..8192
    /\ Fits(r.message, 2000000) /\ r.limit \in 0..2000000
    /\ (r.method \in {"GET", "HEAD", "POST"}
        \/ (~r.replicated /\ r.method \in {"PUT", "DELETE", "PATCH"}))

\* Node IDs are ordinals within the assigned committee. In delegated
\* mode 1 denotes the chosen node. refund travels with the management
\* response. It is not yet a caller credit, especially for bounded waits.
Begin(r, env, attached) ==
    LET v2 == r.version = 2 /\ env.payg
        fee == IF env.free THEN 0 ELSE IF v2 THEN env.base ELSE env.legacy
        ok == /\ Assert({env.size, fee, env.maxUsage, attached} \subseteq Nat,
                        "Expected natural http_request sizes and charges")
              /\ Valid(r, env) /\ attached >= fee
        n == IF ~ok THEN 0 ELSE IF r.replicated THEN env.size ELSE 1
        left == IF ok THEN attached - fee ELSE attached
        cap == IF env.maxUsage < left THEN env.maxUsage ELSE left
        share == IF ok /\ v2 /\ ~env.free THEN cap \div n ELSE 0
    IN [admitted |-> ok, nodes |-> 1..n, attached |-> attached, payg |-> v2 /\ ~env.free,
        charge |-> IF ok THEN fee ELSE 0, allowance |-> share, refund |-> left - n * share,
        reported |-> {}, used |-> 0, pooled |-> 0]

\* Call separately on each honest node. Supply the actual raw size and
\* post-transform encoded size. The system query runs on the caller with
\* aaaaa-aa as caller. A failed transform, network or budget check can
\* yield a reject even if the provider already applied the operation.
Response(r, size, raw, returned, encodedBytes, transformed, reject) ==
    IF ~Fits(size, r.limit) THEN reject
    ELSE IF r.transform = "none" THEN raw
    ELSE IF returned /\ encodedBytes \in 0..r.limit THEN transformed ELSE reject

\* votes maps distinct verified signers to response identities. Use
\* different string labels for different encoded replies or rejects.
\* The five control labels below are reserved. Budget = "ready" when
\* the candidate is funded, "wait" while more shares could help, and
\* "exhausted" only with evidence no remaining result can be funded.
Support(votes, value) == {i \in DOMAIN votes : votes[i] = value}
LOCAL Voted(c, votes, elapsed, budget) ==
    LET n == Cardinality(c.nodes)
        faults == IF n = 0 THEN 0 ELSE (n - 1) \div 3
        labels == {votes[i] : i \in DOMAIN votes}
        enough == {x \in labels : Cardinality(Support(votes, x)) >= n - faults}
        split == labels # {} /\ \A x \in labels :
                    Cardinality(DOMAIN votes \ Support(votes, x)) > faults
        valid == /\ DOMAIN votes \subseteq c.nodes /\ elapsed \in Nat /\ labels \subseteq STRING
                 /\ labels \cap {"preflight", "timeout", "divergence", "outOfCycles", "pending"} = {}
                 /\ (budget = "ready" \/ (c.payg /\ budget \in {"wait", "exhausted"}))
    IN IF ~Assert(valid, "Invalid http_request votes or budget") THEN "invalid"
       ELSE IF ~c.admitted THEN "preflight"
       ELSE IF enough # {} /\ budget = "ready" THEN CHOOSE x \in enough : TRUE
       ELSE IF split THEN "divergence"
       ELSE "pending"

\* For an open request, validation checks the age of a timeout but need
\* not reject an otherwise valid response just because it is old. Choose
\* at most one result. A funding proof is valid independently of a
\* divergence proof. Waiting is always a separate scheduler action.
Candidates(c, votes, elapsed, budget) ==
    ({Voted(c, votes, elapsed, budget)} \ {"pending"})
    \cup (IF c.admitted /\ budget = "exhausted" THEN {"outOfCycles"} ELSE {})
    \cup (IF c.admitted /\ elapsed > 60 THEN {"timeout"} ELSE {})

\* Ordinary builder choice with room for this result, in whole seconds.
\* No guarantee on block inclusion time or subsequent callback execution.
Decide(c, votes, elapsed, budget) ==
    LET choices == Candidates(c, votes, elapsed, budget)
    IN IF "timeout" \in choices THEN "timeout"
       ELSE IF "divergence" \in choices THEN "divergence"
       ELSE IF choices = {} THEN "pending" ELSE CHOOSE result \in choices : TRUE

\* Use after the management response is produced. Apply its initial
\* collective report before any asynchronous singleton reports.
\* Pooled refunds still need routing to a live canister.
Report(c, signers, spent) ==
    LET amount == c.allowance * Cardinality(signers)
    IN IF ~c.payg \/ signers \subseteq c.reported THEN c
       ELSE IF Assert(signers \subseteq c.nodes /\ signers \cap c.reported = {}
                      /\ spent \in 0..amount, "Invalid http_request spend report")
            THEN [c EXCEPT !.reported = @ \cup signers, !.used = @ + spent,
                           !.pooled = @ + amount - spent]
            ELSE c
ReleaseMissing(c, sinceResponse) ==
    IF sinceResponse >= 60 THEN Report(c, c.nodes \ c.reported, 0) ELSE c
Outstanding(c) == c.allowance * Cardinality(c.nodes \ c.reported)
Accounting(c) ==
    /\ c.reported \subseteq c.nodes
    /\ c.attached = c.charge + c.refund + Outstanding(c) + c.used + c.pooled
    /\ c.used \in Nat /\ c.pooled \in Nat /\ c.refund \in Nat
=============================================================================
