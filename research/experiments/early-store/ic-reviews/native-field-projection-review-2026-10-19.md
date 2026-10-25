# Native whole-field projection: independent IC review

Read-only review of frozen `343cc9c4` in
`rrt/tmp/perf-round2/worktrees/takt-native-projection`, based on selected
`830e9b5f`, finds no remaining source blocker for the isolated native prototype.
The [receipt](native-field-projection-review-2026-10-19.json) pins eight exact
source files. No build, test or benchmark was rerun by this review. This is not
IC lifecycle or RRT performance qualification.

The first `8c11cfa0` source allowed safe construction of private-field tokens
through its public hidden constructor. That bypassed the generated fields'
visibility. The corrected constructor requires unsafe field authorization, while
ordinary callers use the source-visible generated `fields()` members. The derive
also uses a typed marker containing record, field value and index; this avoids
leaking a private custom field type through a public record's associated type.
The author reports seven focused native cases and six compile-fail checks,
including safe forgery, private fields, readonly writes and duplicate selections
in actual map calls. Both findings are resolved in the reviewed source.

`NativeMap::project/update/modify_fields` keep the existing current typed index
admission. A private address is derived from that index within one operation;
it is not independent authority or a persisted projection handle. All custom
lowering finishes before lookup. Identity-only edits receive detached values,
with no backing loan or Store capability. The ordinary unique Memory/borrow
boundary prevents successful overlapping mutation of that entry. No arena loan
survives lifting, user editing or ownership work.

Compiled whole-field offsets, bounds and distinct indices preserve initialized
padding and unselected bytes. One ordinary ReferenceChanges batch nets aliases
across selected fields, retains additions before removals and leaves unselected
multiplicities intact. Graph work may grow the arena, so publication obtains a
fresh loan at the unchanged current address. It finishes with one ordinary
collection revision. Trap rollback, per-Write disposal and bounded reclamation
remain existing Store behavior. Saved slot ABI/graph and root contracts are not
changed by compiler-only field tokens; KEEP still needs normal saved-contract
admission before any typed interpretation.

Grouped index reuse and selected publication are concrete source opportunities.
The author's final-marker native probe reports complete work-plus-cleanup ratios
of 0.767–0.793 for scalar projection/update and 0.721–0.774 for single-lookup scalar
modification at sizes 1/16/128. Read-only ratios are 0.949–0.987 and owning updates
0.969–0.984. All 63 fresh processes and resource/allocation/backing checks pass.
Those are author-reported host measurements, not metered IC instruction gains.
The Takt parent `remaining/queued` adaptation is a separate, later source change.

`fields_at` still requests a full-record-sized private byte window. Actual IC
retained memory lends that window without copying it; emitted selected loads and
stores determine work. The compiler may already eliminate unused parts of a full
snapshot, so logical byte savings alone are weak evidence, especially for reads.
The pinned `fc218` tracker independently charges first access and first dirty
events for 64-KiB regions. A narrower logical field does not prove fewer 80,000
instruction events without placement/access evidence. Historical phase4 Cell
profile shares predate NativeMap heads and cannot be assigned to this API.

No new runtime overlap scan, field epoch, plugin registry or view across await is
needed. A selected candidate still needs the relevant owning-field actual IC
alias/trap/KEEP gate and matched complete-pipeline measurement before adoption.
