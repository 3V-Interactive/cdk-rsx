-------------------------- MODULE ICCertification --------------------------
EXTENDS Naturals

\* Consumer of canister-scoped certificates. The caller supplies results
\* of decoding, signature verification under the indicated key, and path
\* lookups on that same verified tree. Omitted lookups stay unknown.
\* Use sequences of exact label bytes or their symbolic identities.
Found(value) == [kind |-> "found", value |-> value]
Absent == [kind |-> "absent", value |-> ""]
Error == [kind |-> "error", value |-> ""]
Unknown == [kind |-> "unknown", value |-> ""]
Lookup(tree, path) == IF path \in DOMAIN tree THEN tree[path] ELSE Unknown

\* Root is pinned independently. The age and skew bounds are a client
\* policy in matching time units, independent of any business deadline.
Policy(root, now, maxAge, maxDelegationAge, skew) ==
    [root |-> root, now |-> now, maxAge |-> maxAge,
     maxDelegationAge |-> maxDelegationAge, skew |-> skew]
LOCAL Recent(p, time, age) ==
    /\ time.kind = "found" /\ time.value \in Nat
    /\ time.value + age >= p.now /\ time.value <= p.now + p.skew

\* Supply the key and closed ranges for the SAME subnet in the verified
\* delegation. For v3 read_state use its canister_ranges shard. Project
\* principals to numbers preserving their lexicographic order.
Direct == [depth |-> 0]
Delegate(issuer, verified, time, key, ranges) ==
    [depth |-> 1, issuer |-> issuer, verified |-> verified, time |-> time,
     key |-> key, ranges |-> ranges]
Certificate(signer, verified, delegation, tree) ==
    [signer |-> signer, verified |-> verified, delegation |-> delegation, tree |-> tree]
Authorized(c, p, target) ==
    LET d == c.delegation
    IN /\ c.verified /\ Recent(p, Lookup(c.tree, <<"time">>), p.maxAge)
       /\ IF d.depth = 0 THEN c.signer = p.root
          ELSE /\ d.depth = 1 /\ d.verified /\ d.issuer = p.root
               /\ d.key = Found(c.signer) /\ Recent(p, d.time, p.maxDelegationAge)
               /\ \E r \in d.ranges : r[1] <= target /\ target <= r[2]

\* Request is the ID derived locally from the complete submitted content.
\* Absent means missing at this snapshot. Neither absent nor done reveals
\* the outcome. A rejected request may already have committed an effect.
Status(c, p, target, request) ==
    LET s == Lookup(c.tree, <<"request_status", request, "status">>)
    IN IF ~Authorized(c, p, target) THEN "invalid"
       ELSE CASE s.kind \in {"absent", "unknown"} -> s.kind
              [] s.kind = "found" /\ s.value \in {"received", "processing",
                        "replied", "rejected", "done"} -> s.value
              [] OTHER -> "invalid"
Reply(c, p, target, request, expected) ==
    /\ Status(c, p, target, request) = "replied"
    /\ Lookup(c.tree, <<"request_status", request, "reply">>) = Found(expected)

\* A query can convey a data certificate. Public read_state cannot fetch
\* this path. Supply the digest reconstructed from the entire witness and
\* lookups from that same witness, including any composed tree siblings.
Witness(digest, tree) == [digest |-> digest, tree |-> tree]
Data(c, p, target, witness, path, expected) ==
    /\ Authorized(c, p, target)
    /\ Lookup(c.tree, <<"canister", target, "certified_data">>) = Found(witness.digest)
    /\ Lookup(witness.tree, path) = Found(expected)
============================================================================
