-------------------------- MODULE ICCallBuilder ---------------------------
EXTENDS Naturals, Sequences, TLC
LOCAL API == INSTANCE ICSystemAPI
LOCAL IC == INSTANCE ICRules

\* One replicated Wasm turn. Supply liquid funds after the freezing
\* reserve and separate execution costs. Keep this reserve fixed through
\* the turn. All cycle amounts are representable. Each argument element
\* models one byte. Targets include a valid method and both callbacks.
LOCAL Empty == [open |-> FALSE, target |-> "", bytes |-> <<>>, available |-> 0,
                amount |-> 0, cleanup |-> FALSE, bounded |-> FALSE, timeout |-> 0]
Start(mode, liquid) ==
    IF Assert(mode \in {"U","T","Ry","Rt","C"} /\ liquid \in Nat, "Expected a replicated context")
    THEN [mode |-> mode, initial |-> liquid, liquid |-> liquid, draft |-> Empty,
          sent |-> <<>>, held |-> 0, trapped |-> FALSE, last |-> "none"]
    ELSE FALSE

LOCAL Trap(s) == [s EXCEPT !.trapped = TRUE, !.last = "trap"]
LOCAL Discard(s) == [s EXCEPT !.liquid = @ + s.draft.amount, !.draft = Empty]
LOCAL Active(s) == ~s.trapped /\ s.draft.open
\* capacity is the remaining payload allowance after the method name.
New(s, target, capacity) ==
    IF s.trapped \/ ~API!Listed("call_new", s.mode, 64) \/ capacity \notin Nat THEN Trap(s)
    ELSE [Discard(s) EXCEPT !.draft = [Empty EXCEPT !.open = TRUE, !.target = target,
                                                   !.available = capacity]]
Data(s, part) ==
    IF ~Active(s) \/ Len(part) > s.draft.available THEN Trap(s)
    ELSE [s EXCEPT !.draft.bytes = @ \o part, !.draft.available = @ - Len(part)]
Attach(s, amount) ==
    IF ~Active(s) \/ amount \notin 0..s.liquid THEN Trap(s)
    ELSE [s EXCEPT !.liquid = @ - amount, !.draft.amount = @ + amount]
Cleanup(s) ==
    IF ~Active(s) \/ s.draft.cleanup THEN Trap(s)
    ELSE [s EXCEPT !.draft.cleanup = TRUE]
Bound(s, seconds, cap) ==
    IF ~Active(s) \/ s.draft.bounded \/ seconds \notin Nat \/ cap \notin Nat THEN Trap(s)
    ELSE [s EXCEPT !.draft.bounded = TRUE, !.draft.timeout = IF seconds < cap THEN seconds ELSE cap]

\* Recompute ready for each attempt. In the reviewed replica, even a
\* failed attempt may have consumed this turn's callback allowance.
\* ready summarizes callback, queue and memory availability. Charge
\* the supplied transmission and execution prepayments only on success.
\* A normal failure releases just the current draft. It does not roll
\* back prior attempts. Distinguish the return code from later rejects.
Perform(s, ready, quote) ==
    IF ~Active(s) \/ ~Assert(quote \in Nat, "Negative prepayment") THEN Trap(s)
    ELSE IF ~ready \/ s.liquid < quote THEN [Discard(s) EXCEPT !.last = "2"]
    ELSE [s EXCEPT !.liquid = @ - quote, !.held = @ + quote, !.last = "0",
                   !.sent = Append(@, s.draft), !.draft = Empty]

\* Call exactly once after the last operation. Give only the committed
\* requests to the delivery model. Keep a separate callback ID per entry.
Finish(s, returned, fits) ==
    LET ok == returned /\ fits /\ ~s.trapped
        keep == Discard(s)
    IN [committed |-> ok, sent |-> IC!Commit(<<>>, keep.sent, ok, TRUE),
        liquid |-> IC!Commit(s.initial, keep.liquid, ok, TRUE),
        held |-> IC!Commit(0, keep.held, ok, TRUE)]
==========================================================================
