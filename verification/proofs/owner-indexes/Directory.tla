----------------------------- MODULE Directory -----------------------------
EXTENDS Naturals, Sequences
X == INSTANCE OwnerIndexes
CONSTANT Fault
VARIABLES db, outcome, frameOK

\* A single self-referencing table. Zero means absent in this example.
Row(code, team, manager, reviewer, mentor) ==
    [code |-> code, team |-> team, manager |-> manager, reviewer |-> reviewer,
     mentor |-> mentor, votes |-> 0]
Some(key) == IF key = 0 THEN {} ELSE {key}
Code(id, r) == {r.code}
Team(id, r) == Some(r.team)
Manager(id, r) == Some(r.manager)
Reviewer(id, r) == Some(r.reviewer)
Mentor(id, r) == Some(r.mentor)
Seed == <<Row(1,0,0,0,0), Row(2,0,0,0,0), Row(3,1,2,0,0),
          Row(4,1,3,2,0), Row(5,1,0,2,2)>>

\* The observed image includes all four reverse indexes explicitly.
Init ==
    /\ db = [rows |-> Seed, codes |-> X!Entries(Seed,Code),
             teams |-> X!Entries(Seed,Team), managers |-> X!Entries(Seed,Manager),
             reviewers |-> X!Entries(Seed,Reviewer), mentors |-> X!Entries(Seed,Mentor)]
    /\ outcome = "start" /\ frameOK = TRUE

\* Rows 3 and 4 cascade on deleting 2. Both fields of surviving row 5
\* must clear together. Its new image must still pass app validation.
Clear(id, r, fields) ==
    [r EXCEPT !.reviewer = IF "reviewer" \in fields THEN 0 ELSE @,
              !.mentor = IF "mentor" \in fields THEN 0 ELSE @]
Validate(rows) ==
    /\ X!Foreign(rows, Team, DOMAIN rows)
    /\ X!Foreign(rows, Manager, DOMAIN rows)
    /\ X!Foreign(rows, Reviewer, DOMAIN rows)
    /\ X!Foreign(rows, Mentor, DOMAIN rows)
    /\ (5 \in DOMAIN rows => rows[5].reviewer = rows[5].mentor)

Apply(rows, touched, verdict) ==
    LET reindex == IF Fault = "SkipEdit" /\ verdict = "edit" THEN {} ELSE touched
    IN /\ db' = [rows |-> rows,
                 codes |-> X!Maintain(db.codes, rows, Code, reindex),
                 teams |-> X!Maintain(db.teams, rows, Team, touched),
                 managers |-> X!Maintain(db.managers, rows, Manager, touched),
                 reviewers |-> X!Maintain(db.reviewers, rows, Reviewer, touched),
                 mentors |-> X!Maintain(db.mentors, rows, Mentor, touched)]
       /\ frameOK' = X!Frame(db.rows, db'.rows, touched)
       /\ outcome' = verdict

Refuse(reason) ==
    /\ db' = IF Fault = "RefusedWrite" THEN [db EXCEPT !.teams = {}] ELSE db
    /\ outcome' = reason
    /\ frameOK' = (db = db')

Put(id, code, team) ==
    LET row == Row(code,team,0,0,0)
        rows == X!Patch(db.rows, [i \in {id} |-> row], {})
    IN IF ~X!Unique(rows, Code) /\ Fault # "Collision" THEN Refuse("duplicate")
       ELSE IF ~Validate(rows) /\ Fault # "Orphan" THEN Refuse("orphan")
       ELSE LET changed == IF Fault = "Neighbor" /\ 5 \in DOMAIN rows
                           THEN [rows EXCEPT ![5].votes = 1] ELSE rows
            IN Apply(changed, {id}, IF id \in DOMAIN db.rows THEN "edit" ELSE "add")

Plan(rows, roots) ==
    X!DeletePlan(DOMAIN rows, roots, X!Edges(rows, Team, "team"),
                 X!Edges(rows, Manager, "manager"),
                 X!Edges(rows, Reviewer, "reviewer") \cup X!Edges(rows, Mentor, "mentor"))

Remove(roots) ==
    LET plan == Plan(db.rows, roots)
        changed == X!DeleteRows(db.rows, plan, Clear)
    IN IF ~plan.allowed THEN Refuse("blocked")
       ELSE IF ~Validate(changed) \/ ~X!Unique(changed,Code) THEN Refuse("invalid")
       ELSE LET data == IF Fault = "PartialClear" /\ 5 \in plan.nullified
                        THEN [changed EXCEPT ![5].mentor = 2] ELSE changed
            IN Apply(data, plan.deleted \cup plan.nullified, "delete")

Next ==
    \/ Put(4, 6, 1)
    \/ Put(6, 3, 1)
    \/ Put(6, 7, 9)
    \/ Put(6, 7, 1)
    \/ Remove({1,2,5})
    \/ Remove({2})
    \/ Remove({6})

Indexes ==
    /\ X!Complete(db.rows, Code, db.codes)
    /\ X!Complete(db.rows, Team, db.teams)
    /\ X!Complete(db.rows, Manager, db.managers)
    /\ X!Complete(db.rows, Reviewer, db.reviewers)
    /\ X!Complete(db.rows, Mentor, db.mentors)
Integrity == X!Required(db.rows, Code) /\ X!Unique(db.rows, Code) /\ Validate(db.rows)
Frames == frameOK

\* Only the three members of team 1 have a team index entry. Check
\* exact membership and ID order even when every projected key ties.
Before(a,b) == a[1] < b[1] \/ (a[1] = b[1] /\ a[2] < b[2])
Scans ==
    LET pairs == <<<<1,3>>, <<1,4>>, <<1,5>>>>
    IN /\ X!Scalar(Seed, Team) /\ ~X!Required(Seed, Team)
       /\ ~X!Unique(Seed, Team)
       /\ X!Scan(Seed, Team, pairs, Before)
       /\ ~X!Scan(Seed, Team, Append(pairs, <<1,5>>), Before)
       /\ ~X!Scan(Seed, Team, <<pairs[3], pairs[1], pairs[2]>>, Before)
       /\ ~X!Scan(Seed, Team, Tail(pairs), Before)
       /\ ~X!Frame(Seed, X!Patch(Seed, <<>>, {4,5}), {5})

\* Expected results derived directly from the seed, independent of the planner.
Plans ==
    LET plan == Plan(Seed,{2})
        blocked == Plan(Seed,{1,2,5})
        cycle == X!DeletePlan({1,2,3,4}, {1}, {},
                    {<<1,2,1>>,<<1,3,1>>,<<2,4,1>>,<<3,4,2>>,<<4,1,1>>}, {})
    IN /\ plan.allowed /\ plan.deleted = {2,3,4} /\ plan.nullified = {5}
       /\ plan.clears = {<<2,5,"reviewer">>, <<2,5,"mentor">>}
       /\ X!DeleteRows(Seed,plan,Clear) = [id \in {1,5} |-> Row(id,IF id = 5 THEN 1 ELSE 0,0,0,0)]
       /\ ~blocked.allowed /\ blocked.deleted = {} /\ blocked.nullified = {}
       /\ X!DeleteRows(Seed,blocked,Clear) = Seed
       /\ ~Plan(Seed,{2,9}).allowed
       /\ cycle.allowed /\ cycle.deleted = {1,2,3,4}

NeverEdited == ~(outcome = "edit" /\ <<6,4>> \in db.codes /\ <<4,4>> \notin db.codes)
NeverBlocked == outcome # "blocked"
NeverDuplicate == outcome # "duplicate"
NeverOrphan == outcome # "orphan"
NeverAdded == ~(outcome = "add" /\ <<7,6>> \in db.codes /\ <<1,6>> \in db.teams)
NeverDeleted == ~(outcome = "delete" /\ DOMAIN db.rows = {1,5} /\ db.mentors = {})
=============================================================================
