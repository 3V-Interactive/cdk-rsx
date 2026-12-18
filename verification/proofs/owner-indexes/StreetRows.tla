----------------------------- MODULE StreetRows -----------------------------
EXTENDS Naturals, FiniteSets, Sequences
N == INSTANCE Nested
X == INSTANCE OwnerIndexes

\* Strengthen the existing native register comparison without changing its
\* actions, replies or projection. ID and column order match Nested.tla.
GraphInitial == N!GraphInitial
GraphActions == N!GraphActions
GraphStep(s,a) == N!GraphStep(s,a)
GraphLabel(a) == N!GraphLabel(a)
GraphResult(r) == N!GraphResult(r)
GraphProject(s) == N!GraphProject(s)

Road(id, row) == {row[2]}
Zone(id, row) == {row[3]}
Before(a,b) == a[1] < b[1] \/ (a[1] = b[1] /\ a[2] < b[2])
Pairs(flat) == [i \in 1..(Len(flat) \div 2) |-> <<flat[2*i-1], flat[2*i]>>]
GraphInvariant(s) ==
    LET records == s.chain.memory.directory
        ids == {records[i][1] : i \in DOMAIN records}
        rows == [id \in ids |-> records[CHOOSE i \in DOMAIN records : records[i][1] = id]]
    IN /\ N!GraphInvariant(s)
       /\ Cardinality(ids) = Len(records)
       /\ Len(N!Index(records,2)) = 2 * Len(records)
       /\ Len(N!Index(records,3)) = 2 * Len(records)
       /\ X!Unique(rows,Road) /\ X!Required(rows,Road)
       /\ X!Required(rows,Zone) /\ X!Foreign(rows,Zone,{1,2})
       /\ X!Scan(rows, Road, Pairs(N!Index(records,2)), Before)
       /\ X!Scan(rows, Zone, Pairs(N!Index(records,3)), Before)
=============================================================================
