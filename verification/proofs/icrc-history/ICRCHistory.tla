--------------------------- MODULE ICRCHistory ---------------------------
EXTENDS Naturals, Sequences

\* Global block ID i corresponds to TLA+ sequence position i+1. A payload
\* models the whole open-ended map except phash. Use <<>> for no parent.
Start == [archive |-> <<>>, local |-> <<>>]
Blocks(log) == log.archive \o log.local
Size(log) == Len(log.archive) + Len(log.local)
Tip(log, Hash(_)) ==
    IF Size(log) = 0 THEN [count |-> 0, hash |-> <<>>]
    ELSE [count |-> Size(log), hash |-> Hash(Blocks(log)[Size(log)])]

Add(log, payload, Hash(_)) ==
    LET block == [value |-> payload, phash |-> Tip(log, Hash).hash]
    IN [log EXCEPT !.local = Append(@, block)]

\* Logical visibility after the ledger has confirmed the stored prefix.
\* The archive and ledger can each retain a physical copy while in flight.
Archive(log, count) ==
    IF count \in 1..Len(log.local)
    THEN [archive |-> log.archive \o SubSeq(log.local, 1, count),
          local |-> SubSeq(log.local, count+1, Len(log.local))]
    ELSE log

\* One ID per request. A route is a hint, never a proof.
Route(log, id) ==
    IF id \in 0..(Size(log)-1)
    THEN IF id < Len(log.archive) THEN "archive" ELSE "local"
    ELSE "missing"

\* A checkpoint is a previously verified length and digest. At genesis
\* use Tip(Start, Hash). Validate the ledger certificate before calling Pin.
Reader(checkpoint) ==
    [phase |-> "idle", saved |-> checkpoint, target |-> checkpoint,
     left |-> checkpoint.count, expected |-> checkpoint.hash, pending |-> <<>>]

Pin(reader, ledger, cert) ==
    IF /\ reader.phase = "idle"
       /\ cert.authentic /\ cert.ledger = ledger /\ cert.fresh
       /\ cert.last_block_index >= reader.saved.count
    THEN [reader EXCEPT !.phase = "reading",
                        !.target = [count |-> cert.last_block_index+1,
                                    hash |-> cert.last_block_hash],
                        !.left = cert.last_block_index+1,
                        !.expected = cert.last_block_hash]
    ELSE reader

\* Read backwards. A schema is necessary even with a valid hash, because
\* representation-independent hashing does not commit variant tags.
Present(reader, id, block, Hash(_), Valid(_)) ==
    LET joins == id = reader.saved.count
    IN IF /\ reader.phase = "reading"
          /\ id+1 = reader.left
          /\ Valid(block)
          /\ Hash(block) = reader.expected
          /\ (joins => block.phash = reader.saved.hash)
       THEN [reader EXCEPT !.phase = IF joins THEN "verified" ELSE "reading",
                           !.pending = <<block>> \o @,
                           !.left = id, !.expected = block.phash]
       ELSE reader

\* Commit the batch and the new checkpoint together.
Finish(reader) ==
    IF reader.phase = "verified"
    THEN [checkpoint |-> reader.target, batch |-> reader.pending]
    ELSE [checkpoint |-> reader.saved, batch |-> <<>>]
=========================================================================
