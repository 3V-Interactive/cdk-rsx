----------------------------- MODULE ChunkDesk -----------------------------
EXTENDS Naturals, Sequences
C == INSTANCE ICChunks
M == INSTANCE ICManagement
I == INSTANCE ICInstall
CONSTANT Fault
VARIABLES phase, store, cleared, duplicate, step, plan, outcome, image
vars == <<phase, store, cleared, duplicate, step, plan, outcome, image>>

\* Symbolic, injective hashes on the fixture's byte sequences. The
\* intended binary repeats A. The target and store have distinct owners.
Hash(bytes) == <<bytes>>
A == <<1, 2>>
B == <<3>>
Order == <<Hash(A), Hash(B), Hash(A)>>
Release == <<1, 2, 3, 1, 2>>
Programs == [bytes \in {Release} |-> I!Code("v2", "private", 1, 4, 0, 0)]
Target == M!Target("vault", "north", M!Policy({"both", "deploy", "targetOnly"}, {}, {}, FALSE), 0)
Owner == M!Target("deploy", "north", M!Policy({"both", "storeOnly"}, {}, {}, FALSE), 0)
Empty == C!Store(Owner.id, 2)
Put(s, piece) == C!Upload(s, Owner, "storeOnly", piece, Hash, TRUE, TRUE)
Complete == Put(Put(Empty, A).store, B).store
Mode == I!Request("upgrade", "keep", FALSE)
Fits(s) == TRUE
Installed == I!Apply(I!Empty(Target.id, 0), Target, "both", I!Request("install", "omitted", FALSE),
                     I!Code("v1", "private", 1, 4, 5, 0), "Spec",
                     I!Pass, I!Pass, I!Pass, I!Pass, Fits).image

ASSUME /\ C!Fits(1048576) /\ ~C!Fits(1048577)
       /\ ~Put(Complete, <<4>>).ok /\ ~C!Upload(Complete, Owner, "both", A, Hash, FALSE, TRUE).ok
       /\ ~C!List(Complete, Owner, "targetOnly").ok /\ ~C!Clear(Complete, Owner, "targetOnly").ok
       /\ C!List(Complete, Owner, Owner.id).hashes = {Hash(A), Hash(B)}
       /\ LET q == C!Request(Target.id, {}, Order, Hash(Release), Mode, 4)
              local == [Complete EXCEPT !.id = Target.id]
          IN C!Capture(local, Target, Target, "targetOnly", q, 3).ok

Cases == {"good", "self", "storeOnly", "targetOnly", "remote", "permuted", "wrongHash", "long", "trap"}
Select(k, source) ==
    LET who == CASE k = "self" -> Owner.id
                 [] k = "storeOnly" /\ Fault # "GrantTarget" -> k
                 [] k = "targetOnly" /\ Fault # "GrantStore" -> k
                 [] OTHER -> "both"
        owner == IF k = "remote" /\ Fault # "CrossSubnet" THEN [Owner EXCEPT !.subnet = "south"] ELSE Owner
        order == CASE k = "permuted" /\ Fault # "SortOrder" -> <<Hash(B), Hash(A), Hash(A)>>
                   [] k = "long" -> Append(Order, Hash(A))
                   [] k = "good" /\ Fault = "CollapseRepeat" -> <<Hash(A), Hash(B)>>
                   [] OTHER -> Order
        expected == IF k = "wrongHash" /\ Fault # "TrustParts" THEN Hash(A) ELSE Hash(Release)
        q == C!Request(Target.id, {Owner.id}, order, expected, Mode, IF k = "trap" THEN 0 ELSE 4)
    IN C!Capture(source, owner, Target, who, q, 3)

Deploy(captured, s) ==
    LET pre(x) == I!Pass([x EXCEPT !.stable = @ + 1])
        init(x, arg) == I!Hook(x, FALSE)
        post(x, arg) == I!Hook([x EXCEPT !.heap = @ + arg], arg # 0 \/ Fault = "IgnoreTrap")
    IN C!Install(captured, s, Hash, Programs, "Spec", pre, I!Pass, init, post, Fits)

Init ==
    /\ phase = "upload" /\ store = Empty /\ cleared = "" /\ duplicate = FALSE
    /\ step = "" /\ plan = "" /\ outcome = "" /\ image = Installed

Upload(bytes) ==
    /\ phase = "upload" /\ Hash(bytes) \notin DOMAIN store.chunks
    /\ store' = Put(store, bytes).store
    /\ UNCHANGED <<phase, cleared, duplicate, step, plan, outcome, image>>
List ==
    /\ phase = "upload" /\ C!List(store, Owner, "both").hashes = {Hash(A), Hash(B)}
    /\ phase' = "listed"
    /\ UNCHANGED <<store, cleared, duplicate, step, plan, outcome, image>>
RetryUpload ==
    /\ phase = "listed" /\ cleared = "" /\ ~duplicate
    /\ LET again == C!Upload(store, Owner, "both", A, Hash, TRUE, FALSE)
       IN /\ duplicate' = again.ok /\ store' = again.store
    /\ UNCHANGED <<phase, cleared, step, plan, outcome, image>>
Clear ==
    /\ phase \in {"listed", "captured"} /\ cleared = ""
    /\ store' = C!Clear(store, Owner, Owner.id).store /\ cleared' = phase
    /\ UNCHANGED <<phase, duplicate, step, plan, outcome, image>>
Capture(k) ==
    /\ phase = "listed" /\ phase' = "captured" /\ step' = k
    /\ plan' = Select(k, IF Fault = "StaleList" THEN Complete ELSE store)
    /\ UNCHANGED <<store, cleared, duplicate, outcome, image>>
Finish ==
    /\ phase = "captured" /\ phase' = "done"
    /\ LET chosen == IF Fault = "LiveLookup" THEN [plan EXCEPT !.chunks = store.chunks] ELSE plan
           result == Deploy(chosen, image)
       IN /\ image' = result.image /\ outcome' = result.outcome
          /\ store' = IF Fault = "Consume" /\ result.outcome = "ok" THEN Empty ELSE store
    /\ UNCHANGED <<cleared, duplicate, step, plan>>
Reuse ==
    /\ phase = "done" /\ outcome = "ok" /\ cleared = "" /\ phase' = "twice"
    /\ LET result == Deploy(Select("good", store), image)
       IN /\ image' = result.image /\ outcome' = result.outcome
    /\ UNCHANGED <<store, cleared, duplicate, step, plan>>
Next == (\E b \in {A, B} : Upload(b)) \/ List \/ RetryUpload \/ Clear
        \/ (\E k \in Cases : Capture(k)) \/ Finish \/ Reuse
        \/ (phase \in {"done", "twice"} /\ UNCHANGED vars)

Finished == phase \in {"done", "twice"}
Storage == phase # "upload" => store = (IF cleared = "" THEN Complete ELSE Empty)
Authority == Finished => ((outcome = "accessOrLimit") = (step \in {"storeOnly", "targetOnly", "remote", "long"}))
OrderedBytes == Finished /\ cleared # "listed" /\ step \in {"wrongHash", "permuted"} => outcome = "hash"
Timing == Finished /\ step \in {"good", "self"} => outcome = (IF cleared = "listed" THEN "missing" ELSE "ok")
Rollback ==
    /\ (Finished /\ step = "trap" /\ cleared # "listed" => outcome = "post")
    /\ (~Finished \/ outcome # "ok" => image = Installed)
InstalledCode == Finished /\ outcome = "ok" =>
    /\ image.code = Programs[Release] /\ step \in {"good", "self"} /\ cleared # "listed"
    /\ LET n == IF phase = "twice" THEN 2 ELSE 1
       IN image.stable = n /\ image.version = 1 + n /\ image.heap = 5 + 4 * n

NeverDuplicate == ~duplicate
NeverSelf == ~(step = "self" /\ outcome = "ok")
NeverCleared == ~(step = "good" /\ cleared = "listed" /\ outcome = "missing")
NeverCaptured == ~(step = "good" /\ cleared = "captured" /\ outcome = "ok")
NeverPermuted == ~(step = "permuted" /\ outcome = "hash")
NeverReused == ~(phase = "twice" /\ image.version = 3)
NeverRolledBack == ~(step = "trap" /\ outcome = "post")
=============================================================================
