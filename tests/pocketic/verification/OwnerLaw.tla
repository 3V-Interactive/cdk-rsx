----------------------------- MODULE OwnerLaw -----------------------------
EXTENDS Naturals, Sequences, TLC
CONSTANT Null

\* Independent rule for the two projected scores. The reference does not
\* consume scenario patches, decisions or expected query results.
Present(v) == v /= Null
Count(a, b) ==
    IF Present(a) /\ Present(b) THEN "$int:2"
    ELSE IF Present(a) \/ Present(b) THEN "$int:1" ELSE "$int:0"

Rows(a, b) == ("seed" :> a) @@ ("other" :> b) @@ ("count" :> Count(a, b))

Initial(rows) == rows = Rows("some" :> 23, Null)

Step(before, role, method, args, kind, answer, after) ==
    IF role /= "controller"
    THEN /\ kind = "reject"
         /\ answer = "controller required"
         /\ after = before
    ELSE LET seed == args[1] = "$int:1"
             target == IF seed THEN before["seed"] ELSE before["other"]
             put == method = "put"
             value == IF put THEN ("some" :> args[2]) ELSE Null
         IN /\ args[1] \in {"$int:1", "$int:7"}
            /\ method \in {"put", "remove"}
            /\ kind = "reply"
            /\ answer = (IF put THEN Null ELSE Present(target))
            /\ after = (IF seed THEN Rows(value, before["other"])
                         ELSE Rows(before["seed"], value))
=============================================================================
