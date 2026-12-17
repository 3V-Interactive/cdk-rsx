----------------------------- MODULE ImageDesk ---------------------------
EXTENDS Integers, Sequences, TLC
X == INSTANCE ICImageTransfer
M == INSTANCE ICManagement
B == INSTANCE ICStable
K == INSTANCE ICChunks
T == INSTANCE ICSystemTasks
CONSTANT Fault
VARIABLES step, path, desk, effects, evidence
vars == <<step,path,desk,effects,evidence>>

\* An independent ledger records one payment. In this fixed image its
\* receipt is stable byte 16. The heap marker is insufficient evidence.
\* The whole valid module is represented by one code symbol.
Owner == "owner"
Target == [M!Target("office", "s", M!Policy({Owner}, {}, {}, FALSE), 10) EXCEPT !.phase = "stopped"]
Marked == B!Store(B!Memory(1),16,<<1>>)
Image == X!Image(<<7>>,Marked,Marked,<<>>,<<>>,K!Store(Target.id,1))
Start == X!Live(Target, Image, 9, 3, "normal", {}, {"reader"}, FALSE)
Digest(bytes) == bytes
Write(s, who, id, kind, pos, bytes, profile) ==
    X!Write(s, who, id, kind, pos, bytes, Digest, TRUE, TRUE, profile)
Read(s, who, id, kind) == X!ReadData(s,who,id,kind,16,1,TRUE)
Marker(s, kind) == B!Load(s.image[kind],16,1)[1]
Receipt(s) == Marker(s,"stable")
Timer(p) == CASE p = "omitted" -> -1 [] p = "clear" -> 0 [] OTHER -> 4
Hook(p) == CASE p = "low" -> "executed" [] p = "mismatch" -> "ready" [] OTHER -> "omit"
Meta(p) == X!Metadata(1,IF p \in {"low","implicit"} THEN 2 ELSE 1,1,<<>>,<<>>,Timer(p),Hook(p))
\* A two-page heap limit and a one-page threshold. The module
\* accepts either heap size. The stable memory stays at one page.
Refresh(s, pages) == T!Refresh(s,2*B!PageBytes,pages*B!PageBytes,B!PageBytes)
Paths == {"partial","complete","omitted","stale","clear","low","implicit","mismatch","noCode"}

Init ==
    /\ step = "start" /\ path = "" /\ desk = Start
    /\ effects = 1 /\ evidence = FALSE

\* Create a replacement for the only old copy. At this point the
\* replacement consists of zeros and has no loadable Wasm yet.
Open(p) ==
    LET old == X!Take(desk,Owner,0,1,TRUE).state
        r == X!Create(old,Owner,1,1,TRUE,Meta(p))
    IN /\ step = "start" /\ r.ok /\ step' = "open" /\ path' = p
       /\ desk' = IF Fault = "KeepOld" THEN old ELSE r.state
       /\ UNCHANGED <<effects,evidence>>

Upload ==
    LET code == Write(desk,Owner,2,"code",0,<<7>>,"Replica")
        heap == Write(code.state,Owner,2,"heap",16,<<1>>,"Replica")
        stable == Write(heap.state,Owner,2,"stable",16,<<1>>,"Replica")
        chosen == CASE path = "noCode" -> desk [] path = "partial" -> heap.state [] OTHER -> stable.state
    IN /\ step = "open" /\ code.ok /\ heap.ok /\ stable.ok
       /\ step' = "uploaded" /\ desk' = chosen
       /\ evidence' = (Read(chosen,Owner,2,"stable").value = <<1>>)
       /\ UNCHANGED <<path,effects>>

\* The controller can overwrite a slice after a successful read.
Prepare ==
    LET overwrite == Write(desk,Owner,2,"stable",16,<<0>>,"Replica")
    IN /\ step = "uploaded" /\ step' = "ready"
       /\ desk' = IF path = "stale" THEN overwrite.state ELSE desk
       /\ UNCHANGED <<path,effects,evidence>>

Restore ==
    LET valid == X!ReadData(desk,Owner,2,"code",0,1,TRUE).value = <<7>>
        low == Refresh(desk,X!ReadMetadata(desk,Owner,2).value.meta.heap).hook # "normal"
        r == X!Load(desk,desk,Owner,2,valid \/ Fault = "NoValidation",low \/ Fault = "BadHook")
        current == IF r.ok /\ Fault # "SkipRefresh" THEN Refresh(r.dst,r.dst.image.heap.pages) ELSE r.dst
        timer == CASE Fault = "IgnoreTimer" -> desk.timer
                   [] Fault = "ResetOmitted" /\ path = "omitted" -> 0
                   [] OTHER -> r.dst.timer
    IN /\ step = "ready" /\ step' = IF r.ok THEN "loaded" ELSE "refused"
       /\ desk' = [current EXCEPT !.timer = timer]
       /\ UNCHANGED <<path,effects,evidence>>

\* The operator holds the stopped destination through readback and
\* restart. No other controller may replace the live image in between.
\* An independent authenticated record says receipt 1 must be present.
Resume ==
    LET copy == X!Take(desk,Owner,0,2,TRUE)
        paid == Read(copy.state,Owner,3,"stable")
        ok == CASE Fault = "TrustHeap" -> Marker(desk,"heap") = 1
                [] Fault = "StaleCheck" -> evidence
                [] OTHER -> copy.ok /\ paid.ok /\ paid.value = <<1>>
    IN /\ step = "loaded"
       /\ step' = IF ok THEN "served" ELSE "held"
       /\ effects' = IF ok /\ Receipt(desk) = 0 THEN effects+1 ELSE effects
       /\ UNCHANGED <<path,desk,evidence>>

\* Independent API checks on a second slot alongside a frozen backup.
Inspect ==
    LET old == X!Take(desk,Owner,0,2,TRUE).state
        s == X!Create(old,Owner,0,2,TRUE,Meta("complete")).state
        viewer == IF Fault = "GrantReader" THEN Owner ELSE "reader"
        outsider == IF Fault = "Leak" THEN "reader" ELSE "other"
        revoked == [s EXCEPT !.viewers = {}]
        denied == X!Create(old,Owner,1,2,FALSE,Meta("complete"))
        valid == /\ Read(s,"reader",1,"stable").value = <<1>>
                 /\ X!ReadMetadata(s,"reader",1).value.source = "taken"
                 /\ ~Read(revoked,"reader",1,"stable").ok
                 /\ ~X!ReadMetadata(s,outsider,2).ok
                 /\ ~Read(s,outsider,2,"stable").ok
                 /\ ~Write(s,viewer,2,"heap",16,<<2>>,"Replica").ok
                 /\ ~X!Create(old,viewer,1,2,TRUE,Meta("complete")).ok
                 /\ ~Write(s,Owner,IF Fault = "EditTaken" THEN 2 ELSE 1,"heap",16,<<2>>,"Replica").ok
                 /\ ~denied.ok /\ denied.state = old
    IN /\ step = "start" /\ step' = "inspect" /\ evidence' = valid
       /\ UNCHANGED <<path,desk,effects>>

Slices ==
    LET s == X!Create(desk,Owner,0,1,TRUE,Meta("complete")).state
        chunk == Write(s,Owner,1,"chunk",0,<<5>>,"Replica")
        c == chunk.state
        pos == IF Fault = "Wrap" THEN 0 ELSE 65536
        valid == /\ chunk.ok /\ X!ReadMetadata(c,Owner,1).value.hashes = {<<5>>}
                 /\ X!ReadData(c,"reader",1,"chunk",<<5>>,0,TRUE).value = <<5>>
                 /\ ~X!ReadData(c,"reader",1,"chunk",<<6>>,0,TRUE).ok
                 /\ Write(c,Owner,1,"chunk",0,<<5>>,"Replica").ok
                 /\ ~Write(c,Owner,1,"chunk",0,<<6>>,"Replica").ok
                 /\ ~Write(c,Owner,1,"stable",pos,<<2>>,"Replica").ok
                 /\ ~X!ReadData(c,Owner,1,"heap",pos,1,TRUE).ok
                 /\ X!ReadData(c,Owner,1,"heap",65536,0,TRUE).ok
                 /\ ~Write(c,Owner,1,"code",1,<<2>>,"Replica").ok
    IN /\ step = "start" /\ step' = "slices" /\ evidence' = valid
       /\ UNCHANGED <<path,desk,effects>>

Next == (\E p \in Paths : Open(p)) \/ Upload \/ Prepare \/ Restore \/ Resume \/ Inspect \/ Slices
        \/ (step \in {"served","held","refused","inspect","slices"} /\ UNCHANGED vars)

Replacement == step = "open" =>
    /\ ~X!ReadMetadata(desk,Owner,1).ok
    /\ X!ReadMetadata(desk,Owner,2).value.source = "uploaded"
    /\ Read(desk,Owner,2,"stable").value = <<0>>
    /\ X!ReadData(desk,Owner,2,"code",0,1,TRUE).value = <<0>>
Validation == step \in {"loaded","refused"} =>
    /\ (step = "refused") = (path \in {"noCode","mismatch"})
    /\ (step = "refused" => desk.image = Image /\ desk.timer = 3 /\ desk.version = 9)
Schedule == step = "loaded" =>
    /\ desk.version = 10 /\ desk.target.phase = "stopped"
    /\ desk.timer = (IF path = "omitted" THEN 3 ELSE Timer(path))
    /\ desk.hook = (CASE path = "low" -> "executed" [] path = "implicit" -> "ready" [] OTHER -> "normal")
Frozen == step = "loaded" =>
    /\ ~Write(desk,Owner,2,"stable",16,<<1>>,IF Fault = "Unseal" THEN "Spec" ELSE "Replica").ok
    /\ Write(desk,Owner,2,"stable",16,<<1>>,"Spec").ok
Rights == step = "inspect" => evidence
Ranges == step = "slices" => evidence
Once == effects = 1
Review == step = "served" => Receipt(desk) = 1
NeverPartial == ~(path = "partial" /\ step = "held" /\ Receipt(desk) = 0)
NeverComplete == ~(path = "complete" /\ step = "served")
NeverOmitted == ~(path = "omitted" /\ step = "served" /\ desk.timer = 3)
NeverCleared == ~(path = "clear" /\ step = "served" /\ desk.timer = 0)
NeverStale == ~(path = "stale" /\ step = "held" /\ evidence)
NeverLow == ~(path = "low" /\ step = "served" /\ desk.hook = "executed")
NeverRefresh == ~(path = "implicit" /\ step = "served" /\ desk.hook = "ready")
NeverInvalid == ~(path = "mismatch" /\ step = "refused")
NeverMissing == ~(path = "noCode" /\ step = "refused")
NeverInspect == step # "inspect"
NeverSlices == step # "slices"
Trace == step # "loaded" \/ path \notin {"partial","complete","omitted"} \/
         PrintT(<<"IMAGE",path,Marker(desk,"heap"),Receipt(desk),desk.timer>>)
==========================================================================
