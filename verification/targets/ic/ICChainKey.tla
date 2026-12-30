---------------------------- MODULE ICChainKey -----------------------------
EXTENDS Naturals, Sequences, TLC

\* Symbolic, exact byte labels. Canister IDs here are already validated.
\* Use an ordered sequence of labels for signing paths, <<context>> for
\* vetKD. Optional fields use <<>> for absent and <<value>> for present.
Key(algorithm, name) == [algorithm |-> algorithm, name |-> name]
Blob(label, size) == [label |-> label, size |-> size]
LOCAL Ecdsa == {"secp256k1", "secp256r1"}
LOCAL Schnorr == {"bip340secp256k1", "ed25519"}
LOCAL Vet == "bls12_381_g2"
Scope(owner, key, path) == [owner |-> owner, key |-> key, path |-> path]
PathAllowed(profile, n) ==
    /\ Assert(profile \in {"Spec", "Replica"}, "Unrecognized path profile")
    /\ n \in 0..(IF profile = "Spec" THEN 255 ELSE 254)

\* Supply the facts at the serving subnet for this exact key. fee is
\* the applicable quote (zero where exempt), limit the current queue cap.
Service(key, held, enabled, transcript, queued, limit, fee) ==
    [key |-> key, held |-> held, enabled |-> enabled, transcript |-> transcript,
     queued |-> queued, limit |-> limit, fee |-> fee]
LOCAL Available(profile, kind, key, path, net) ==
    /\ kind = "canister" /\ net.key = key /\ net.held
    /\ IF key.algorithm = Vet THEN Len(path) = 1
       ELSE key.algorithm \in Ecdsa \cup Schnorr /\ PathAllowed(profile, Len(path))

\* A public lookup may explicitly select another owner. On the reviewed
\* replica a subnet holding a disabled vetKD key may serve the lookup.
Public(profile, kind, caller, target, key, path, net) ==
    LET owner == IF target = <<>> THEN caller ELSE target[1]
        ok == /\ Available(profile, kind, key, path, net) /\ Len(target) <= 1
              /\ key.algorithm # Vet \/ profile = "Replica" \/ net.enabled
    IN IF ok THEN <<Scope(owner, key, path)>> ELSE <<>>

\* ECDSA takes a digest, Schnorr a message and optional BIP341 root.
\* The transport key selects a recipient, not a different underlying
\* vetKey. validTransport below includes the encoding check.
Sign(key, path, payload, aux) ==
    [method |-> IF key.algorithm \in Ecdsa THEN "sign_with_ecdsa" ELSE "sign_with_schnorr",
     key |-> key, path |-> path, payload |-> payload, aux |-> aux, recipient |-> <<>>]
Derive(key, context, input, transport) ==
    [method |-> "vetkd_derive_key", key |-> key, path |-> <<context>>,
     payload |-> input, aux |-> <<>>, recipient |-> <<transport>>]
Identity(caller, q) ==
    [method |-> q.method, scope |-> Scope(caller, q.key, q.path),
     payload |-> q.payload, aux |-> q.aux]
Binding(caller, q) == [identity |-> Identity(caller, q), recipient |-> q.recipient]

LOCAL Shape(q, validTransport) ==
    LET a == q.key.algorithm
    IN CASE q.method = "sign_with_ecdsa" ->
                a \in Ecdsa /\ q.payload.size = 32 /\ q.aux = <<>> /\ q.recipient = <<>>
         [] q.method = "sign_with_schnorr" ->
                /\ a \in Schnorr /\ q.recipient = <<>>
                /\ q.aux = <<>> \/ (a = "bip340secp256k1" /\ Len(q.aux) = 1
                                     /\ q.aux[1].size \in {0, 32})
         [] q.method = "vetkd_derive_key" ->
                a = Vet /\ Len(q.recipient) = 1 /\ validTransport /\ q.aux = <<>>
         [] OTHER -> FALSE

\* The profile controls the path limit. Both use the replica's dynamic
\* service checks. Admission creates a pending request, never a result.
\* remaining is attached payment net of the service fee only.
Admit(profile, kind, caller, q, net, attached, validTransport) ==
    LET ok == /\ Available(profile, kind, q.key, q.path, net) /\ net.enabled
              /\ Shape(q, validTransport) /\ (q.key.algorithm # Vet \/ net.transcript)
              /\ net.queued < net.limit /\ attached >= net.fee
        charge == IF ok THEN net.fee ELSE 0
    IN [ok |-> ok, charge |-> charge, remaining |-> attached - charge,
        pending |-> IF ok THEN <<Binding(caller, q)>> ELSE <<>>]

\* Application policy. The grant comes from trusted application state.
\* verified is an independent fact about the observed binding, including
\* the recipient for encrypted delivery. Retain the original generation
\* across await. Do not rely on a signature covering local metadata.
Grant(user, generation, deadline, binding) ==
    [user |-> user, generation |-> generation, deadline |-> deadline, binding |-> binding]
Authorized(grant, user, now, binding) ==
    grant.user = user /\ now < grant.deadline /\ grant.binding = binding
CanRelease(saved, current, now, observed, verified) ==
    verified /\ saved = current /\ Authorized(saved, current.user, now, observed)
\* Expiry or a disabled key can yield SYS_TRANSIENT before consensus
\* checks for a finished signature. The reject alone cannot rule it out.
SignatureMayExist(q, reject) ==
    /\ q.method \in {"sign_with_ecdsa", "sign_with_schnorr"}
    /\ reject \in {"SYS_UNKNOWN", "SYS_TRANSIENT", "CANISTER_ERROR"}
============================================================================
