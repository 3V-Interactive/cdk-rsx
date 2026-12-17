------------------------------ MODULE StableDesk ---------------------------
EXTENDS Integers, Sequences
S == INSTANCE ICStable
CONSTANT Fault
VARIABLES plan, profile, stage, turn, result
vars == <<plan, profile, stage, turn, result>>

\* Stable byte 0 publishes the record, byte 1 counts attempts. A sentinel
\* borders a two-byte record straddling a page boundary. Read it back at
\* a different heap address before publishing. Initial heap source at 3.
Page == 65536
Entry == S!Begin(S!Store(S!Memory(1), Page-2, <<97>>),
                 S!Store(S!Memory(1), 0, <<1, 7, 0, 42, 43, 0, 0, 8, 8>>))
Plans == {"update", "reject", "query", "replicated", "trap", "budget",
          "capacity", "max", "cycles", "reserve", "zeroEnd", "zeroStable",
          "zeroHeap", "stableRead", "stableWrite", "heapRead", "heapWrite"}
NoSpace == plan \in {"capacity", "max"}
CreditTrap == plan \in {"cycles", "reserve"}
BoundsTrap ==
    \/ plan \in {"stableRead", "stableWrite", "heapRead", "heapWrite"}
    \/ profile = "Spec" /\ plan \in {"zeroStable", "zeroHeap"}
Query == plan \in {"query", "replicated"}
Init ==
    /\ plan \in Plans /\ profile \in {"Spec", "Replica"}
    /\ profile = "Spec" => ~CreditTrap
    /\ stage = "start" /\ turn = Entry /\ result = <<>>

Grow ==
    /\ stage = "start"
    /\ LET attempt == S!Write(turn, profile, 1, 1, 1)
           request == IF plan = "max" THEN 2 ELSE 1
           decision == IF plan \in {"cycles", "reserve", "capacity"} THEN plan ELSE "allow"
           g == S!Grow(attempt, request, 2, IF Fault = "HideTrap" /\ CreditTrap THEN "capacity" ELSE decision)
       IN /\ result' = g.result
          /\ turn' = CASE Fault = "PublishFirst" /\ NoSpace -> S!Write(g.turn, profile, 0, 0, 1)
                       [] Fault = "DirtyGrow" /\ g.result = <<1>> -> S!Write(g.turn, profile, Page, 1, 1)
                       [] OTHER -> g.turn
    /\ stage' = "grown" /\ UNCHANGED <<plan, profile>>

Publish ==
    /\ stage = "grown" /\ result = <<1>>
    /\ LET src == IF Fault = "WrongSource" THEN 2 ELSE 3
           written == S!Write(turn, profile, Page - 1, src, 2)
           checked == S!Read(written, profile, 7, Page - 1, 2)
       IN turn' = IF S!Load(checked.heap, 7, 2) = <<42, 43>>
                  THEN S!Write(checked, profile, 0, 0, 1) ELSE checked
    /\ stage' = "published" /\ UNCHANGED <<plan, profile, result>>

\* A final access after publication can still invalidate this entire turn.
Access ==
    /\ stage = "published"
    /\ LET zero == plan \in {"zeroStable", "zeroHeap", "zeroEnd"}
           badStable == plan \in {"stableRead", "stableWrite", "zeroStable"}
           badHeap == plan \in {"heapRead", "heapWrite", "zeroHeap"}
           n == IF zero THEN 0 ELSE 1
           off == IF badStable THEN 2 * Page + 1 ELSE IF zero THEN 2 * Page ELSE 0
           addr == IF badHeap THEN Page + 1 ELSE IF zero THEN Page ELSE 0
           api == IF Fault = "SkipEmpty" THEN "Replica" ELSE profile
           access == IF plan \in {"stableWrite", "heapWrite", "zeroHeap"}
                     THEN S!Write(turn, api, off, addr, n) ELSE S!Read(turn, api, addr, off, n)
       IN turn' = IF Fault = "SkipHeap" /\ badHeap THEN turn ELSE access
    /\ stage' = "checked" /\ UNCHANGED <<plan, profile, result>>

Return ==
    /\ stage = "checked" \/ (stage = "grown" /\ result # <<1>>)
    /\ LET mode == IF Query /\ Fault # "CommitQuery" THEN plan ELSE "update"
           returned == plan # "trap" /\ ~(Fault = "RejectRollsBack" /\ plan = "reject")
                       /\ ~(Fault = "RefusalTraps" /\ result = <<-1>>)
       IN turn' = S!Finish(Entry, turn, mode, returned, plan # "budget" \/ Fault = "IgnoreBudget")
    /\ stage' = "finished" /\ UNCHANGED <<plan, profile, result>>

Later ==
    /\ stage = "finished"
    /\ LET next == S!Write(turn, profile, 0, 2, 1)
       IN turn' = S!Finish(IF Fault = "Rewind" THEN Entry ELSE turn, next, "update", FALSE, TRUE)
    /\ stage' = "later" /\ UNCHANGED <<plan, profile, result>>

Next == Grow \/ Publish \/ Access \/ Return \/ Later \/ (stage = "later" /\ UNCHANGED vars)

Growth == stage = "grown" =>
    /\ result = CASE NoSpace -> <<-1>> [] CreditTrap -> <<>> [] OTHER -> <<1>>
    /\ turn.trap = CreditTrap
    /\ turn.stable.pages = IF NoSpace \/ CreditTrap THEN 1 ELSE 2
    /\ S!Load(turn.stable, Page - 2, 2) = <<97, 0>>
    /\ (result = <<1>> => S!Load(turn.stable, Page, 1) = <<0>>
                         /\ S!Load(turn.stable, 2 * Page - 1, 1) = <<0>>)
RoundTrip == stage = "published" =>
    /\ ~turn.trap /\ S!Load(turn.heap, 7, 2) = <<42, 43>>
    /\ S!Load(turn.stable, Page - 2, 3) = <<97, 42, 43>>
Bounds == stage = "checked" => turn.trap = BoundsTrap
Publication == S!Load(turn.stable, 0, 1) = <<1>> =>
    /\ turn.stable.pages = 2 /\ S!Load(turn.stable, Page - 1, 2) = <<42, 43>>
Durable == stage \in {"finished", "later"} =>
    IF CreditTrap \/ Query \/ BoundsTrap \/ plan \in {"trap", "budget"}
    THEN turn = Entry
    ELSE IF NoSpace THEN turn = [Entry EXCEPT !.stable = S!Store(@, 1, <<7>>)]
    ELSE /\ ~turn.trap /\ S!Load(turn.stable, 0, 2) = <<1, 7>>
         /\ S!Load(turn.stable, Page - 2, 3) = <<97, 42, 43>>
         /\ S!Load(turn.heap, 7, 2) = <<42, 43>>

NeverRefusal == ~(stage = "finished" /\ result = <<-1>> /\ S!Load(turn.stable, 1, 1) = <<7>>)
NeverCreditTrap == ~(stage = "finished" /\ CreditTrap /\ turn = Entry)
NeverReject == ~(stage = "finished" /\ plan = "reject" /\ turn.stable.pages = 2)
NeverQuery == ~(stage = "finished" /\ plan = "replicated" /\ turn = Entry)
NeverZeroEnd == ~(stage = "checked" /\ plan = "zeroEnd" /\ ~turn.trap)
NeverZeroTrap == ~(stage = "checked" /\ plan = "zeroStable" /\ turn.trap)
NeverZeroSkip == ~(stage = "checked" /\ plan = "zeroHeap" /\ ~turn.trap)
NeverBadRead == ~(stage = "finished" /\ plan = "stableRead" /\ turn = Entry)
NeverBadWrite == ~(stage = "finished" /\ plan = "heapWrite" /\ turn = Entry)
NeverCommitted == ~(stage = "later" /\ plan = "update" /\ turn.stable.pages = 2)
=============================================================================
