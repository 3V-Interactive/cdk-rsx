------------------------------ MODULE KeyDesk ------------------------------
EXTENDS Naturals, Sequences, TLC
C == INSTANCE ICChainKey
CONSTANT Fault
VARIABLES q, stage, epoch, now, outcome, released, err
vars == <<q, stage, epoch, now, outcome, released, err>>

\* The vault grants Alice one operation. Signing labels stand for the
\* exact application domain, action and unique operation encoded by the
\* vault. A vetKD grant additionally fixes Alice's transport key.
Path == <<"vault", "alice">>
E == C!Sign(C!Key("secp256k1", "k1"), Path, C!Blob("digest7", 32), <<>>)
B == C!Sign(C!Key("bip340secp256k1", "k2"), Path, C!Blob("order7", 8), <<C!Blob("", 0)>>)
S == C!Sign(C!Key("ed25519", "k2"), Path, C!Blob("order7", 8), <<>>)
V == C!Derive(C!Key("bls12_381_g2", "k3"), "vault", C!Blob("file7", 5), "alice-pk")
Net == C!Service(q.key, TRUE, TRUE, TRUE, 1, 2, 3)
Expected == C!Binding("vault", q)
Saved == C!Grant("alice", 1, 2, Expected)
Init ==
    /\ q \in {E, B, S, V} /\ stage = "start" /\ epoch = 1 /\ now = 1
    /\ outcome = "" /\ released = FALSE /\ err = ""

\* Probe one service boundary at a time. Test disabled lookup separately
\* because public and private requests use different routing rules.
Probe(test) ==
    LET env == CASE test = "disabled" -> [Net EXCEPT !.enabled = FALSE]
                 [] test = "missing" -> [Net EXCEPT !.held = FALSE]
                 [] test = "full" -> [Net EXCEPT !.queued = 2]
                 [] test = "transcript" -> [Net EXCEPT !.transcript = FALSE]
                 [] test = "exempt" -> [Net EXCEPT !.fee = 0]
                 [] OTHER -> Net
        req == CASE test = "short" -> [q EXCEPT !.payload.size = 31]
                 [] test = "aux" -> [q EXCEPT !.aux = <<C!Blob("x", 1)>>]
                 [] test = "edAux" -> [q EXCEPT !.aux = <<C!Blob("", 0)>>]
                 [] OTHER -> q
        kind == IF test = "ingress" THEN "user" ELSE "canister"
        pay == CASE test = "underpaid" -> 2 [] test = "exempt" -> 0 [] OTHER -> 4
        r == C!Admit("Replica", kind, "vault", req, env, pay, test # "badKey")
        accepted == r.ok \/ (Fault = "IgnoreQueue" /\ test = "full")
                         \/ (Fault = "IgnoreFee" /\ test = "underpaid")
                         \/ (Fault = "BadAux" /\ test = "edAux")
        fee == IF Fault = "ChargeReject" THEN env.fee ELSE r.charge
        expect == test = "exempt"
    IN /\ stage = "start"
       /\ (test \in {"badKey", "transcript"} => q = V)
       /\ (test = "short" => q = E) /\ (test = "aux" => q = B) /\ (test = "edAux" => q = S)
       /\ stage' = "probe" /\ outcome' = test
       /\ err' = IF accepted # expect \/ r.pending # (IF expect THEN <<Expected>> ELSE <<>>)
                 THEN "eligible" ELSE IF fee # 0 \/ r.remaining # pay THEN "fees" ELSE ""
       /\ UNCHANGED <<q, epoch, now, released>>

Lookups ==
    LET held == [Net EXCEPT !.enabled = FALSE]
        other == C!Scope("other", q.key, q.path)
        explicit(p) == C!Public(p, "canister", "vault", <<"other">>, q.key, q.path, held)
        local == C!Public("Replica", "canister", "vault", <<>>, q.key, q.path, Net)
        p == IF Fault = "SpecOnly" THEN "Spec" ELSE "Replica"
        checks == /\ explicit(p) = <<other>> /\ local = <<Expected.identity.scope>>
                  /\ explicit("Spec") = (IF q = V THEN <<>> ELSE <<other>>)
                  /\ C!Public(p, "user", "vault", <<>>, q.key, q.path, Net) = <<>>
                  /\ C!PathAllowed("Spec", 255) /\ ~C!PathAllowed("Spec", 256)
                  /\ C!PathAllowed(p, 254) /\ ~C!PathAllowed(p, 255)
    IN /\ stage = "start" /\ stage' = "lookup"
       /\ err' = IF checks THEN "" ELSE "profile"
       /\ UNCHANGED <<q, epoch, now, outcome, released>>

\* Reject unauthorized proposals before asking the service for anything.
Submit(user, swap) ==
    LET request == IF swap THEN [q EXCEPT !.recipient = <<"eve-pk">>] ELSE q
        b == C!Binding("vault", request)
        who == IF Fault = "TrustPublic" THEN "alice" ELSE user
        checked == IF Fault = "AnyRecipient" THEN Expected ELSE b
        authorized == C!Authorized(Saved, who, now, checked)
        a == C!Admit("Replica", "canister", "vault", request, Net, 4, TRUE)
        ok == /\ authorized = (user = "alice" /\ ~swap)
              /\ a.ok /\ a.pending = <<b>>
              /\ IF swap THEN b.identity = Expected.identity /\ b # Expected ELSE TRUE
    IN /\ stage = "start" /\ (swap => q = V)
       /\ stage' = IF authorized THEN "pending" ELSE "denied"
       /\ outcome' = IF swap THEN "swap" ELSE user
       /\ err' = IF ~ok THEN "authority" ELSE IF a.charge # 3 \/ a.remaining # 1 THEN "fees" ELSE ""
       /\ UNCHANGED <<q, epoch, now, released>>

Change ==
    /\ stage = "pending"
    /\ \/ /\ epoch < 3 /\ epoch' = epoch + 1 /\ now' = now
       \/ /\ now = 1 /\ now' = 2 /\ epoch' = epoch
    /\ UNCHANGED <<q, stage, outcome, released, err>>

\* Model a callback followed by the application handing a result to
\* its consumer. Mix-ups include a valid proof for a different request.
Deliver(test) ==
    LET received == CASE test = "owner" -> [Expected EXCEPT !.identity.scope.owner = "other"]
                      [] test = "path" -> [Expected EXCEPT !.identity.scope.path = <<"orders">>]
                      [] test = "key" -> [Expected EXCEPT !.identity.scope.key.name = "old"]
                      [] test = "payload" -> [Expected EXCEPT !.identity.payload.label = "other"]
                      [] test = "aux" -> [Expected EXCEPT !.identity.aux = <<>>]
                      [] test = "recipient" -> [Expected EXCEPT !.recipient = <<"eve-pk">>]
                      [] OTHER -> Expected
        observed == IF (Fault = "OtherOwner" /\ test = "owner") \/ (Fault = "OtherPath" /\ test = "path")
                       \/ (Fault = "OtherInput" /\ test = "payload") \/ (Fault = "DropAux" /\ test = "aux")
                       \/ (Fault = "WrongRecipient" /\ test = "recipient") THEN Expected ELSE received
        verified == test # "invalid" \/ Fault = "Unchecked"
        current == [Saved EXCEPT !.user = IF epoch = 2 THEN "revoked" ELSE @,
                                 !.generation = IF Fault = "IgnoreEpoch" THEN 1 ELSE epoch]
        t == IF Fault = "IgnoreExpiry" THEN 1 ELSE now
    IN /\ stage = "pending" /\ (test = "recipient" => q = V) /\ (test = "aux" => q = B)
       /\ released' = C!CanRelease(Saved, current, t, observed, verified)
       /\ outcome' = test /\ stage' = "returned" /\ UNCHANGED <<q, epoch, now, err>>

Reject(code) ==
    /\ stage = "pending" /\ q # V
    /\ stage' = IF C!SignatureMayExist(q, code) /\ Fault # "RejectAsAbsent" THEN "held" ELSE "retry"
    /\ outcome' = code /\ UNCHANGED <<q, epoch, now, released, err>>

Next ==
    \/ \E t \in {"disabled", "missing", "full", "ingress", "underpaid", "exempt",
                "short", "aux", "edAux", "badKey", "transcript"} : Probe(t)
    \/ Lookups
    \/ \E u \in {"alice", "eve"}, swap \in BOOLEAN : Submit(u, swap)
    \/ Change
    \/ \E k \in {"valid", "owner", "path", "key", "payload", "aux", "recipient", "invalid"} : Deliver(k)
    \/ \E c \in {"SYS_UNKNOWN", "SYS_TRANSIENT", "CANISTER_ERROR"} : Reject(c)
    \/ /\ stage \notin {"start", "pending"} /\ UNCHANGED vars

Eligible == err # "eligible"
Fees == err # "fees"
Profile == err # "profile"
Authority == err # "authority"
ExactResult == released => stage = "returned" /\ outcome = "valid"
CurrentGrant == (stage = "returned" /\ outcome = "valid") => (released = (epoch = 1 /\ now = 1))
Uncertainty == stage # "retry"

NeverEcdsa == ~(q = E /\ released)
NeverBip341 == ~(q = B /\ released)
NeverEd25519 == ~(q = S /\ released)
NeverVetKey == ~(q = V /\ released)
NeverSwapped == ~(stage = "denied" /\ outcome = "swap")
NeverRegranted == ~(stage = "returned" /\ outcome = "valid" /\ epoch = 3 /\ now = 1 /\ ~released)
NeverExpired == ~(stage = "returned" /\ outcome = "valid" /\ epoch = 1 /\ now = 2 /\ ~released)
NeverUnknown == ~(stage = "held" /\ q = E /\ outcome = "SYS_UNKNOWN")
NeverTransient == ~(stage = "held" /\ q = E /\ outcome = "SYS_TRANSIENT")
NeverError == ~(stage = "held" /\ q = S /\ outcome = "CANISTER_ERROR")
NeverProfiles == ~(stage = "lookup" /\ q = V /\ err = "")
NeverFull == ~(stage = "probe" /\ outcome = "full" /\ err = "")
============================================================================
