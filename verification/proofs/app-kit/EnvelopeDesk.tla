--------------------------- MODULE EnvelopeDesk --------------------------
EXTENDS Naturals, Sequences, TLC
E == INSTANCE ICEnvelope
I == INSTANCE ICIngress
CONSTANT Fault
VARIABLES phase, test, now, role, identity, req
vars == <<phase, test, now, role, identity, req>>

\* An editor can publish with a current permit issued by the club.
\* The delegation, the ingress and the permit have distinct lifetimes.
Keys == [i \in 1..4 |-> CASE i = 1 -> E!Key("alice", "club")
                          [] i = 4 -> E!Key("guest", "other")
                          [] OTHER -> E!Key(ToString(i), "")]
Accepted == {"direct", "delegated", "query", "public", "publicQuery", "noClaim", "foreign", "scope"}
Denied == {"badArg", "badClaim", "leafClaim", "badIssuer", "badRoot", "badLink",
           "wrongTarget", "emptyTargets", "queryOnly", "expiredLink", "cycle", "expiredCall",
           "replicatedQuery", "longNonce", "signedAnonymous"}

\* Construct a small corpus of verifier facts separately from the received
\* envelope. The root signs the role assertion. The last session key
\* signs the entire request, including that assertion's signature.
Example(s) ==
    LET public == s \in {"public", "publicQuery", "expiredCall"}
        kind == IF s \in {"query", "publicQuery"} THEN "query" ELSE "call"
        method == IF s \in {"query", "replicatedQuery", "publicQuery"} THEN "read" ELSE "publish"
        root == IF s = "foreign" THEN 4 ELSE 1
        sender == IF public \/ s = "signedAnonymous" THEN "anonymous"
                  ELSE IF s = "badRoot" THEN "guest" ELSE Keys[root].principal
        target == IF s = "wrongTarget" THEN 8 ELSE 7
        permission == IF s \in {"query", "replicatedQuery", "queryOnly"} THEN "queries" ELSE "all"
        first == E!Delegate(2, IF s = "expiredLink" THEN 0 ELSE 1,
                            E!Present(IF s = "emptyTargets" THEN <<>> ELSE <<7>>), permission)
        \* The faulty projection drops restrictions from the earlier
        \* signed link but still checks both key bindings.
        a == IF Fault = "FinalLink" THEN [first EXCEPT !.targets = E!Omitted, !.permission = "all"]
             ELSE first
        b == E!Delegate(IF s = "cycle" THEN root ELSE 3, 3, E!Omitted, "all")
        chain == IF s = "direct" THEN <<>> ELSE <<E!Link(a,"one"), E!Link(b,"two")>>
        last == IF s = "direct" THEN root ELSE b.key
        issuer == IF s = "badIssuer" THEN "other" ELSE Keys[root].issuer
        data == IF s = "scope" THEN "other-desk" ELSE "desk-editor"
        info == IF public \/ s = "noClaim" THEN E!Omitted ELSE E!Info(issuer, data, "role")
        nonce == E!Present(IF s = "longNonce" THEN [i \in 1..33 |-> 0] ELSE <<1>>)
        c == E!Content(kind, sender, target, method, "post", nonce,
                       IF s \in {"expiredCall", "publicQuery"} THEN 0 ELSE 3, info)
        wire == IF s = "badArg" THEN [c EXCEPT !.arg = "other"] ELSE c
        signed == IF s = "badArg" /\ Fault = "SkipBinding" THEN wire ELSE c
        parent == IF s = "badLink" THEN root ELSE 2
        claimKey == IF s = "leafClaim" THEN last ELSE root
        claim == IF s = "badClaim" THEN "unrelated" ELSE data
        proofs == E!Facts(Keys, {<<root,a,"one">>, <<parent,b,"two">>},
                          {<<last,signed,"request">>}, {<<claimKey,claim,"role">>})
        auth == IF public THEN E!Anonymous(wire) ELSE E!Signed(wire, root, chain, "request")
    IN [auth |-> auth, facts |-> proofs]

Init ==
    /\ phase = "new" /\ test = "" /\ now = 1 /\ role = TRUE
    /\ identity = E!Peer("") /\ req = I!Entry(3)

Verify(s) ==
    LET x == Example(s)
        e == x.auth
        c == e.content
        ok == E!Valid(e, x.facts, IF Fault = "OldTime" THEN 0 ELSE now, 3)
    IN /\ phase = "new" /\ test' = s
       /\ phase' = IF ~ok THEN "denied" ELSE IF c.kind = "call" THEN "queued" ELSE "read"
       /\ identity' = IF ok THEN E!Identity(c) ELSE identity
       /\ req' = IF phase' = "queued" THEN I!Receive(I!Entry(c.expiry), now) ELSE req
       /\ UNCHANGED <<now, role>>

\* No signing key, delegation expiry or envelope signature is in this
\* policy's inputs. A trusted issuer's exact permit expires at tick 3.
CanPublish(who) ==
    /\ who.caller # "anonymous"
    /\ (who.signer = "club" \/ Fault = "AnyIssuer")
    /\ (who.data = "desk-editor" \/ Fault = "AnyClaim")
    /\ (role \/ Fault = "SkipRevocation") /\ (now < 3 \/ Fault = "OldPermit")

Execute ==
    /\ phase = "queued" /\ I!CanStart(req, now)
    /\ phase' = IF CanPublish(identity) THEN "posted" ELSE "refused"
    /\ req' = I!Respond(I!Start(req, now), now, "replied", phase')
    /\ UNCHANGED <<now, test, role, identity>>

Forward ==
    /\ phase = "posted"
    /\ identity' = IF Fault = "CarryClaim" THEN identity ELSE E!Peer("desk")
    /\ phase' = IF CanPublish(identity') THEN "forwarded" ELSE "blocked"
    /\ UNCHANGED <<now, test, role, req>>

Next ==
    \/ \E s \in Accepted \cup Denied : Verify(s)
    \/ Execute \/ Forward
    \/ /\ phase = "queued" /\ now < 3 /\ now' = now + 1
       /\ UNCHANGED <<phase, test, role, identity, req>>
    \/ /\ phase = "queued" /\ role /\ role' = FALSE
       /\ UNCHANGED <<phase, test, now, identity, req>>
    \/ /\ phase \in {"denied", "refused", "read", "blocked"} /\ UNCHANGED vars

Validation == phase # "new" => (phase = "denied") = (test \in Denied)
Publication == phase = "posted" => test \in {"direct", "delegated"} /\ role /\ now < 3
PeerIsolation == phase # "forwarded"

\* Boundary controls count target entries before removing duplicates.
WithinLimits(n, m) ==
    LET c == E!Content("call", "0", 7, "read", "post", E!Present([i \in 1..32 |-> 0]), 3, E!Omitted)
        targets == E!Present([i \in 1..m |-> 7])
        d(i) == E!Delegate(i, 1, IF i = 1 THEN targets ELSE E!Omitted, "")
        e == E!Signed(c, 0, [i \in 1..n |-> E!Link(d(i),i)], "sig")
        proof == E!Facts([i \in 0..n |-> E!Key(ToString(i),"")],
                         {<<i-1,d(i),i>> : i \in 1..n}, {<<n,c,"sig">>}, {})
    IN E!Valid(e, proof, 1, 2)
Limits == phase = "new" => WithinLimits(20,1000) /\ ~WithinLimits(21,1) /\ ~WithinLimits(1,1001)

NeverDelegated == ~(test = "delegated" /\ phase = "posted" /\ now = 2 /\ identity.caller = "alice")
NeverQuery == ~(test = "query" /\ phase = "read")
NeverReplicated == ~(test = "replicatedQuery" /\ phase = "denied")
NeverAnonymous == ~(test = "public" /\ phase = "refused")
NeverForeign == ~(test = "foreign" /\ phase = "refused" /\ role /\ now = 1)
NeverTarget == ~(test = "wrongTarget" /\ phase = "denied")
NeverRevoked == ~(test = "delegated" /\ phase = "refused" /\ ~role /\ now = 1)
NeverExpiredPermit == ~(test = "direct" /\ phase = "refused" /\ role /\ now = 3)
NeverPeer == ~(phase = "blocked" /\ identity.caller = "desk" /\ identity.data = "")
==========================================================================
