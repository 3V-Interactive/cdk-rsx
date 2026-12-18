--------------------------- MODULE ICProvision ----------------------------
EXTENDS Naturals, Sequences, FiniteSets, TLC
LOCAL M == INSTANCE ICManagement
LOCAL I == INSTANCE ICInstall

\* Use this at the canister sender, before create_canister or update_settings.
\* A mismatched sender_canister_version cannot reach the target. In the
\* abstract rule the sender turn fails. In the reviewed replica a local
\* reject can be queued instead. Neither case checks the target's version.
Dispatch(profile, supplied, atSend) ==
    IF I!SenderVersion(supplied, atSend) THEN "send"
    ELSE CASE profile = "Spec" -> "rollback" [] profile = "Replica" -> "reject"

\* A single provisioning subnet with fixed effective admins. The factory
\* passes the current creation quote and a system-selected candidate ID.
\* used is ghost history for freshness, independent of the live dictionary.
Subnet(id, admins, fee) == [id |-> id, admins |-> admins, fee |-> fee]
Empty == [used |-> {}, live |-> [i \in {} |-> FALSE]]
Fresh(s, id) == id \notin s.used

\* Optional fields are {} or {value}. For controllers, {<<>>} removes
\* every controller. Check the vector length BEFORE collapsing duplicates.
Settings(controllers, compute) == [controllers |-> controllers, compute |-> compute]
LOCAL Valid(p) ==
    /\ Cardinality(p.controllers) <= 1 /\ Cardinality(p.compute) <= 1
    /\ \A xs \in p.controllers : Len(xs) <= 10
    /\ p.compute \subseteq 0..100
LOCAL Patch(item, p) ==
    LET selected == UNION {{xs[i] : i \in DOMAIN xs} : xs \in p.controllers}
    IN [item EXCEPT !.target.policy.controllers = IF p.controllers = {} THEN @ ELSE selected,
                    !.compute = IF p.compute = {} THEN @ ELSE CHOOSE c \in p.compute : TRUE]

\* Management responses before delivery. Only the original attachment
\* contributes to refund. Discarded includes reserved balances on deletion.
LOCAL Result(s, outcome, refund, fee, discarded, bump) ==
    [state |-> s, outcome |-> outcome, refund |-> refund, fee |-> fee,
     discarded |-> discarded, bump |-> bump]
LOCAL Fail(s, reason, amount) == Result(s, reason, amount, 0, 0, FALSE)

\* Call through aaaaa-aa. The origin class and sender are authenticated.
\* fits includes capacity, freezing checks and the reserved cycles limit.
\* On success the target is running and empty. Use ICInstall!Empty for
\* its execution image. Version starts at zero.
Create(s, net, origin, sender, id, amount, p, reserve, fits) ==
    LET allowed == origin \in {"local", "nns"} \/ (origin = "ingress" /\ sender \in net.admins)
        valid == /\ {amount, reserve, net.fee} \subseteq Nat
                 /\ origin \in {"local", "nns", "remote", "ingress"}
                 /\ origin = "ingress" => amount = 0
    IN IF ~Assert(valid, "Invalid creation inputs") THEN Fail(s, "invalid", amount)
       ELSE IF ~allowed THEN Fail(s, "denied", amount)
       ELSE IF ~Valid(p) THEN Fail(s, "settings", amount)
       ELSE IF ~Fresh(s, id) THEN Fail(s, "unavailable", amount)
       ELSE IF ~fits \/ amount < net.fee + reserve THEN Fail(s, "resources", amount)
       ELSE LET owner == M!Policy({sender}, net.admins, {}, FALSE)
                target == M!Target(id, net.id, owner, amount - net.fee - reserve)
                child == Patch([target |-> target, compute |-> 0, reserved |-> reserve], p)
                live == [i \in DOMAIN s.live \cup {id} |-> IF i = id THEN child ELSE s.live[i]]
            IN Result([s EXCEPT !.used = @ \cup {id}, !.live = live], "ok", 0, net.fee, 0, FALSE)

\* Supply the routed ID and current authorization, regardless of earlier
\* status reads. extra is additional storage reservation from the target.
\* This subset excludes settings with a separate resize instruction charge.
Update(s, id, sender, amount, p, extra, fits) ==
    IF ~Assert({amount, extra} \subseteq Nat, "Invalid settings inputs") THEN Fail(s, "invalid", amount)
    ELSE IF id \notin DOMAIN s.live THEN Fail(s, "absent", amount)
    ELSE IF sender \notin s.live[id].target.policy.controllers THEN Fail(s, "denied", amount)
    ELSE IF ~Valid(p) THEN Fail(s, "settings", amount)
    ELSE IF ~fits \/ extra > s.live[id].target.balance THEN Fail(s, "resources", amount)
    ELSE LET changed == Patch(s.live[id], p)
             moved == [changed EXCEPT !.target.balance = @ - extra, !.reserved = @ + extra]
         IN Result([s EXCEPT !.live[id] = moved], "ok", amount, 0, 0, TRUE)

\* The reviewed replica also requires no queued input or output. On
\* success remove the associated execution image and snapshots as well.
Delete(s, id, sender, amount, queuesEmpty) ==
    IF ~Assert(amount \in Nat, "Invalid deletion attachment") THEN Fail(s, "invalid", amount)
    ELSE IF id \notin DOMAIN s.live THEN Fail(s, "absent", amount)
    ELSE LET child == s.live[id]
             target == child.target
             others == [i \in DOMAIN s.live \ {id} |-> s.live[i]]
         IN IF sender = id \/ ~M!CanManage(target, sender) THEN Fail(s, "denied", amount)
            ELSE IF target.phase # "stopped" \/ ~queuesEmpty THEN Fail(s, "busy", amount)
            ELSE Result([s EXCEPT !.live = others], "ok", amount, 0,
                        target.balance + child.reserved, FALSE)
============================================================================
