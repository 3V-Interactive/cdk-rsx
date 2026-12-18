---------------------------- MODULE FlexibleDesk ----------------------------
EXTENDS Naturals, Sequences, FiniteSets
F == INSTANCE ICFlexibleHttp
H == INSTANCE ICHttpOutcall
CONSTANT Fault
VARIABLES phase, step, message, money, trusted, settled, provider, decode
vars == <<phase, step, message, money, trusted, settled, provider, decode>>

\* Symbolic rates with an independently supplied byte and extra-body
\* tariff. Four-node subnet, three selected nodes, 2000000 units each.
Env == [H!Subnet(4, 999) EXCEPT !.payg = TRUE, !.base = 9, !.maxUsage = 8000000]
Request == F!Request("POST", 30, 2000000)
Normal == F!Counts(3, 2, 2)
Fire == F!Counts(3, 0, 0)
Pay(r, k, env, amount) == F!Begin(r, k, env, amount, 1, 17)
Open(k) == Pay(Request, k, Env, 6000011)
A == F!Share(TRUE, "filled", 10, 210, 3)
B == F!Share(TRUE, "absent", 10, 210, 5)
C == [A EXCEPT !.spent = 7]
R == F!Share(FALSE, "failed", 10, 210, 4)
Huge == [A EXCEPT !.content = 1048377, !.entry = 1048577]
Tight == [A EXCEPT !.spent = 1999999]
Size == H!Size(0, 0, 0, 10)
Transform == [Request EXCEPT !.limit = 10, !.transform = "caller"]
RawFailure == F!Node(Transform, Size, A, 9, TRUE, 8, B, TRUE, R)
TransformFailure == F!Node(Transform, Size, A, 10, TRUE, 11, B, TRUE, R)
BudgetFailure == F!Node(Transform, Size, A, 10, TRUE, 9, B, FALSE, R)

ASSUME /\ F!Default(4) = F!Counts(4, 3, 4)
       /\ F!Default(3) = F!Counts(3, 3, 3)
       /\ RawFailure = R /\ TransformFailure = R /\ BudgetFailure = R
       /\ F!Node(Transform, Size, A, 10, TRUE, 10, B, TRUE, R) = B
       /\ \A m \in {"PUT", "DELETE", "PATCH"} :
            F!ValidMethod(m, F!Counts(3, 3, 3)) /\ ~F!ValidMethod(m, Normal)
       /\ \A k \in {F!Counts(0, 0, 0), F!Counts(5, 1, 1), F!Counts(2, 2, 1), F!Counts(2, 1, 3)} :
            ~Open(k).money.admitted
       /\ \A env \in {[Env EXCEPT !.enabled = FALSE], [Env EXCEPT !.slot = FALSE],
                       [Env EXCEPT !.permittedCanister = FALSE]} : ~Pay(Request, Normal, env, 9).money.admitted
       /\ ~Pay([Request EXCEPT !.limit = 2000001], Normal, Env, 9).money.admitted
       /\ ~Pay([Request EXCEPT !.transform = "foreign"], Normal, Env, 9).money.admitted
       /\ Pay(Request, Normal, [Env EXCEPT !.free = TRUE, !.payg = FALSE], 0).money.admitted
       /\ ~F!OutOfCycles(Open(Fire), <<Tight, Tight, Tight>>)
       /\ ~F!TooLarge(Open(Normal), <<Huge, Huge, A>>)
       /\ ~F!TooLarge(Open(Normal), <<Huge, [Huge EXCEPT !.entry = 1048575], R>>)

Rejected == {"method", "disabled", "base"}
Waiting == {"first", "early", "repeated", "overlap", "maximum", "short", "unseen", "unfunded", "possible", "room"}
Failures == {"timeout", "too_many_rejects", "responses_too_large", "out_of_cycles"}
Empty == {"fire", "zero", "validate"}
Success == {"reverse", "agree", "split", "extra", "late", "all"} \cup Empty
Cases == Rejected \cup Waiting \cup Failures \cup Success

Issue(k) ==
    CASE k = "method" -> Pay([Request EXCEPT !.method = "PATCH"],
                             IF Fault = "LooseMethod" THEN F!Counts(3, 3, 3) ELSE Normal, Env, 6000011)
      [] k = "disabled" -> Pay(Request, Normal, [Env EXCEPT !.payg = (Fault = "Legacy")], 6000011)
      [] k = "base" -> Pay(Request, Normal, Env, 8)
      [] k \in {"first", "fire", "validate"} -> Open(Fire)
      [] k = "zero" -> Open(F!Counts(3, 0, 2))
      [] k = "all" -> Open(F!Counts(3, 2, 3))
      [] OTHER -> Open(Normal)
Shares(k) ==
    CASE k \in {"first", "validate", "early", "timeout"} -> <<>>
      [] k = "too_many_rejects" -> <<RawFailure, TransformFailure, BudgetFailure>>
      [] k \in {"fire", "zero"} -> <<R>>
      [] k = "responses_too_large" -> <<Huge, Huge, R>>
      [] k = "unseen" -> <<Huge, Huge>>
      [] k \in {"extra", "unfunded"} -> <<Tight, Tight, R>>
      [] k = "out_of_cycles" -> <<Tight, Tight, Tight>>
      [] k = "possible" -> <<Tight, Tight>>
      [] OTHER -> <<A, B, C>>
Order(k) ==
    CASE k \in Empty \cup {"first"} -> <<>>
      [] k = "repeated" /\ Fault # "RepeatSigner" -> <<1, 1>>
      [] k \in {"all", "maximum"} -> <<1, 2, 3>>
      [] k = "short" -> <<1>>
      [] k = "agree" -> <<1, 3>>
      [] k = "reverse" -> <<2, 1>>
      [] OTHER -> <<1, 2>>

Check(k, call) ==
    LET claim == CASE k \in Failures -> k
                   [] k = "early" -> "timeout"
                   [] k = "unseen" -> "responses_too_large"
                   [] k = "possible" -> "out_of_cycles"
                   [] OTHER -> "ok"
        elapsed == IF k = "early" /\ Fault # "InclusiveTimeout" THEN 60
                   ELSE IF k \in {"late", "timeout", "early"} THEN 61 ELSE 1
        profile == IF k \in {"validate", "late"} \/ (k = "first" /\ Fault = "NoShare")
                   THEN "validation" ELSE "builder"
        extra == IF k = "extra" /\ Fault # "DropExtra" THEN {3} ELSE IF k = "overlap" THEN {1} ELSE {}
        room == IF k = "room" THEN 419 ELSE 2097000
        v == CASE k = "unseen" /\ Fault = "EarlySize" -> <<Huge, Huge, R>>
               [] k = "possible" /\ Fault = "EarlySpend" -> <<Tight, Tight, Tight>>
               [] OTHER -> Shares(k)
    IN F!Evaluate(call, v, claim, Order(k), extra, elapsed, room, profile)

Init ==
    /\ provider = "outside" /\ decode = "none"
    /\ phase = "open" /\ step = "" /\ message = [kind |-> "", reason |-> "", responses |-> <<>>, details |-> {}]
    /\ money = Open(Normal).money /\ trusted = FALSE /\ settled = FALSE
Collect(k) ==
    /\ phase = "open" /\ step' = k /\ phase' = "collected"
    \* Ghost effect for one success and one delivered error. Neither a
    \* response sample nor the absence of one tells us what was committed.
    /\ provider' \in IF k \in {"agree", "timeout"} THEN {"applied", "absent"} ELSE {"outside"}
    /\ LET call == Issue(k)
           result == Check(k, call)
           msg == result.message
       IN /\ message' = CASE Fault = "RejectError" /\ msg.kind = "err" -> [msg EXCEPT !.kind = "reject"]
                          [] Fault = "Merge" /\ k = "agree" -> [msg EXCEPT !.responses = <<"filled">>]
                          [] Fault = "Consensus" /\ k = "split" -> [msg EXCEPT !.kind = "pending"]
                          [] Fault = "Labelled" /\ k = "split" -> [msg EXCEPT !.details = {1, 2}]
                          [] OTHER -> msg
          /\ money' = result.money
          /\ settled' = (Fault = "TrustEmpty" /\ k = "fire" /\ msg.kind = "ok")
    /\ UNCHANGED <<trusted, decode>>
Late(i) ==
    /\ phase = "collected" /\ message.kind \in {"ok", "err"}
    /\ i \in money.nodes \ money.reported /\ phase' = "reported"
    /\ money' = H!Report(money, {i}, IF i \in DOMAIN Shares(step) THEN Shares(step)[i].spent ELSE 3)
    /\ UNCHANGED <<message, step, trusted, settled, provider, decode>>
DecodeFailure ==
    /\ phase \in {"collected", "reported"} /\ provider # "outside"
    /\ message.kind \in {"ok", "err"} /\ phase' = "unreadable"
    /\ decode' = IF Fault = "DecodeAsPreflight" THEN "retry" ELSE "hold"
    /\ UNCHANGED <<message, step, money, trusted, settled, provider>>
Close(receipt) ==
    /\ phase \in {"collected", "reported", "unreadable"} /\ message.kind \in {"ok", "err"}
    /\ receipt => provider # "absent"
    /\ phase' = "closed" /\ money' = H!ReleaseMissing(money, IF Fault = "Leak" THEN 59 ELSE 60)
    /\ trusted' = receipt /\ settled' = receipt
    /\ UNCHANGED <<message, step, provider, decode>>
Next ==
    \/ \E k \in Cases : Collect(k)
    \/ \E i \in 1..3 : Late(i)
    \/ DecodeFailure
    \/ \E receipt \in BOOLEAN : Close(receipt)
    \/ (phase # "open" /\ (phase = "closed" \/ message.kind \in {"reject", "pending"})) /\ UNCHANGED vars

Admission == phase # "open" =>
    /\ (step \in Rejected) = (message.kind = "reject")
    /\ IF step \in Rejected THEN money.refund = money.attached /\ money.nodes = {}
       ELSE money.payg /\ money.nodes = 1..3 /\ money.charge = 9 /\ money.refund = 2 /\ money.allowance = 2000000
Evidence == step \in Waiting => message.kind = "pending" /\ money.reported = {}
Errors == step \in Failures =>
    /\ message.kind = "err" /\ message.reason = step /\ message.responses = <<>>
    /\ message.details = CASE step = "timeout" -> {}
                           [] step = "too_many_rejects" -> {1, 2}
                           [] OTHER -> {1, 2, 3}
Sampling == step \in Success =>
    /\ message.kind = "ok" /\ message.details = {}
    /\ message.responses = CASE step \in Empty -> <<>>
                             [] step = "reverse" -> <<"absent", "filled">>
                             [] step \in {"agree", "extra"} -> <<"filled", "filled">>
                             [] step = "all" -> <<"filled", "absent", "filled">>
                             [] OTHER -> <<"filled", "absent">>
Spend == phase = "collected" =>
    /\ (step \in Empty \cup {"timeout"} => money.reported = {})
    /\ (step = "extra" => money.reported = 1..3 /\ money.used = 4000384)
    /\ (step = "too_many_rejects" => money.reported = {1, 2} /\ money.used = 390)
    /\ (step = "responses_too_large" => money.used = 10)
    /\ (step = "out_of_cycles" => money.used = 5999997)
    /\ (step = "all" => money.used = 605)
    /\ (step = "split" => money.reported = {1, 2} /\ money.used = 390)
Accounting == H!Accounting(money) /\ (phase = "closed" => H!Outstanding(money) = 0)
Settlement == settled => trusted
DecodeSafety == decode # "none" =>
    /\ decode = "hold" /\ message.kind \in {"ok", "err"}
    /\ (settled => provider = "applied" /\ trusted)

NeverFire == ~(step = "fire" /\ message.kind = "ok" /\ message.responses = <<>>)
NeverEmptyProof == ~(step = "validate" /\ message.kind = "ok")
NeverDisagree == ~(step = "reverse" /\ message.responses = <<"absent", "filled">>)
NeverDuplicate == ~(step = "agree" /\ Len(message.responses) = 2)
NeverExtra == ~(step = "extra" /\ money.reported = 1..3 /\ message.kind = "ok")
NeverExhausted == ~(message.reason = "out_of_cycles" /\ message.kind = "err")
NeverTooLarge == ~(message.reason = "responses_too_large" /\ message.kind = "err")
NeverLate == ~(step = "timeout" /\ phase = "reported" /\ money.used > 0)
NeverSettled == ~(step = "too_many_rejects" /\ settled /\ trusted)
NeverUnreadableEffect == ~(phase = "unreadable" /\ provider = "applied" /\ step = "timeout")
NeverUnreadableReceipt == ~(decode = "hold" /\ settled /\ step = "agree")
=============================================================================
