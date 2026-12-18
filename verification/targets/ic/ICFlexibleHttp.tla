--------------------------- MODULE ICFlexibleHttp ---------------------------
EXTENDS Naturals, Sequences, FiniteSets, TLC
H == INSTANCE ICHttpOutcall

\* aaaaa-aa.flexible_http_request after a committed send. No selectable
\* pricing_version or is_replicated. Use Default when replication is absent.
Counts(total, minimum, maximum) ==
    [total |-> total, minimum |-> minimum, maximum |-> maximum]
Default(n) == Counts(n, (2 * n) \div 3 + 1, n)
Request(method, urlBytes, limit) ==
    [method |-> method, urlBytes |-> urlBytes, message |-> H!Size(0, 0, 0, 0),
     limit |-> limit, transform |-> "none"]
ValidCounts(k, n) ==
    /\ k.total \in 1..n /\ k.minimum \in 0..k.maximum /\ k.maximum \in 0..k.total
ValidMethod(method, k) ==
    \/ method \in {"GET", "HEAD", "POST"}
    \/ method \in {"PUT", "DELETE", "PATCH"} /\ k.minimum = k.total /\ k.maximum = k.total

\* Supply base and capped usage in env for the actual request and subnet,
\* and the delivery rates per byte and per body above minimum for that
\* subnet. Use small exact units in TLC. Delegate common admission and
\* accounting to H. Its method gate is replaced by ValidMethod above.
Begin(r, k, env, attached, perByte, perExtra) ==
    LET enabled == /\ env.enabled /\ (env.payg \/ env.free)
                   /\ ValidCounts(k, env.size) /\ ValidMethod(r.method, k)
        common == [method |-> "POST", urlBytes |-> r.urlBytes, message |-> r.message,
                   limit |-> r.limit, transform |-> r.transform, version |-> 2, replicated |-> TRUE]
        billing == [env EXCEPT !.enabled = enabled, !.size = IF enabled THEN k.total ELSE 0]
    IN [counts |-> k, money |-> H!Begin(common, billing, attached),
        perByte |-> perByte, perExtra |-> perExtra]

\* Per-node raw affordability can be tighter than the request limit.
\* After transform it is dissemination that must still be affordable.
Node(r, size, raw, affordableBytes, returned, encodedBytes, transformed, funded, reject) ==
    IF funded /\ size.headers + size.body <= affordableBytes
    THEN H!Response(r, size, raw, returned, encodedBytes, transformed, reject)
    ELSE reject

\* A map from committee ordinals to distinct authenticated shares. content
\* is encoded content length. entry includes the response and proof framing
\* for the payload estimate. The pricing overhead is a separate quantity.
Share(ok, value, content, entry, spent) ==
    [ok |-> ok, value |-> value, content |-> content, entry |-> entry, spent |-> spent]
PayloadLimit == 2097152
LOCAL Excess(n, m) == IF n > m THEN n - m ELSE 0
LOCAL Nodes(v, ok) == {i \in DOMAIN v : v[i].ok = ok}
LOCAL Threshold(k, ok) == IF ok THEN k.minimum ELSE k.total - k.minimum + 1
RECURSIVE Sum(_, _, _)
Sum(v, ids, field) ==
    IF ids = {} THEN 0
    ELSE LET i == CHOOSE j \in ids : TRUE
         IN v[i][field] + Sum(v, ids \ {i}, field)

\* Choose the minimum possible number of known bodies assuming every
\* unreported node can still provide the requested kind of response.
LOCAL Required(c, v, ok) ==
    LET unseen == Cardinality(c.money.nodes \ DOMAIN v)
        known == Excess(Threshold(c.counts, ok), unseen)
    IN {s \in SUBSET Nodes(v, ok) : Cardinality(s) = known}
TooLarge(c, v) ==
    /\ Required(c, v, TRUE) # {}
    /\ \A s \in Required(c, v, TRUE) : Sum(v, s, "entry") > PayloadLimit

LOCAL Delivery(c, n, bytes) ==
    c.perByte * (181 * n + bytes) + c.perExtra * Excess(n, c.counts.minimum)
OutOfCycles(c, v) ==
    LET remaining == c.counts.total * c.money.allowance - Sum(v, DOMAIN v, "spent")
    IN /\ c.money.payg
       /\ \A ok \in BOOLEAN : \A s \in Required(c, v, ok) :
           Delivery(c, Threshold(c.counts, ok), Sum(v, s, "content")) > remaining

\* Only the message projection reaches the application. An err is a reply.
\* Error reasons are internal categories. Wire diagnostics may be optional.
LOCAL Result(kind, reason, responses, details, money) ==
    [message |-> [kind |-> kind, reason |-> reason, responses |-> responses, details |-> details],
     money |-> money]
LOCAL Wait(c) == Result("pending", "", <<>>, {}, c.money)

\* order nominates delivered signers. Other shares can help pay for
\* delivery without contributing a body. Their spends still count.
LOCAL Bodies(c, v, ok, order, extra, room) ==
    LET ids == {order[i] : i \in DOMAIN order}
        signers == ids \cup extra
        n == Len(order)
        eligible == /\ Cardinality(ids) = n /\ ids \subseteq Nodes(v, ok)
                    /\ ids \cap extra = {} /\ extra \subseteq DOMAIN v
                    /\ n >= Threshold(c.counts, ok) /\ (~ok \/ n <= c.counts.maximum)
                    /\ Sum(v, ids, "entry") <= room
        spent == Sum(v, signers, "spent") + Delivery(c, n, Sum(v, ids, "content"))
        money == H!Report(c.money, signers, spent)
    IN IF ~eligible THEN Wait(c)
       ELSE IF c.money.payg /\ spent > Cardinality(signers) * c.money.allowance THEN Wait(c)
       ELSE IF ok THEN Result("ok", "", [i \in DOMAIN order |-> v[order[i]].value], {}, money)
       ELSE Result("err", "too_many_rejects", <<>>, ids, money)

\* Check ONE proposed result for an open call. Waiting remains possible.
\* room is the remaining entry budget after fixed and extra proof framing.
\* The ordinary builder sees a share first and prefers an overdue timeout.
\* Validation can accept a zero-minimum empty group with no signers or a
\* funded response that arrives late. Neither view promises any order.
Evaluate(c, v, claim, order, extra, elapsed, room, profile) ==
    LET seen == DOMAIN v
        valid == /\ profile \in {"builder", "validation"} /\ elapsed \in Nat
                 /\ room \in 0..PayloadLimit /\ {c.perByte, c.perExtra} \subseteq Nat
                 /\ seen \subseteq c.money.nodes
                 /\ \A i \in seen : /\ v[i].ok \in BOOLEAN /\ v[i].content \in 0..v[i].entry
                                    /\ v[i].spent \in Nat
                                    /\ (~c.money.payg \/ v[i].spent <= c.money.allowance)
        timeout == Result("err", "timeout", <<>>, {}, c.money)
    IN IF ~c.money.admitted THEN Result("reject", "preflight", <<>>, {}, c.money)
       ELSE IF ~Assert(valid, "Invalid flexible HTTP inputs") THEN Wait(c)
       ELSE IF elapsed > 60 /\ (claim = "timeout" \/ profile = "builder") THEN timeout
       ELSE IF profile = "builder" /\ seen = {} THEN Wait(c)
       ELSE IF claim \in {"ok", "too_many_rejects"} THEN Bodies(c, v, claim = "ok", order, extra, room)
       ELSE IF (claim = "responses_too_large" /\ TooLarge(c, v))
            \/ (claim = "out_of_cycles" /\ OutOfCycles(c, v))
       THEN Result("err", claim, <<>>, seen, H!Report(c.money, seen, Sum(v, seen, "spent")))
       ELSE Wait(c)

\* Apply later singleton reports and release missing ones using
\* ICHttpOutcall!Report and ReleaseMissing on the result's money field.
=============================================================================
