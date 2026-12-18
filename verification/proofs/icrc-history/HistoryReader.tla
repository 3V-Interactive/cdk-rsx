--------------------------- MODULE HistoryReader ---------------------------
EXTENDS Naturals, Sequences
H == INSTANCE ICRCHistory
VARIABLES log, issued, reader, applied, event

\* A transfer example with every other field fixed by the schema. Each
\* element of the digest represents the bytes for one amount. Nat(42)
\* and Blob(0x2a) intentionally have the same digest in this abstraction.
Amounts == <<42, 17, 42>>
Payload(n) == [tag |-> "Nat", amount |-> Amounts[n]]
Hash(b) == Append(b.phash, b.value.amount)
Valid(b) == b.value.tag = "Nat" /\ b.value.amount \in Nat
Prefix(n) == SubSeq(Amounts, 1, n)
Expected(n) == [value |-> Payload(n), phash |-> Prefix(n-1)]
Checkpoint(n) == [count |-> n, hash |-> Prefix(n)]
Cert(n) == [ledger |-> "token", authentic |-> TRUE, fresh |-> TRUE,
            last_block_index |-> n-1, last_block_hash |-> Prefix(n)]

Init ==
    /\ log = H!Start /\ issued = 0
    /\ reader = H!Reader(H!Tip(log, Hash)) /\ applied = <<>> /\ event = "new"

Issue ==
    /\ issued < Len(Amounts)
    /\ log' = H!Add(log, Payload(issued+1), Hash) /\ issued' = issued+1
    /\ event' = "issued" /\ UNCHANGED <<reader, applied>>

Move ==
    /\ \E count \in 1..Len(log.local) : log' = H!Archive(log, count)
    /\ event' = "archived" /\ UNCHANGED <<reader, applied, issued>>

\* An authentic, recent tip may name a historical prefix. A preceding
\* read, the current poll or a later query may observe a different height.
Offer ==
    /\ \E n \in 1..issued, reason \in {"ok", "expired", "other", "forged"} :
        LET cert == [Cert(n) EXCEPT !.fresh = reason # "expired",
                        !.ledger = IF reason = "other" THEN "unrelated" ELSE "token",
                        !.authentic = reason # "forged"]
            untrusted == reader.phase # "idle" \/ reason # "ok" \/ n <= Len(applied)
        IN /\ reader' = H!Pin(reader, "token", cert)
           /\ event' = IF untrusted /\ reader' # reader THEN "untrusted"
                       ELSE IF reader.phase # "idle" THEN "inFlight"
                       ELSE IF reason # "ok" THEN reason
                       ELSE IF n < Len(applied) THEN "old"
                       ELSE IF n = Len(applied) THEN "replayed" ELSE "pinned"
    /\ UNCHANGED <<log, issued, applied>>

\* A reset ledger can certify a suffix with a different predecessor.
\* A new certificate cannot overwrite a read already in progress.
Fork ==
    /\ reader.phase = "idle" /\ Len(applied) = 1 /\ issued >= 2
    /\ LET b == [Expected(2) EXCEPT !.phash = <<99>>]
           cert == [Cert(2) EXCEPT !.last_block_hash = Hash(b)]
           pinned == H!Pin(reader, "token", cert)
       IN /\ reader' = H!Present(pinned, 1, b, Hash, Valid)
          /\ event' = IF reader' = pinned THEN "forkRefused" ELSE "forkAccepted"
    /\ UNCHANGED <<log, issued, applied>>

Fetch ==
    /\ reader.phase = "reading"
    /\ LET id == reader.left - 1
           route == H!Route(log, id)
           b == IF route = "archive" THEN log.archive[id+1]
                ELSE log.local[id+1-Len(log.archive)]
       IN \E mode \in {"honest", "wrongId", "changed", "wrongType", "omitted"} :
            LET label == IF mode = "wrongId" THEN id+1 ELSE id
                returned == CASE mode = "changed" -> [b EXCEPT !.value.amount = 0]
                              [] mode = "wrongType" -> [b EXCEPT !.value.tag = "Blob"]
                              [] OTHER -> b
            IN /\ reader' = IF mode = "omitted" THEN reader
                            ELSE H!Present(reader, label, returned, Hash, Valid)
               /\ event' = IF mode = "honest" THEN route
                           ELSE IF reader' = reader THEN mode ELSE "invalid"
    /\ UNCHANGED <<log, issued, applied>>

Publish ==
    /\ reader.phase # "idle"
    /\ LET out == H!Finish(reader)
       IN /\ applied' = applied \o out.batch
          /\ reader' = H!Reader(out.checkpoint)
          /\ event' = IF reader.phase = "verified"
                      THEN IF Len(applied) = 0 THEN "applied" ELSE "extended"
                      ELSE IF applied' = applied /\ out.checkpoint = reader.saved
                           THEN "discarded" ELSE "partial"
    /\ UNCHANGED <<log, issued>>

Next == Issue \/ Move \/ Offer \/ Fork \/ Fetch \/ Publish

\* Ground truth comes from the original requests, independently of storage.
LogPreserved ==
    /\ H!Size(log) = issued
    /\ \A i \in 1..issued : H!Blocks(log)[i] = Expected(i)
    /\ H!Tip(log, Hash) = Checkpoint(issued)
Pinned == event # "untrusted"
Joined == event # "forkAccepted"
Checked == event # "invalid"
Atomic == event # "partial"
ExactPrefix ==
    /\ Len(applied) <= issued
    /\ reader.saved = Checkpoint(Len(applied))
    /\ \A i \in 1..Len(applied) : applied[i] = Expected(i)

NeverArchivedRead ==
    ~(event = "archive" /\ reader.phase = "verified"
      /\ Len(reader.pending) = 3 /\ Len(log.archive) = 1)
NeverPartial == ~(reader.phase = "reading" /\ Len(reader.pending) > 0)
NeverOmitted == ~(event = "omitted" /\ Len(reader.pending) > 0)
NeverWrongType == event # "wrongType"
NeverOldTip == event # "old"
NeverExpired == event # "expired"
NeverFork == event # "forkRefused"
NeverHistorical == ~(event = "applied" /\ Len(applied) < issued)
NeverExtended == ~(event = "extended" /\ Len(applied) = Len(Amounts))
===========================================================================
