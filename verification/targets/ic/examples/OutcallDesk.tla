---------------------------- MODULE OutcallDesk ----------------------------
EXTENDS Naturals, Sequences, FiniteSets
H == INSTANCE ICHttpOutcall
IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES scenario, ticket, votes, answer, deliveries, effects, desk, callback, credited, aged
vars == <<scenario, ticket, votes, answer, deliveries, effects, desk, callback, credited, aged>>

\* One POST with an immutable order key. The provider authenticates the
\* operation, applies it at most once and signs a receipt for that key.
\* One malicious delegate can fabricate an HTTP 200 but cannot sign.
Post == [H!Request("POST", 24, 128) EXCEPT
             !.message = H!Size(1, 16, 24, 8), !.transform = "caller"]
Request(k) ==
    CASE k = "badVerb" -> [Post EXCEPT !.method = "DELETE"]
      [] k = "foreign" -> [Post EXCEPT !.transform = "other"]
      [] k = "single" -> [Post EXCEPT !.replicated = FALSE]
      [] k \in {"metered", "exhausted"} ->
           [Post EXCEPT !.version = 2, !.replicated = k = "metered"]
      [] OTHER -> Post

\* Symbolic quotes. Legacy costs five. V2 reserves two units per node
\* for the four-node request, or one for the underfunded delegate.
Network == [H!Subnet(4, 5) EXCEPT !.payg = TRUE, !.base = 2, !.maxUsage = 8]
Payment(k) == CASE k = "underpaid" -> 4 [] k = "exhausted" -> 3 [] OTHER -> 11

\* Size and timing boundaries, a disabled pricing version, a free
\* subnet and duplicate accounting. Use small symbolic cycle units.
ASSUME
    LET c == H!Begin(Request("metered"), Network, 11)
        settled == H!Report(c, {1, 2, 3}, 4)
        raw == H!Size(1, 8, 12, 117)
    IN /\ H!Fits(H!Size(64, 8192, 49152, 1950848), 2000000)
       /\ ~H!Fits(H!Size(65, 8192, 49152, 1950848), 2000000)
       /\ ~H!Fits(H!Size(1, 8193, 8193, 0), 2000000)
       /\ ~H!Fits(H!Size(64, 8192, 49153, 0), 2000000)
       /\ ~H!Fits(H!Size(64, 8192, 49152, 1950849), 2000000)
       /\ H!Response(Post, raw, "raw", TRUE, 12, "ok", "reject") = "reject"
       /\ H!Decide(c, <<>>, 60, "ready") = "pending"
       /\ H!Decide(c, <<>>, 61, "ready") = "timeout"
       /\ H!Candidates(c, <<>>, 60, "ready") = {}
       /\ H!Candidates(c, <<"a","a","a">>, 61, "ready") = {"timeout", "a"}
       /\ H!Candidates(c, <<"a","a","b","b">>, 60, "exhausted") = {"divergence", "outOfCycles"}
       /\ H!Decide(c, <<"a","a","b","b">>, 60, "exhausted") = "divergence"
       /\ H!ReplyBound(H!Request("GET", 24, 0)) = 1024 /\ H!RejectMessageBound = 1024
       /\ H!Begin(Request("metered"), H!Subnet(4, 5), 11).charge = 5
       /\ H!Begin(Post, [Network EXCEPT !.free = TRUE], 11).refund = 11
       /\ H!Report(settled, {2}, 1) = settled
       /\ H!ReleaseMissing(settled, 59) = settled

Init ==
    /\ aged = FALSE
    /\ scenario = "idle" /\ ticket = [admitted |-> FALSE]
    /\ votes = <<>> /\ answer = "pending" /\ deliveries = 0 /\ effects = 0
    /\ desk = "reserved" /\ callback = "pending" /\ credited = 0
Submit ==
    /\ scenario' \in {"post", "single", "metered", "exhausted", "badVerb", "foreign", "underpaid"}
    /\ ticket' = H!Begin(IF Fault = "AllowVerb" /\ scenario' = "badVerb" THEN Post
                         ELSE Request(scenario'), Network, Payment(scenario'))
    /\ UNCHANGED <<votes, answer, deliveries, effects, desk, callback, credited, aged>>

\* Node numbers follow observation order. The transform strips a varying
\* timestamp, preserving a signed receipt or a review status. One extra
\* byte in the encoded result can turn the same POST into a reject.
Hit ==
    /\ deliveries' = deliveries + 1
    /\ effects' = IF Fault = "NoDedup" THEN effects + 1 ELSE 1
Observe(label) ==
    /\ ticket.admitted /\ answer = "pending" /\ Len(votes) < Cardinality(ticket.nodes)
    /\ label \in CASE scenario = "post" -> {"signed", "review", "oversize"}
                   [] scenario = "single" -> {"signed", "forged"}
                   [] OTHER -> {"signed"}
    /\ IF label = "forged" THEN /\ votes' = Append(votes, label)
                                 /\ UNCHANGED <<deliveries, effects>>
       ELSE /\ Hit
            /\ votes' = Append(votes, H!Response(Request(scenario), H!Size(1, 8, 12, 88),
                        <<label, Len(votes)>>, TRUE, IF label = "oversize" THEN 129 ELSE 128,
                        label, "transformReject"))
    /\ UNCHANGED <<scenario, ticket, answer, desk, callback, credited, aged>>

\* Spend one unit per responding node plus one to deliver a metered
\* success. The delegate in "exhausted" has spent its only unit already.
Finish(age) ==
    /\ answer = "pending"
    /\ LET budget == IF scenario = "exhausted" /\ votes # <<>> THEN "exhausted" ELSE "ready"
           choices == CASE Fault = "FirstShare" /\ scenario = "post" /\ Len(votes) = 1 -> {votes[1]}
                        [] Fault = "EarlyTimeout" /\ ticket.admitted /\ age = 60 -> {"timeout"}
                        [] OTHER -> H!Candidates(ticket, votes, age, budget)
       IN \E result \in choices :
           LET signers == CASE result = "timeout" -> {}
                            [] result \in {"outOfCycles", "divergence"} -> DOMAIN votes
                            [] OTHER -> H!Support(votes, result)
               spent == Cardinality(signers) + (IF scenario = "metered" /\ result = "signed" THEN 1 ELSE 0)
           IN /\ answer' = result /\ ticket' = H!Report(ticket, signers, spent)
    /\ aged' = (ticket.admitted /\ age > 60)
    /\ UNCHANGED <<scenario, votes, deliveries, effects, desk, callback, credited>>

\* A management timeout is a reject. The example uses guaranteed wait,
\* so the caller gets the ordinary response refund before its callback.
Clean(old) == IF old = "reserved" THEN "held" ELSE "invalid"
Respond(how) ==
    /\ answer # "pending" /\ callback = "pending"
    /\ LET next == CASE answer = "signed" \/ (answer = "forged" /\ Fault = "TrustSingle") -> "paid"
                     [] answer = "preflight" \/ (answer = "timeout" /\ Fault = "ReleaseTimeout") -> "released"
                     [] OTHER -> "held"
       IN desk' = IC!HandleResponse(desk, next, Clean, TRUE, how = "return", TRUE)
    /\ callback' = how
    /\ credited' = ticket.refund + (IF Fault = "SpendBudget" THEN H!Outstanding(ticket) ELSE 0)
    /\ UNCHANGED <<scenario, ticket, votes, answer, deliveries, effects, aged>>

\* One still-in-flight copy may reach the server even after the callback.
Late ==
    /\ ticket.admitted /\ callback # "pending" /\ deliveries = Len(votes)
    /\ deliveries < Cardinality(ticket.nodes) /\ Hit
    /\ UNCHANGED <<scenario, ticket, votes, answer, desk, callback, credited, aged>>
Settle ==
    /\ answer # "pending" /\ H!Outstanding(ticket) > 0
    /\ (\/ \E i \in DOMAIN votes \ ticket.reported : ticket' = H!Report(ticket, {i}, 1)
        \/ ticket' = H!ReleaseMissing(ticket, 60))
    /\ UNCHANGED <<scenario, votes, answer, deliveries, effects, desk, callback, credited, aged>>
Next ==
    IF scenario = "idle" THEN Submit
    ELSE \/ \E label \in {"signed", "review", "oversize", "forged"} : Observe(label)
         \/ \E age \in {60, 61} : Finish(age)
         \/ \E how \in {"return", "cleanup"} : Respond(how)
         \/ Late \/ Settle
         \/ /\ callback # "pending" /\ UNCHANGED vars

Admission == scenario # "idle" =>
    /\ ticket.admitted = (scenario \notin {"badVerb", "foreign", "underpaid"})
    /\ ticket.charge = CASE ~ticket.admitted -> 0
                         [] scenario \in {"metered", "exhausted"} -> 2
                         [] OTHER -> 5
    /\ (~ticket.admitted => deliveries = 0)
Quorum ==
    answer \in {"signed", "review", "transformReject", "forged"} =>
        Cardinality({i \in DOMAIN votes : votes[i] = answer}) >=
            (IF scenario \in {"single", "exhausted"} THEN 1 ELSE 3)
Once == effects <= 1
TimeoutEligible == answer = "timeout" => aged
Evidence ==
    /\ (desk = "paid" => answer = "signed" /\ effects = 1)
    /\ (desk = "released" => effects = 0)
    /\ (callback = "cleanup" => desk = "held")
Credit == scenario # "idle" =>
    /\ H!Accounting(ticket)
    /\ credited = IF callback = "pending" THEN 0
                  ELSE CASE scenario = "metered" -> 1 [] scenario = "exhausted" -> 0
                         [] ticket.admitted /\ ~ticket.payg -> 6 [] OTHER -> Payment(scenario)

NeverTransformed == ~(scenario = "post" /\ Len(votes) = 3 /\ desk = "paid")
NeverDivergence == ~(answer = "divergence" /\ effects = 1 /\ desk = "held")
NeverLate == ~(scenario = "post" /\ answer = "timeout" /\ votes = <<>> /\ effects = 1 /\ desk = "held")
NeverOversize == ~(answer = "transformReject" /\ effects = 1 /\ desk = "held")
NeverForged == ~(answer = "forged" /\ effects = 0 /\ desk = "held")
NeverBudget == ~(answer = "outOfCycles" /\ effects = 1 /\ desk = "held")
NeverRefund == ~(scenario = "metered" /\ Len(votes) = 3 /\ desk = "paid"
                 /\ ticket.pooled = 4 /\ credited = 1)
NeverCleanup == ~(callback = "cleanup" /\ answer = "signed" /\ credited = 6 /\ effects = 1)
NeverAgedQuorum == ~(scenario = "post" /\ aged /\ answer = "signed" /\ desk = "paid")
=============================================================================
