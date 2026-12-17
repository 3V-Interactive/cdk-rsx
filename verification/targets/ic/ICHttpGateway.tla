--------------------------- MODULE ICHttpGateway ---------------------------
EXTENDS Naturals, Sequences

\* Inbound HTTP. Start with the canister-facing request after gateway
\* normalization. An upgrade discards the query reply and sends a new
\* ingress. The update reply's upgrade flag has no effect.
UpdateArg(req) ==
    [method |-> req.method, url |-> req.url, headers |-> req.headers, body |-> req.body]

Route(req, reply) ==
    IF reply.upgrade THEN [kind |-> "update", value |-> UpdateArg(req)]
    ELSE [kind |-> "query", value |-> reply]

\* Symbolic request identity for an update without sender_info. Actual
\* request IDs hash the content. Use a label for exact encoded arg bytes.
\* Distinct encodings may decode to the same application operation.
Ingress(target, sender, arg, nonce, expiry) ==
    [canister_id |-> target, method_name |-> "http_request_update", arg |-> arg,
     sender |-> sender, nonce |-> nonce, ingress_expiry |-> expiry]

\* Abstract processing gate for an otherwise admissible, synchronous
\* update. Keep known IDs through expiry. Only "new" enters the handler.
Admission(known, request, now) ==
    IF request \in known THEN "known"
    ELSE IF now > request.ingress_expiry THEN "expired" ELSE "new"

\* The replica call endpoint can return 202 before a certified result.
\* A certified rejection does not establish that no effects committed.
CallEvidence(status, verified) ==
    IF verified /\ status \in {"replied", "rejected"} THEN status ELSE "unknown"

\* Token 0 denotes no further callback. Each chunk is one symbolic value.
\* The stream is independent of TCP chunking. Set target = origin if
\* no callback is specified. The callback method is assumed callable.
Start(origin, target, first, token) ==
    [origin |-> origin, target |-> target, body |-> <<first>>, token |-> token]

\* A strict gateway rejects a foreign callback. The inspected v0.6.1
\* protocol library instead calls the supplied principal. If a token is
\* still present after four callbacks it falls back to unverified streaming.
CanFetch(s, profile) ==
    s.token # 0 /\ (s.target = s.origin \/ profile = "v0.6.1")

Chunk(s, piece, nextToken) ==
    [s EXCEPT !.body = Append(@, piece), !.token = nextToken]

Fallback(s, profile) ==
    profile = "v0.6.1" /\ (Len(s.body) > 5 \/ (Len(s.body) = 5 /\ s.token # 0))

\* Query responses only. The caller supplies the outcome of checking the
\* certificate and its exact expression against the assembled bytes. A
\* valid v2 expression may authenticate an opt-out or just the response.
QueryEvidence(s, profile, scope, valid) ==
    CASE s.target # s.origin /\ profile # "v0.6.1" -> "rejected"
      [] OTHER -> IF Fallback(s, profile) THEN "unverifiedStream"
                  ELSE IF s.token # 0 THEN "pending"
                  ELSE IF scope = "raw" THEN "unchecked"
                  ELSE IF ~valid THEN "rejected"
                  ELSE CASE scope = "no_certification" -> "optOut"
                         [] scope = "no_request_certification" -> "responseOnly"
                         [] scope = "full" -> "requestAndResponse"
                         [] OTHER -> "unchecked"

\* Example strict consumer. "full" must cover all application-relevant
\* fields. Call this only where the verification evidence is observable.
Bound(s, evidence) ==
    s.target = s.origin /\ s.token = 0 /\ evidence = "requestAndResponse"
============================================================================
