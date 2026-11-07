# Minima mixed bulk issuance — batch 14

Work begins at factory `2528dd704`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product code is unchanged;
the runtime-fix counter remains **2**. This is a scoped composition task, with
final qualification pending. Earlier full-byte SAT callers already capped;
this task does not repeat them or raise their budgets.

## Actual transition and supplied resource

The [runner](../../tools/minima_bulk.py) consumes the
[publication component's](minima-publication-batch9.md) exact source builder:
complete unchanged `Shared::claim_pages` and `clear`, actual Slot/Page,
PageDirectory, PageSink and both destination implementations. The unused Shared
receiver is a type shell for its two static methods. Global represents Nyxus
metadata origin; the actual mutable Root/Rc/RefCell adapter is outside this cut.

Each positive caller owns one exclusive initialized five-page slice, with actual
65,536-byte physical pages. An initial logical prefix of four pages contains a
header, an existing linear page1, a separate live exterior page2 and a free page3.
The fifth physical page is an already supplied fresh-capacity reservation.
Its allocation/origin and the lawful zero suffix of successful growth remain
explicit physical lower laws; numeric metadata does not construct permission.
The sole shape assumption constrains this independently supplied slice length.
It assumes no byte contents, allocator state or transition result.

The actual request for two pages consumes free page3 then issues fresh page4.
The actual destination grows from `[1]` to `[1,3,4]`. Both an actual retained Vec
and an actual PageDirectory are checked; the latter remains inline at len3.
Two concrete u64-generation seeds cover 13→14 and MAX-1→MAX. The complete body
derives each issued generation and slot state, absence of duplicates, exterior
exclusion and the complete-page bounds required by the
[existing byte-loop predicate](minima-mapping-batch13.md). This is a bounded
source transition, not arbitrary free-list/map induction.

Safe `split_at_mut` operations separately derive full-page mutable resources
from that same physical owner, using the established identities. Distinct
updates to the reused and fresh resources preserve header/exterior observations;
every loan rejoins the original slice origin. This is a resource compatibility
witness, not a refinement of physical provider IO. There are no independent
Minima and Hylix permissions and no numeric-address permission constructor.

## Byte-effect and growth leaves

`QueryImage` is explicitly a point-query **projection** of successful Memory
effects. It retains the same full slice and seeds a small five-byte point state
from an arbitrary u16 byte position in each physical page. IO updates that
abstract point state; it does not update the separately retained concrete image.
It is not a general implementation of unsafe Memory. The selected production clear still
executes every one of its sixteen real 4KiB write calls. The projection applies
the exact success law `after[p] = input[p-start]` inside the write and retains
the old point outside it. Growth applies the separately supplied zero-suffix
law. Neither law claims a checked physical allocator or installed provider.

The runner freshly produces and strictly reconsumes the existing mapping
component's all-input guard and positive deductive producer. That producer
checks the complete whole-image Image::write effect law, bounds and exterior
frame, together with the actual byte-loop consumers under an injective map.
Its original seals and complete artifacts become explicit external dependencies
of every new Kani consumer. The dependency supplies the checked byte-effect law;
it does not prove mutable provider dispatch or the semantic refinement of this
point-query carrier into every possible Memory implementation. Cross-verifier
composition is manual contract application; no automated proof imports the
deductive theorem into Kani's memory model.

The observer captures exactly one reserve, one physical growth and sixteen
clear calls before either actual destination push. A separate valid-metadata
caller checks arithmetic capacity refusal before reserve/grow/clear/publication.
This unchanged-before-effects result is only a preflight result. Postmutation
growth/clear failure must abort and quarantine the failed image; no native
rollback guarantee follows. The separate complete-SDK mapping native fixture
checks mixed reused/fresh growth and genuine partial-read/write-failure cases
under its existing finite scope.

## Controls and qualification

Independent authored obligations cover all fixture/helper assertions and covers.
The exact supplied-shape premise has one source/function/token/multiplicity
permit. A semantic negative runs the unchanged positive helper and falsely
claims the reused and fresh pages overlap; only that final assertion may fail.
A separate source mutation changes the actual fresh-page arithmetic; canonical
reconstruction rejects it before execution. It is not a semantic execution of
mutated production code.

Kani retains the existing publication profile: unwind40, normal safety checks,
90 seconds per harness and 180 seconds per child process. Private component
caches/targets are owned under one CLI lease. Any imported Creusot production or
audit that can touch its mutable cache holds that checkout's cache lease.
The CLI closes ambient environment state before imported native work. No
installer, continuation message, rollback journal or runtime proof metadata is
introduced. No performance result follows from these proof-only sources.

Final original producer identities, inventories, reports and independent audits
will be recorded after clean-source qualification. Generated output remains
ignored; only authored proof/configuration/test source and these findings enter
Git.

The first diagnostic at `13383eaa5` updated queries directly inside the complete
symbolic five-page byte object. It reached the unchanged90-second harness cap
with no completed check inventory (about9.2M SAT variables/39.6M clauses).
That is unqualified and not a runtime finding. The smaller point-state and
separate resource-witness cut above avoids that full physical-array encoding;
there is no larger-budget retry or whole-provider claim.
