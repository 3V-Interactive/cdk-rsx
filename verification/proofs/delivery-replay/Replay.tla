------------------------------- MODULE Replay -------------------------------
EXTENDS Naturals, Sequences
IC == INSTANCE ICRules
Task == INSTANCE TaktRemote
Frame == INSTANCE ReactorFrame
CONSTANT Mode
VARIABLES pc, image, view
vars == <<pc, image, view>>
Count(b) == IF b THEN 1 ELSE 0

\* Each cut is after the named host action has settled. ACK and peer
\* execution are observed independently in the Chat fixture.
Chat == <<"ack", "applied", "malformed", "retryDenied", "keepDenied",
          "interleaved", "reconciled", "kept", "fresh", "retained",
          "duplicate", "evicted", "redelivered">>
Ack == <<"ackCleanup", "ackKeepDenied", "ackReplay">>
Native == <<"nativeCalling", "nativeKeepDenied", "nativeBlocked",
            "nativeReconciled", "nativeKept">>
Handler == <<"handlerCalling", "handlerBlocked", "handlerReconciled",
             "earlySucceeded", "earlyKeepDenied", "earlyCleanup",
             "missingCalling", "missingBlocked", "missingReconciled", "missingKept">>
Recovery == <<"nativeRecovered">>
Timer == <<"declined", "declinedAgain", "funded", "fired", "quiet",
           "serialTrap", "serialResume", "serialNext">>
Fixture == Chat \o Ack \o Native \o Handler \o Recovery \o Timer
\* Ask for the retry after two intervening actions, then search all order-
\* preserving subsequences. Keep protocol guards even in the mutant.
Control == <<"ack", "applied", "malformed", "keepDenied", "interleaved", "retryDenied">>
Plan == CASE Mode = "Fixture" -> Fixture
          [] Mode = "Eviction" -> Chat
          [] Mode \in {"HandlerSafe", "ReleaseOnSink", "AssumeSuccess"} -> Handler
          [] OTHER -> Control
Broken == Mode \in {"BlindRetry", "Reduce"}
Contains(seq, a) == \E n \in DOMAIN seq : seq[n] = a

Initial == [task |-> Task!Calling, tx |-> Frame!Sender, rx |-> Frame!Receiver,
            version |-> 1, paused |-> FALSE, inbox |-> 0, requests |-> 0,
            messages |-> 0, copies |-> 0, own |-> 0, receipt |-> 0, effects |-> 0]
Limit == 300
Evicted(n) == IF n > Limit THEN n - Limit ELSE 0
\* A batch of unrelated distinct messages. Only the original receipt matters.
More(s, n) ==
    [s EXCEPT !.messages = @ + n, !.requests = @ + n, !.copies = @ + n, !.own = @ + n,
              !.receipt = IF @ <= Evicted(s.messages + n) THEN 0 ELSE @]
\* The first sender retains a separate history. The intervening sender
\* consumes a slot at their common target, but has its own local copy.
Repeat(s) ==
    LET delivered == Count(s.receipt = 0)
        copied == Count(s.own > Limit)
    IN [s EXCEPT !.requests = @ + 1, !.messages = @ + delivered,
                  !.receipt = IF @ = 0 THEN s.messages + 1 ELSE @,
                  !.effects = @ + delivered, !.copies = @ + copied, !.own = @ + copied]
Retry(s) ==
    LET t == IF Broken THEN [s.task EXCEPT !.uncertain = FALSE] ELSE s.task
    IN IF Task!CanRetry(t) THEN [s EXCEPT !.task = Task!Retry(t)] ELSE s

ChatEnabled(s, a) ==
    CASE a = "ack" -> s.tx.pending
      [] a = "applied" -> s.rx.queued
      [] a = "malformed" -> s.inbox = 1 /\ s.task.awaiting
      [] a \in {"keepDenied", "interleaved", "retryDenied"} ->
          s.task.phase = "blocked" /\ ~s.task.awaiting
      [] a = "reconciled" -> s.receipt = 1 /\ s.task.phase = "blocked"
      [] a = "kept" -> s.task.resolved /\ ~s.tx.pending /\ s.inbox = 0
      [] OTHER -> s.version = 2
ChatStep(s, a) ==
    CASE a = "ack" -> [s EXCEPT !.tx = Frame!Ack(Frame!Reserve(@)),
                                !.rx = Frame!Receive(@, FALSE, FALSE),
                                !.paused = TRUE, !.requests = @ + 1]
      [] a = "applied" -> [s EXCEPT !.rx = Frame!Dispatch(@), !.inbox = 1,
                                   !.messages = @ + 1, !.receipt = 1, !.effects = @ + 1]
      [] a = "malformed" -> [s EXCEPT !.task = Task!Reply(@, FALSE, FALSE),
                                     !.paused = FALSE, !.inbox = 0]
      [] a = "retryDenied" -> Retry(s)
      [] a = "keepDenied" -> [s EXCEPT !.paused = TRUE,
                               !.version = IC!Commit(@, @ + 1, s.task.resolved, TRUE)]
      [] a = "interleaved" -> [More(s, 1) EXCEPT !.paused = FALSE, !.own = s.own]
      [] a = "reconciled" ->
          [s EXCEPT !.task = Task!Resolve(@), !.copies = @ + 1, !.own = @ + 1]
      [] a = "kept" -> [s EXCEPT !.version = @ + 1]
      [] a \in {"fresh", "evicted"} -> More(s, 1)
      [] a = "retained" -> More(s, Limit - s.messages)
      [] a \in {"duplicate", "redelivered"} -> Repeat(s)
ChatView(s) ==
    LET t == s.task
        live == Count(t.awaiting)
        peer == Count(s.rx.queued)
        removed == Evicted(s.messages)
    IN <<s.version, s.paused, t.phase, t.attempts, t.awaiting, t.uncertain,
         s.effects, s.receipt, Count(~t.resolved), live, 0, Count(s.tx.pending),
         s.inbox, Count(s.tx.charged), live, Count(s.tx.charged), s.requests,
         s.requests - peer, peer, s.messages, s.copies, s.messages - removed, removed>>

\* Peer effect and sender cleanup are both complete at this checkpoint.
\* It places no order on those two events within a round.
ReleaseAck(x) == [x EXCEPT !.tx = Frame!Release(@), !.cleanups = @ + 1]
TrappedAck ==
    LET rx == Frame!Receive(Frame!Receiver, FALSE, FALSE)
        old == [tx |-> Frame!Reserve(Frame!Sender), rx |-> Frame!Dispatch(rx),
                effects |-> Count(rx.queued), sentinel |-> 0, cleanups |-> 0,
                prepares |-> 1, decoded |-> 0]
        temp == [old EXCEPT !.sentinel = 1, !.tx = Frame!Ack(@), !.decoded = @ + 1]
    IN IC!Callback(old, temp, ReleaseAck, FALSE, TRUE)
AckStep(s, a) ==
    CASE a = "ackCleanup" -> TrappedAck
      [] a = "ackKeepDenied" ->
          IC!Commit(s, [s EXCEPT !.tx = Frame!Ack(@)], ~s.tx.pending, TRUE)
      [] a = "ackReplay" ->
          LET received == Frame!Receive(s.rx, FALSE, FALSE)
          IN [s EXCEPT !.prepares = @ + 1, !.tx = Frame!Ack(Frame!Reserve(@)),
                       !.rx = Frame!Dispatch(received), !.decoded = @ + 1,
                       !.effects = @ + Count(received.queued)]
AckView(s) ==
    LET charged == Count(s.tx.charged)
    IN <<0, 0, 0, charged, charged, 2 * charged, s.sentinel, s.effects,
         s.prepares, Count(s.tx.pending), s.cleanups, s.decoded>>

Launch(result, cleanups) ==
    [task |-> Task!Calling, physical |-> Count(IC!Dispatched(TRUE, 0, TRUE, TRUE)),
     sentinel |-> 0, effects |-> 1, result |-> result, cleanups |-> cleanups,
     running |-> TRUE, answered |-> FALSE]
FinishNative(s, ok) == [s EXCEPT !.task = Task!Reply(@, ok, FALSE), !.physical = 0,
                                 !.running = FALSE, !.answered = ok]
ReleaseNative(s) == FinishNative(s, FALSE)
NativeStep(s, a) ==
    CASE a = "nativeCalling" -> Launch("Succeeded(101)", 0)
      [] a = "nativeBlocked" ->
          IC!Callback(s, [s EXCEPT !.sentinel = 1], ReleaseNative, FALSE, TRUE)
      [] a = "nativeReconciled" -> [s EXCEPT !.task = Task!Resolve(@)]
      [] a = "nativeKeepDenied" -> IC!Commit(s, ReleaseNative(s), s.physical = 0, TRUE)
      [] a = "nativeKept" -> s
      \* Input 2 already ran once while input 1 was blocked, before reconciliation.
      [] a = "nativeRecovered" ->
          [FinishNative(Launch("Succeeded(102)", s.cleanups), TRUE) EXCEPT !.effects = @ + 1]
ProbeView(s) ==
    LET t == s.task
        done == t.phase = "done"
    IN <<Count(~done), Count(t.awaiting), s.physical, 0, s.physical,
         2 * s.physical, s.sentinel, s.effects,
         IF done THEN s.result ELSE "Running",
         IF done THEN "" ELSE IF t.uncertain THEN "Blocked(Unknown)" ELSE "Calling",
         IF done THEN 0 ELSE t.attempts, t.uncertain, s.cleanups>>

\* An owned future survives a successful sink. Its finalizer supplies
\* Unknown only when no sink ran, including on a normal return.
Sink(s) ==
    [s EXCEPT !.task = Task!Reply(@, TRUE, FALSE), !.answered = TRUE,
              !.physical = IF Mode = "ReleaseOnSink" THEN 0 ELSE @]
Finish(s, normal) ==
    [s EXCEPT !.running = FALSE, !.physical = 0,
              !.task = IF s.answered THEN @
                       ELSE Task!Reply(@, normal /\ Mode = "AssumeSuccess", FALSE)]
Cleanup(s) == [Finish(s, FALSE) EXCEPT !.cleanups = @ + 1]
HandlerStep(s, a) ==
    CASE a = "handlerCalling" -> Launch("Succeeded(103)", 0)
      [] a = "earlySucceeded" -> Sink(Launch("Succeeded(104)", s.cleanups))
      [] a = "missingCalling" -> Launch("Succeeded(105)", s.cleanups)
      [] a \in {"handlerBlocked", "earlyCleanup"} ->
          IC!Callback(s, [s EXCEPT !.sentinel = 48879], Cleanup, FALSE, TRUE)
      [] a = "missingBlocked" -> IC!Callback(s, Finish(s, TRUE), Cleanup, TRUE, TRUE)
      [] a \in {"handlerReconciled", "missingReconciled"} ->
          [s EXCEPT !.task = Task!Resolve(@)]
      [] a = "earlyKeepDenied" -> IC!Commit(s, Finish(s, TRUE), s.physical = 0, TRUE)
      [] a = "missingKept" -> s
HandlerEnabled(s, a) ==
    CASE a = "handlerCalling" -> TRUE
      [] a \in {"handlerReconciled", "missingReconciled"} ->
          s.task.uncertain /\ ~s.task.awaiting /\ ~s.running
      [] a \in {"earlySucceeded", "missingCalling", "missingKept"} ->
          s.task.phase = "done" /\ s.physical = 0
      [] OTHER -> s.running
HandlerLifetime == pc = 0 \/ image.physical = Count(image.running)
HandlerOutcome ==
    IF pc = 0 \/ image.running THEN TRUE
    ELSE IF image.answered \/ image.task.resolved THEN image.task.phase = "done"
    ELSE image.task.phase = "blocked" /\ image.task.uncertain /\ ~image.task.awaiting
HandlerSafety == HandlerLifetime /\ HandlerOutcome

\* A deposit allows the next due retry. Only a committed dispatch can run
\* the executor. A serial callback trap preserves the earlier start.
TimerStep(s, a) ==
    CASE a = "declined" -> [hooks |-> 1, funded |-> FALSE, pending |-> TRUE, fired |-> 0]
      [] a = "declinedAgain" -> [s EXCEPT !.hooks = @ + 1]
      [] a = "funded" -> [s EXCEPT !.funded = TRUE]
      [] a \in {"fired", "quiet"} ->
          IF s.pending /\ IC!Dispatched(s.funded, 0, TRUE, TRUE)
          THEN [s EXCEPT !.pending = FALSE, !.fired = @ + 1] ELSE s
      [] a = "serialTrap" -> [started |-> 1, finished |-> IC!Commit(0, 1, FALSE, TRUE)]
      [] a \in {"serialResume", "serialNext"} ->
          [s EXCEPT !.started = @ + 1, !.finished = IC!Commit(@, @ + 1, TRUE, TRUE)]
TimerView(s, a) ==
    CASE a \in {"declined", "declinedAgain"} -> <<s.hooks, 0, 0>>
      [] a \in {"funded", "fired", "quiet"} -> <<s.fired, 0, 0, 0, 0>>
      [] OTHER -> <<0, 0, 0, s.started, s.finished>>

Init == pc = 0 /\ image = Initial /\ view = <<>>
Take(i) ==
    LET a == Plan[i]
        after == CASE Contains(Chat, a) -> ChatStep(image, a)
                   [] Contains(Ack, a) -> AckStep(image, a)
                   [] Contains(Native \o Recovery, a) -> NativeStep(image, a)
                   [] Contains(Handler, a) -> HandlerStep(image, a)
                   [] Contains(Timer, a) -> TimerStep(image, a)
    IN /\ IF Contains(Chat, a) THEN ChatEnabled(image, a) ELSE TRUE
       /\ IF Contains(Handler, a) THEN HandlerEnabled(image, a) ELSE TRUE
       /\ pc' = i /\ image' = after
       /\ view' = CASE Contains(Chat, a) -> ChatView(after)
                    [] Contains(Ack, a) -> AckView(after)
                    [] Contains(Native \o Handler \o Recovery, a) -> ProbeView(after)
                    [] Contains(Timer, a) -> TimerView(after, a)
Next ==
    \/ \E i \in (pc + 1)..Len(Plan) : (Mode = "Reduce" \/ i = pc + 1) /\ Take(i)
    \/ (pc = Len(Plan) \/ Mode = "Reduce") /\ UNCHANGED vars
Spec == Init /\ [][Next]_vars
NeverComplete == pc < Len(Plan)
NoBlindRetry == image.task.attempts = 1
PermanentDedup == image.effects <= 1
=============================================================================
