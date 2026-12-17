--------------------------- MODULE ICEnvelope ----------------------------
EXTENDS Naturals, Sequences

\* Ordinary /call and /query after structural decoding. Use exact byte
\* labels for arguments and keys. Distinguish an omitted nonce from an
\* empty blob. Request identity covers all of content, including info.sig.
Omitted == [present |-> FALSE]
Present(bytes) == [present |-> TRUE, bytes |-> bytes]
Info(signer, data, sig) == [present |-> TRUE, signer |-> signer, data |-> data, sig |-> sig]
Content(kind, sender, target, method, arg, nonce, expiry, info) ==
    [kind |-> kind, sender |-> sender, target |-> target, method |-> method,
     arg |-> arg, nonce |-> nonce, expiry |-> expiry, info |-> info]
Anonymous(c) == [content |-> c, signed |-> FALSE]
Signed(c, root, chain, sig) ==
    [content |-> c, signed |-> TRUE, root |-> root, chain |-> chain, sig |-> sig]

\* targets is Omitted or Present(sequence of IDs). permission is the
\* actual field, with "" reserved for omission. An empty list denies all.
Delegate(key, expiry, targets, permission) ==
    [key |-> key, expiry |-> expiry, targets |-> targets, permission |-> permission]
Link(rule, sig) == [rule |-> rule, sig |-> sig]

\* Trusted verifier output. keys maps a key ID to its derived principal
\* and the issuing canister for canister signature keys ("" otherwise).
\* Each domain has its own set of verified <<key, object, signature>>
\* facts. Never populate these sets from unchecked request fields.
Key(principal, issuer) == [principal |-> principal, issuer |-> issuer]
Facts(keys, delegations, requests, attributes) ==
    [keys |-> keys, delegations |-> delegations, requests |-> requests, attributes |-> attributes]

LOCAL Applies(d, c, now) ==
    /\ d.expiry >= now
    /\ d.permission \in {"", "all", "queries"}
    /\ d.permission = "queries" => c.kind = "query"
    /\ IF d.targets.present THEN Len(d.targets.bytes) <= 1000
                               /\ \E i \in DOMAIN d.targets.bytes : d.targets.bytes[i] = c.target
       ELSE TRUE

LOCAL Authenticated(e, f, now) ==
    LET c == e.content
        n == Len(e.chain)
        key(i) == IF i = 0 THEN e.root ELSE e.chain[i].rule.key
    IN /\ n <= 20 /\ c.sender # "anonymous"
       /\ \A i \in 0..n :
           /\ key(i) \in DOMAIN f.keys
           /\ \A j \in 0..(i-1) : key(j) # key(i)
       /\ f.keys[e.root].principal = c.sender
       /\ \A i \in 1..n :
           LET link == e.chain[i]
           IN /\ Applies(link.rule, c, now)
              /\ <<key(i-1), link.rule, link.sig>> \in f.delegations
       /\ <<key(n), c, e.sig>> \in f.requests
       /\ IF c.info.present THEN
               /\ c.info.signer # "" /\ f.keys[e.root].issuer = c.info.signer
               /\ <<e.root, c.info.data, c.info.sig>> \in f.attributes
          ELSE TRUE

\* The reviewed replica exempts anonymous /query requests from the
\* ingress expiry check. A replicated query submitted via /call counts
\* as a call. Pass the validator's current horizon in clock units.
Valid(e, f, now, horizon) ==
    LET c == e.content
    IN /\ c.kind \in {"call", "query"}
       /\ c.expiry \in Nat /\ now \in Nat /\ horizon \in Nat
       /\ (c.nonce.present => Len(c.nonce.bytes) <= 32)
       /\ ((c.kind = "query" /\ c.sender = "anonymous") \/ c.expiry \in now..(now+horizon))
       /\ IF e.signed THEN Authenticated(e, f, now)
          ELSE c.sender = "anonymous" /\ ~c.info.present

\* Project only after successful validation. A downstream canister sees
\* its immediate peer. The upstream callback retains the original origin.
Peer(principal) == [caller |-> principal, signer |-> "", data |-> ""]
Identity(c) ==
    IF c.info.present THEN [caller |-> c.sender, signer |-> c.info.signer, data |-> c.info.data]
    ELSE Peer(c.sender)
==========================================================================
