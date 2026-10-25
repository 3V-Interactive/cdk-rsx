----------------------------- MODULE Delivery -----------------------------
EXTENDS Naturals, FiniteSets

\* A bounded, per-(peer, priority lane) reliable stream. Message identity is
\* (channel, sequence). A receive commits its prefix and inbox atomically;
\* independent inbox items may process out of sequence. Processing commits an
\* item's effect and progress atomically. No remote
\* participant idempotency claim is hidden in that local atomic transition.
CONSTANTS Channels, MessageCount, BatchSize, InboxCapacity,
          ForgetBeforeAck, RewriteOrigin, ResetCursorOnRecovery

VARIABLES produced, acked, stored, processed, effects, origins,
          phase, first, last, response

vars == <<produced, acked, stored, processed, effects, origins,
          phase, first, last, response>>
Min(a, b) == IF a < b THEN a ELSE b
Max(a, b) == IF a > b THEN a ELSE b
\* Each envelope has its own authenticated origin, not one caller per stream.
Origin(c, i) == <<c, i>>
\* Sequence 0 is absent, MessageCount + 1 is an incorrect relay identity.
Origins == {Origin(c, i) : c \in Channels, i \in 0..(MessageCount + 1)}

Init ==
  /\ produced = [c \in Channels |-> 0]
  /\ acked = [c \in Channels |-> 0]
  /\ stored = [c \in Channels |-> 0]
  /\ processed = [c \in Channels |-> {}]
  /\ effects = [c \in Channels |-> [i \in 1..MessageCount |-> 0]]
  /\ origins = [c \in Channels |-> [i \in 1..MessageCount |-> Origin(c, 0)]]
  /\ phase = [c \in Channels |-> "idle"]
  /\ first = [c \in Channels |-> 0]
  /\ last = [c \in Channels |-> 0]
  /\ response = [c \in Channels |-> 0]

Admit(c) ==
  /\ produced[c] < MessageCount
  /\ produced' = [produced EXCEPT ![c] = @ + 1]
  /\ UNCHANGED <<acked, stored, processed, effects, origins,
                  phase, first, last, response>>

Send(c) ==
  /\ phase[c] = "idle"
  /\ acked[c] < produced[c]
  /\ first' = [first EXCEPT ![c] = acked[c] + 1]
  /\ last' = [last EXCEPT ![c] = Min(produced[c], acked[c] + BatchSize)]
  /\ phase' = [phase EXCEPT ![c] = "sent"]
  /\ acked' = IF ForgetBeforeAck
               THEN [acked EXCEPT ![c] = last'[c]] ELSE acked
  /\ UNCHANGED <<produced, stored, processed, effects, origins, response>>

\* A full inbox may accept an empty prefix. Duplicates are acknowledged, not
\* appended again. Prefix length is nondeterministic within the capacity bound.
Receive(c, n) ==
  /\ phase[c] = "sent"
  /\ first[c] <= stored[c] + 1
  /\ n \in stored[c]..Min(last[c], Cardinality(processed[c]) + InboxCapacity)
  /\ stored' = [stored EXCEPT ![c] = n]
  /\ origins' = [origins EXCEPT ![c] =
       [i \in 1..MessageCount |->
         IF i > stored[c] /\ i <= n
         THEN IF RewriteOrigin THEN Origin(c, MessageCount + 1) ELSE Origin(c, i)
         ELSE origins[c][i]]]
  /\ response' = [response EXCEPT ![c] = n]
  /\ phase' = [phase EXCEPT ![c] = "reply"]
  /\ UNCHANGED <<produced, acked, processed, effects, first, last>>

ReceiveAny(c) == \E n \in 0..MessageCount : Receive(c, n)
ReceiveProgress(c) == \E n \in 0..MessageCount :
                       n > stored[c] /\ Receive(c, n)

Acknowledge(c) ==
  /\ phase[c] = "reply"
  /\ acked' = [acked EXCEPT ![c] = Max(@, response[c])]
  /\ phase' = [phase EXCEPT ![c] = "idle"]
  /\ UNCHANGED <<produced, stored, processed, effects, origins,
                  first, last, response>>

\* Before receive this means no delivery; after receive this is a lost reply.
LoseTransport(c) ==
  /\ phase[c] # "idle"
  /\ phase' = [phase EXCEPT ![c] = "idle"]
  /\ UNCHANGED <<produced, acked, stored, processed, effects, origins,
                  first, last, response>>

Process(c, i) ==
  /\ i \in (1..stored[c]) \ processed[c]
  /\ effects' = [effects EXCEPT ![c][i] = @ + 1]
  /\ processed' = [processed EXCEPT ![c] = @ \cup {i}]
  /\ UNCHANGED <<produced, acked, stored, origins,
                  phase, first, last, response>>

ProcessAny(c) == \E i \in 1..MessageCount : Process(c, i)

\* Abstract recovery discards transient transport state, preserving all durable
\* ownership. It does not assert that the IC permits upgrade of a live call.
Recover ==
  /\ phase' = [c \in Channels |-> "idle"]
  /\ stored' = IF ResetCursorOnRecovery
               THEN [c \in Channels |-> 0] ELSE stored
  /\ UNCHANGED <<produced, acked, processed, effects, origins,
                  first, last, response>>

Next == Recover \/ \E c \in Channels :
          Admit(c) \/ Send(c) \/ ReceiveAny(c) \/ Acknowledge(c)
          \/ LoseTransport(c) \/ ProcessAny(c)

Spec == Init /\ [][Next]_vars

\* Conditional liveness: healthy processing and repeatedly successful network
\* opportunities. Strong fairness excludes infinitely losing every useful call.
FairSpec == Spec /\ \A c \in Channels :
  WF_vars(Admit(c)) /\ WF_vars(Send(c)) /\ WF_vars(ProcessAny(c))
  /\ SF_vars(ReceiveProgress(c)) /\ SF_vars(ReceiveAny(c))
  /\ SF_vars(Acknowledge(c))

TypeOK ==
  /\ produced \in [Channels -> 0..MessageCount]
  /\ acked \in [Channels -> 0..MessageCount]
  /\ stored \in [Channels -> 0..MessageCount]
  /\ processed \in [Channels -> SUBSET (1..MessageCount)]
  /\ effects \in [Channels -> [1..MessageCount -> 0..2]]
  /\ origins \in [Channels -> [1..MessageCount -> Origins]]
  /\ phase \in [Channels -> {"idle", "sent", "reply"}]
  /\ first \in [Channels -> 0..MessageCount]
  /\ last \in [Channels -> 0..MessageCount]
  /\ response \in [Channels -> 0..MessageCount]

PrefixAcknowledgement == \A c \in Channels : acked[c] <= stored[c]
NoAdmittedLoss == \A c \in Channels : \A i \in 1..produced[c] :
                   i > acked[c] \/ i <= stored[c]
ReceiverOwnership == \A c \in Channels :
  /\ processed[c] \subseteq 1..stored[c]
  /\ stored[c] <= produced[c]
  /\ stored[c] - Cardinality(processed[c]) <= InboxCapacity
ExactlyOnceLocalEffect == \A c \in Channels : \A i \in 1..MessageCount :
  effects[c][i] = IF i \in processed[c] THEN 1 ELSE 0
ImmutableOrigin == \A c \in Channels : \A i \in 1..stored[c] :
                    origins[c][i] = Origin(c, i)
EventuallyDrained == <> (\A c \in Channels :
  acked[c] = MessageCount /\ processed[c] = 1..MessageCount)
=============================================================================
