---------------------------- MODULE GatewayDesk ----------------------------
EXTENDS Naturals, Sequences, FiniteSets, TLC
G == INSTANCE ICHttpGateway
CONSTANT Fault
VARIABLES phase, desk, page
vars == <<phase, desk, page>>

Init == /\ phase = "start" /\ desk = [runs |-> <<>>] /\ page = [trusted |-> FALSE]

\* POST /claim carries one sealed application operation, valid before
\* time 1. Its ingress stays valid through time 1. A direct, unsigned
\* call can also reach the update method without going through a query.
Post(signed) ==
    [method |-> "POST", url |-> "/claim", headers |-> <<>>, certificate_version |-> 2,
     body |-> [key |-> 7, expires |-> 1, signed |-> signed]]

Submit(direct) ==
    /\ phase = "start"
    /\ LET req == Post(~direct)
           query == [upgrade |-> TRUE, body |-> [key |-> 9, expires |-> 1, signed |-> TRUE]]
           arg == IF direct THEN G!UpdateArg(req)
                  ELSE IF Fault = "QueryBody" THEN [G!UpdateArg(req) EXCEPT !.body = query.body]
                  ELSE G!Route(req, query).value
       IN desk' = [arg |-> arg, direct |-> direct, active |-> TRUE, now |-> 0,
                   pending |-> {1}, retried |-> 0, known |-> {}, runs |-> <<>>, last |-> "",
                   effects |-> <<>>, receipt |-> FALSE, observed |-> "submitted",
                   verified |-> FALSE, after |-> 0]
    /\ phase' = "post" /\ UNCHANGED page

\* A replica 202 is visible to the agent. A disconnected HTTP client may
\* likewise be uncertain before or after processing. Neither cancels work.
Uncertain ==
    /\ desk.observed = "submitted"
    /\ desk' = [desk EXCEPT !.observed = IF Fault = "TrustAccepted" THEN "paid"
                                        ELSE G!CallEvidence("accepted", FALSE)]

\* The submission label selects the original envelope (1), a fresh
\* nonce (2), or another encoding of the same argument and nonce (3).
\* An HTTP client may submit again even after seeing a successful reply.
Retry(n) ==
    /\ desk.observed \in {"unknown", "paid"} /\ desk.retried = 0
    /\ desk' = [desk EXCEPT !.pending = @ \cup {n}, !.retried = n]

\* Only a verified ingress result for a successful application reply can
\* settle. An unverified success claim may arrive even before processing.
Observe(verified) ==
    /\ desk.observed # "paid"
    /\ verified => desk.last \in {"applied", "duplicate"}
    /\ LET evidence == G!CallEvidence("replied", verified)
       IN desk' = [desk EXCEPT !.verified = verified,
                     !.observed = IF evidence = "replied" \/ Fault = "TrustUnverified"
                                  THEN "paid" ELSE "unknown"]

Process(n) ==
    LET wire == [value |-> desk.arg, encoding |-> IF n = 3 /\ Fault # "CollapseEncoding" THEN 2 ELSE 1]
        id == G!Ingress("desk", "anonymous", wire, IF n = 2 THEN 2 ELSE 1, 1)
        gate == G!Admission(desk.known, id, desk.now)
        run == gate = "new" \/ (gate = "known" /\ Fault = "RepeatIngress")
               \/ (gate = "expired" /\ Fault = "IgnoreIngressExpiry")
        op == id.arg.value.body
        allowed == (op.signed /\ desk.active) \/ Fault = "TrustUpgrade"
        live == desk.now < op.expires \/ Fault = "IgnoreExpiry"
        issue == run /\ allowed /\ live /\ (~desk.receipt \/ Fault = "PerIngress")
        event == [active |-> desk.active, at |-> desk.now]
    IN desk' = [desk EXCEPT !.pending = @ \ {n},
                   !.known = IF run THEN @ \cup {id} ELSE @,
                   !.runs = IF run THEN Append(@, desk.now) ELSE @,
                   !.after = IF desk.observed = "paid" THEN n ELSE @,
                   !.last = IF issue THEN "applied"
                            ELSE IF ~run THEN gate
                            ELSE IF desk.receipt THEN "duplicate" ELSE "refused",
                   !.effects = IF issue THEN Append(@, event) ELSE @,
                   !.receipt = @ \/ issue]

PostStep ==
    /\ phase = "post" /\ UNCHANGED <<phase, page>>
    /\ \/ Uncertain
       \/ \E verified \in BOOLEAN : Observe(verified)
       \/ \E n \in 1..3 : Retry(n)
       \/ \E n \in desk.pending : Process(n)
       \/ /\ desk.active /\ desk.runs = <<>>
          /\ desk' = [desk EXCEPT !.active = FALSE]
       \/ /\ desk.now < 2
          /\ desk' = [desk EXCEPT !.now = @ + 1, !.receipt = FALSE]

\* GET /quote starts with a certified snapshot of zero-valued chunks.
\* A concurrent publish can change the data before any stream callback.
Read(profile, scope, target, count) ==
    /\ phase = "start"
    /\ count > 0 \/ target = "desk"
    /\ phase' = "read" /\ UNCHANGED desk
    /\ page' = [profile |-> profile, scope |-> scope, version |-> 0, evidence |-> "",
                stream |-> G!Start("desk", target, 0, count), trusted |-> FALSE]

ReadStep ==
    LET s == page.stream
        fetch == G!CanFetch(s, page.profile)
        valid == page.scope = "no_certification"
                 \/ (IF Fault = "CheckPrefix" THEN s.body[1] = 0
                     ELSE \A i \in DOMAIN s.body : s.body[i] = 0)
        evidence == G!QueryEvidence(s, page.profile, page.scope, valid)
        trust == G!Bound(s, evidence)
                 \/ (Fault = "TrustVersion" /\ evidence \in {"optOut", "responseOnly"})
                 \/ (Fault = "TrustStream" /\ evidence = "unverifiedStream")
                 \/ (Fault = "TrustForeign" /\ evidence = "requestAndResponse")
    IN /\ phase = "read" /\ UNCHANGED desk
       /\ \/ /\ fetch /\ UNCHANGED phase
             /\ \/ /\ page.version = 0 /\ page' = [page EXCEPT !.version = 1]
                \/ page' = [page EXCEPT !.stream = G!Chunk(s, page.version, s.token - 1)]
          \/ /\ ~fetch /\ phase' = "served"
             /\ page' = [page EXCEPT !.trusted = trust, !.evidence = evidence]

Next ==
    \/ \E direct \in BOOLEAN : Submit(direct)
    \/ \E profile \in {"strict", "v0.6.1"}, target \in {"desk", "foreign"},
          scope \in {"raw", "no_certification", "no_request_certification", "full"},
          count \in {0, 4, 5} : Read(profile, scope, target, count)
    \/ PostStep \/ ReadStep
    \/ /\ phase = "served" /\ UNCHANGED vars
    \/ /\ phase = "post" /\ desk.pending = {} /\ UNCHANGED vars

OnPost == phase = "post"
UpgradeShape ==
    OnPost => desk.arg = [method |-> "POST", url |-> "/claim", headers |-> <<>>,
                          body |-> Post(~desk.direct).body]
Authorization ==
    OnPost => \A i \in DOMAIN desk.effects :
         ~desk.direct /\ desk.effects[i].active /\ desk.effects[i].at = 0
Once == OnPost => Len(desk.effects) <= 1
Admission == OnPost => /\ Len(desk.runs) = Cardinality(desk.known)
                       /\ \A i \in DOMAIN desk.runs : desk.runs[i] <= 1
                       /\ (desk.last = "known" => desk.retried = 1)
Confirmation == OnPost => (desk.observed = "paid" => desk.verified /\ Len(desk.effects) = 1)
BoundContent ==
    page.trusted => /\ page.scope = "full" /\ page.stream.target = "desk"
                    /\ page.stream.token = 0
                    /\ (page.profile = "v0.6.1" => Len(page.stream.body) <= 5)
                    /\ \A i \in DOMAIN page.stream.body : page.stream.body[i] = 0

NeverSameIngress == ~(OnPost /\ desk.retried = 1 /\ desk.last = "known" /\ desk.receipt)
NeverNewIngress == ~(OnPost /\ desk.retried = 2 /\ desk.last = "duplicate" /\ Len(desk.runs) = 2)
NeverLateRetry == ~(OnPost /\ desk.retried = 2 /\ Len(desk.effects) = 1
                    /\ desk.now = 1 /\ desk.last = "refused" /\ ~desk.receipt)
NeverRevoked == ~(OnPost /\ ~desk.direct /\ ~desk.active /\ desk.last = "refused" /\ desk.now = 0)
NeverConfirmed == ~(OnPost /\ desk.observed = "paid" /\ desk.retried = 2 /\ desk.last = "duplicate")
NeverBuffered == ~(page.trusted /\ page.profile = "v0.6.1" /\ Len(page.stream.body) = 5)
NeverFallback == ~(phase = "served" /\ page.evidence = "unverifiedStream" /\ page.scope = "full")
NeverForeign == ~(phase = "served" /\ page.stream.target = "foreign"
                  /\ page.evidence = "requestAndResponse" /\ ~page.trusted)
NeverMixed == ~(phase = "served" /\ page.evidence = "rejected" /\ page.scope = "full"
                /\ page.stream.target = "desk" /\ page.version = 1)
NeverOptOut == ~(phase = "served" /\ page.evidence = "optOut" /\ ~page.trusted)
NeverExpiredIngress == ~(OnPost /\ desk.last = "expired" /\ desk.runs = <<>>)
NeverAfterConfirmation == ~(OnPost /\ desk.after = 1 /\ desk.retried = 2 /\ desk.last = "duplicate")
NeverReencoded == ~(OnPost /\ desk.retried = 3 /\ desk.last = "duplicate" /\ Len(desk.runs) = 2)

\* Project a first successful claim and a second submission after success.
\* These two snapshots do not establish which ingress nonce the gateway used.
Trace ==
    IF OnPost /\ desk.now = 0 /\ desk.observed = "paid" /\ desk.pending = {}
       /\ (desk.retried = 0 \/ (desk.retried = 2 /\ desk.after = 2))
    THEN PrintT(<<"POST", Len(desk.runs), Len(desk.effects), desk.arg.body.key>>)
    ELSE TRUE
============================================================================
