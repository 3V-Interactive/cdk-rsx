----------------------------- MODULE UpgradeDesk -----------------------------
EXTENDS Naturals, TLC
I == INSTANCE ICInstall
M == INSTANCE ICManagement
CONSTANT Fault
VARIABLES phase, profile, image, before, step, outcome
vars == <<phase, profile, image, before, step, outcome>>

\* Each run installs V1. An optional outgoing call can finish before or
\* after a second install_code. No other updates or version changes occur.
Target == M!Target("desk", "app", M!Policy({"owner"}, {"admin"}, {}, FALSE), 0)
Blank == I!Empty("desk", [byte |-> 0, pre |-> 0])
Code(id, marker, pages, generation) ==
    I!Code(id, marker, pages, 65536, [byte |-> 3, post |-> 0], generation)
Old == Code("v1", "private", 1, 10)
New(k) == Code("v2", CASE k = "public" -> "public" [] k = "noMarker" -> "none"
                          [] OTHER -> "private", IF k = "larger" THEN 2 ELSE 1, 20)
Probed == {"keep", "replace", "skipped", "publish", "reinstall", "public", "preTrap",
           "postTrap", "startTrap", "omitted", "noMarker", "larger"}
Attempts == Probed \cup {"initTrap", "admin", "full", "guarded", "bypass", "install"}
Op(k) == CASE k \in {"reinstall", "initTrap"} -> I!Request("reinstall", "omitted", FALSE)
           [] k = "install" -> I!Request("install", "omitted", FALSE)
           [] OTHER -> I!Request("upgrade", IF k \in {"replace", "omitted"} THEN k ELSE "keep",
                                 k \in {"skipped", "bypass"})

\* The pre-hook stages two bytes and records its observed version. The
\* guarded profile additionally requires quiescence. It refuses to open
\* a heap without the old hook's marker even if the caller skips pre.
Deploy(old, k, which) ==
    LET pre(s) == I!Hook([s EXCEPT !.heap.byte = 7, !.stable = [byte |-> 8, pre |-> s.version],
                                  !.timer = 2, !.certified = <<8>>],
                        k # "preTrap" /\ (k # "guarded" \/ s.callbacks = {}))
        start(s) == I!Hook([s EXCEPT !.globals = @ + 1], k # "startTrap")
        init(s) == I!Hook([s EXCEPT !.heap.byte = 5, !.stable.byte = 6, !.timer = 1,
                                    !.certified = <<6>>], k # "initTrap" /\ s.stable = Blank.stable)
        post(s) == LET t == [s EXCEPT !.heap.post = s.version]
                       publish == [t EXCEPT !.certified = <<9>>, !.timer = 3]
                   IN I!Hook(IF k \in {"publish", "postTrap"} THEN publish ELSE t,
                            /\ k # "postTrap" /\ s.timer = 0
                            /\ (k \in {"guarded", "bypass"} => s.heap.byte = 7 \/ Fault = "SkipGuard"))
        fits(s) == k # "full"
        actor == IF k = "admin" /\ Fault # "AdminInstalls" THEN "admin" ELSE "owner"
        code == IF k = "first" THEN Old ELSE New(k)
        op == IF k = "first" THEN Op("install") ELSE Op(k)
    IN I!Apply(old, Target, actor, op, code, which, pre, start, init, post, fits)

ASSUME /\ Deploy(Blank, "keep", "Replica").outcome = "mode"
       /\ I!SenderVersion({41}, 41) /\ I!SenderVersion({}, 41) /\ ~I!SenderVersion({1}, 41)
       /\ I!Persistence(New("noMarker"), Old, "omitted", "Spec")
       /\ I!Persistence(New("public"), Old, "omitted", "Spec")
       /\ ~I!Persistence(New("public"), Old, "omitted", "Replica")

Init ==
    /\ phase = "empty" /\ profile \in {"Spec", "Replica"}
    /\ image = Blank /\ before = Blank /\ step = "" /\ outcome = ""

First ==
    /\ phase = "empty" /\ phase' = "ready"
    /\ image' = Deploy(image, "first", profile).image
    /\ UNCHANGED <<profile, before, step, outcome>>

Send ==
    /\ phase = "ready" /\ image.version = 1
    /\ image' = [image EXCEPT !.callbacks = {"oldCall"}, !.version = @ + 1]
    /\ UNCHANGED <<phase, profile, before, step, outcome>>

\* This example assumes a compatible callback table in both modules.
\* Only its successful consumption and version bump are projected.
Respond ==
    /\ phase \in {"ready", "decided"} /\ image.callbacks = {"oldCall"}
    /\ image' = [image EXCEPT !.callbacks = {}, !.version = @ + 1]
    /\ phase' = IF phase = "decided" THEN "late" ELSE "ready"
    /\ UNCHANGED <<profile, before, step, outcome>>

Attempt(k) ==
    /\ phase = "ready" /\ phase' = "decided" /\ step' = k /\ before' = image
    /\ LET result == Deploy(image, k, profile)
           next == result.image
       IN /\ outcome' = result.outcome
          /\ image' = CASE Fault = "LeakPre" /\ k = "postTrap" -> [next EXCEPT !.heap.byte = 7]
                        [] Fault = "DropCallback" -> [next EXCEPT !.callbacks = {}]
                        [] Fault = "ResetKeep" /\ k = "keep" -> [next EXCEPT !.heap.byte = 3]
                        [] Fault = "KeepGlobal" /\ k = "keep" -> [next EXCEPT !.globals = image.globals]
                        [] Fault = "OldTimer" /\ k = "keep" -> [next EXCEPT !.timer = image.timer]
                        [] Fault = "OldRoot" /\ k = "keep" -> [next EXCEPT !.certified = image.certified]
                        [] OTHER -> next
    /\ UNCHANGED profile

Next == First \/ Send \/ Respond \/ (\E k \in Attempts : Attempt(k))
        \/ (phase \in {"decided", "late"} /\ UNCHANGED vars)

Fresh == phase = "ready" =>
    /\ image.code = Old /\ image.globals = 11 /\ image.heap.byte = 5
    /\ image.stable.byte = 6 /\ image.timer = 1 /\ image.certified = <<6>>
    /\ image.version \in 1..3
Decision == phase = "decided" =>
    outcome = CASE step = "admin" -> "authority"
                [] step = "install" -> "mode"
                [] step = "preTrap" \/ (step = "guarded" /\ before.callbacks # {}) -> "pre"
                [] step \in {"omitted", "noMarker"} \/ (profile = "Spec" /\ step = "public") -> "persistence"
                [] step = "larger" -> "geometry"
                [] step = "initTrap" -> "init"
                [] step = "startTrap" -> "start"
                [] step \in {"postTrap", "bypass"} -> "post"
                [] step = "full" -> "resources"
                [] OTHER -> "ok"
Atomic == phase = "decided" /\ outcome # "ok" => image = before
Outstanding == phase = "decided" => image.callbacks = before.callbacks
Accepted == phase = "decided" /\ outcome = "ok"
NewVersion == Accepted => image.version = before.version + 1 /\ image.code = New(step) /\ image.globals = 21
Handover == Accepted =>
    /\ image.pages = 1
    /\ image.stable = IF step \in {"skipped", "reinstall"} THEN [byte |-> 6, pre |-> 0]
                      ELSE [byte |-> 8, pre |-> before.version]
    /\ image.heap.byte = CASE step = "replace" -> 3
                           [] step \in {"skipped", "reinstall"} -> 5
                           [] OTHER -> 7
    /\ image.heap.post = IF step = "reinstall" THEN 0 ELSE image.version
Timer == Accepted => image.timer = CASE step = "publish" -> 3 [] step = "reinstall" -> 1 [] OTHER -> 0
Root == Accepted => image.certified = CASE step = "publish" -> <<9>>
                                        [] step \in {"skipped", "reinstall"} -> <<6>>
                                        [] OTHER -> <<8>>

NeverKeep == ~(Accepted /\ step = "keep")
NeverReplace == ~(Accepted /\ step = "replace")
NeverSkipped == ~(Accepted /\ step = "skipped")
NeverPostRollback == ~(step = "postTrap" /\ outcome = "post" /\ image = before)
NeverPublish == ~(Accepted /\ step = "publish")
NeverPublic == ~(Accepted /\ step = "public" /\ profile = "Replica")
NeverLate == ~(phase = "late" /\ step = "keep" /\ image.code = New(step))
NeverBlocked == ~(step = "guarded" /\ outcome = "pre" /\ image.callbacks # {})
NeverDrained == ~(Accepted /\ step = "guarded" /\ before.version = 3)

\* Twelve isolated installs and three with a V1 continuation delivered
\* after a successful KEEP, a successful reinstall or a rejected KEEP.
Trace ==
    LET sample == CASE phase = "decided" /\ before.version = 1 /\ step \in Probed -> step
                    [] phase = "late" /\ step = "keep" -> "lateKeep"
                    [] phase = "late" /\ step = "reinstall" -> "lateReinstall"
                    [] phase = "late" /\ step = "guarded" -> "lateGuard"
                    [] OTHER -> ""
    IN profile # "Replica" \/ sample = ""
       \/ PrintT(<<"UPGRADE", sample, outcome = "ok", image.heap.byte, image.stable.byte,
                  image.stable.pre, image.heap.post, image.version, image.timer,
                  image.certified[1], image.globals>>)
=============================================================================
