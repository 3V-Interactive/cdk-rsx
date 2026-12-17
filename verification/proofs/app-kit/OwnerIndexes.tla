--------------------------- MODULE OwnerIndexes ---------------------------
EXTENDS Naturals, FiniteSets, Sequences

\* A table is a finite function from primary IDs to app-defined rows.
\* Keys(id, row) returns a set. Use {} for an absent sparse key.
Entries(rows, Keys(_, _)) ==
    UNION {{<<key, id>> : key \in Keys(id, rows[id])} : id \in DOMAIN rows}

Complete(rows, Keys(_, _), entries) == entries = Entries(rows, Keys)

\* Compare the entire sequence, including repeated pairs and the tie order.
\* Before(pair, pair) is the application's strict order.
Scan(rows, Keys(_, _), pairs, Before(_, _)) ==
    LET seen == {pairs[i] : i \in DOMAIN pairs}
    IN /\ Complete(rows, Keys, seen)
       /\ Len(pairs) = Cardinality(seen)
       /\ \A i, j \in DOMAIN pairs : i < j => Before(pairs[i], pairs[j])

Scalar(rows, Keys(_, _)) ==
    \A id \in DOMAIN rows : Cardinality(Keys(id, rows[id])) <= 1

Required(rows, Keys(_, _)) ==
    \A id \in DOMAIN rows : Cardinality(Keys(id, rows[id])) = 1

Unique(rows, Keys(_, _)) ==
    \A i, j \in DOMAIN rows :
        i # j => Keys(i, rows[i]) \cap Keys(j, rows[j]) = {}

Foreign(rows, Keys(_, _), parentIDs) ==
    \A id \in DOMAIN rows : Keys(id, rows[id]) \subseteq parentIDs

\* Apply a proposed patch. A replacement takes precedence over removal.
Patch(rows, replacements, removed) ==
    [id \in ((DOMAIN rows \ removed) \cup DOMAIN replacements) |->
        IF id \in DOMAIN replacements THEN replacements[id] ELSE rows[id]]

\* Preserve unrelated rows, including their presence or absence.
Frame(before, after, touched) ==
    /\ DOMAIN before \ touched = DOMAIN after \ touched
    /\ \A id \in DOMAIN before \ touched : before[id] = after[id]

\* Incremental model for an edit. Check Complete independently on readback.
Maintain(entries, after, Keys(_, _), touched) ==
    LET changed == [id \in (DOMAIN after \cap touched) |-> after[id]]
    IN {pair \in entries : pair[2] \notin touched} \cup Entries(changed, Keys)

\* An edge is <<target, source, field>>. For multiple tables qualify both
\* IDs, for example <<"books", 3>>. Distinct fields may target the same row.
Edges(rows, Keys(_, _), field) ==
    {<<p[1], p[2], field>> : p \in Entries(rows, Keys)}

\* Follow all incoming cascades before selecting surviving SetNull sources.
\* A Restrict edge blocks even if its own source would be removed.
DeletePlan(live, roots, restrict, cascade, nullable) ==
    LET RECURSIVE Close(_)
        Close(ids) ==
            LET incoming == {e \in cascade : e[1] \in ids}
                more == ids \cup {e[2] : e \in incoming}
            IN IF more = ids THEN ids ELSE Close(more)
        doomed == Close(roots)
        valid == /\ roots \subseteq live
                 /\ \A e \in restrict \cup cascade \cup nullable :
                        e[1] \in live /\ e[2] \in live
                 /\ \A e \in restrict : e[1] \notin doomed
        clears == IF valid THEN {e \in nullable : e[1] \in doomed /\ e[2] \notin doomed}
                  ELSE {}
    IN [allowed |-> valid, deleted |-> IF valid THEN doomed ELSE {},
        clears |-> clears, nullified |-> {e[2] : e \in clears}]

\* Compute candidates. The caller still checks validation, uniqueness,
\* resource limits and any other admission rules before taking this step.
DeleteRows(rows, plan, Clear(_, _, _)) ==
    [id \in DOMAIN rows \ plan.deleted |->
        IF id \in plan.nullified
        THEN LET fields == {e[3] : e \in {edge \in plan.clears : edge[2] = id}}
             IN Clear(id, rows[id], fields)
        ELSE rows[id]]
=============================================================================
