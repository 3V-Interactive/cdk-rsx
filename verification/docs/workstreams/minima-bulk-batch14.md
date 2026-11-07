# Minima mixed bulk issuance — batch 14

Work begins at factory `2528dd704`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product code is unchanged;
the runtime-fix counter remains **2**. The qualified original producer is
recorded below. Earlier full-byte SAT callers already capped; this task does
not repeat them or raise their budgets.

## Actual transition and supplied resource

The [runner](../../tools/minima_bulk.py) consumes the
[publication component's](minima-publication-batch9.md) exact source builder:
complete unchanged `Shared::claim_pages` and `clear`, actual Slot/Page,
PageDirectory, PageSink and both destination implementations. The unused Shared
receiver is a type shell for its two static methods. Global represents Nyxus
metadata origin; the actual mutable Root/Rc/RefCell adapter is outside this cut.

Each positive caller owns one exclusive initialized five-page slice, with actual
65,536-byte physical pages. An initial logical prefix of four pages contains a
header, an existing linear page 1, a separate live exterior page 2 and a free page 3.
The fifth physical page is an already supplied fresh-capacity reservation.
Its allocation/origin and the lawful zero suffix of successful growth remain
explicit physical lower laws; numeric metadata does not construct permission.
The sole shape assumption constrains this independently supplied slice length.
It assumes no byte contents, allocator state or transition result.

The actual request for two pages consumes free page 3 then issues fresh page 4.
The actual destination grows from `[1]` to `[1,3,4]`. Both an actual retained Vec
and an actual PageDirectory are checked; the latter remains inline at len 3.
Two concrete u64 generation seeds cover 13→14 and MAX-1→MAX. The complete body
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
executes every one of its sixteen real 4 KiB write calls. The projection applies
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

Kani retains the existing publication profile: unwind 40, normal safety checks,
90 seconds per harness and 180 seconds per child process. Private component
caches/targets are owned under one CLI lease. Any imported Creusot production or
audit that can touch its mutable cache holds that checkout's cache lease.
The CLI closes ambient environment state before imported native work. No
installer, continuation message, rollback journal or runtime proof metadata is
introduced. No performance result follows from these proof-only sources.

The first diagnostic at `13383eaa5` updated queries directly inside the complete
symbolic five-page byte object. It reached the existing harness limit of 90 seconds
with no completed check inventory (about 9.2M SAT variables/39.6M clauses).
That is unqualified and not a runtime finding. The smaller point-state and
separate resource-witness cut above avoids that full physical-array encoding;
there is no larger-budget retry or whole-provider claim.

## Qualified original cohort

Factory producer `9ba70546211a212ff2a7ef9eb22d3db97bd483b2`, SDK at the
unchanged pin above, qualified all eight originals. Separate CLI invocations
reconsumed each original, followed by the integration owner's independent audit
of all eight. An independent read-only peer review found no blocker within the
declared source/point-state/resource boundaries. Factory and SDK stayed clean;
later notes or integration commits do not replace this original identity.

| New original suite | Authored assertions / reached covers | All reported checks | Verifier time |
| --- | ---: | ---: | ---: |
| `linear` | 9 / 1 | 1,136 | 21.475s |
| `directory` | 9 / 1 | 1,188 | 20.277s |
| `preflight` | 4 / 1 | 887 | 2.600s |
| `negative` | 10 / 1 | 1,137 | 21.675s |

The three positive exits are zero. The negative exits one only at its exact
designated false-overlap assertion; every helper obligation and mandatory cover
remains valid. The separate canonical mutation is rejected before execution.
The fresh lower guard passes 60 checks, two semantic assertions and four covers
in 0.554s. Its exact dependent deductive producer closes 48 goals in 13 files with
119 discharged prover leaves. Every new formal consumer reconsumes and seals
those original dependencies. That records source-bound manual contract reuse;
it does not mechanize the point-carrier/provider refinement.

The separate complete-SDK native metadata/build and all three cases
(`success`, `read-error`, `write-fatal`) exit zero. They cover actual mixed
reused/fresh mappings, full physical-byte comparisons and genuine partial IO
followed by failed-image discard. These are finite witnesses under the existing
mapping fixture's scope, not a new formal growth/clear-failure theorem. Actual
production growth/clear fatal branches remain unchanged. The formal clearing
result stays conditional on the declared point-state byte and growth laws;
the safe physical slice split remains a separate compatibility witness.

The accepted initial generation seeds remain 13 and MAX-1, and the actual
PageDirectory stays inline at len 3. This cohort supplies no arbitrary bulk/map
induction, actual provider/growth-allocation proof, mutable Root refinement or
Wasm/IC rollback claim. No SDK/runtime code changed and no runtime defect was
confirmed; the cumulative counter remains **2**.

Original directories are under
`playground/verification-20261107-14/f-bulk/verification/tmp/`. The map
`minima-bulk-20261107T200527Z-cohort-ff3aaebf/map.json` has SHA-256
`ff79c53efbcca2376129d86d14811a790dfbe102d84741c2683a6b33aa606eae`.

| Original output | Seal SHA-256 |
| --- | --- |
| `minima-mapping-20261107T200057Z-guard-fbc2180b` | `1e740f52cae3a647711205150cafaccb45f807069a7ff57812193be582dfe5ec` |
| `minima-mapping-20261107T200106Z-positive-f6215516` | `3e541d6edcdcf71e2c8e151d0bdd8853a4db8e083bcc0230173e294f6d8cb341` |
| `minima-bulk-20261107T200249Z-linear-98b4bd01` | `98ed87bf6d5e70c6367e1af114e78e334456226fded1de9eee47e16fd02c9c70` |
| `minima-bulk-20261107T200334Z-directory-458b1414` | `bcd68da856fbe6e4b338fae20850bc5ee0908bf92e61e4c97408211ed2669f76` |
| `minima-bulk-20261107T200416Z-preflight-a0c63cdc` | `d462f244350d6822062f239747687ae4b0e2154ae41bac21839665057db7908e` |
| `minima-bulk-20261107T200440Z-negative-d3206777` | `953ecdc8772b8eecbb66b0d18533f98f3fde901c9e7312f29a48377dd96a082a` |
| `minima-bulk-20261107T200517Z-body-e9fe4b64` | `f884d4646ee66de01e188d8722c0884a7350e67420809a87c8da7d33a1660d4e` |
| `minima-mapping-20261107T200518Z-native-b80066ce` | `7bf66faab87ebd5363e009d7aebdce6feec8f2baa7460c79a8151f109d9589ef` |

Reproduce with `python3 -B verification/tools/minima_bulk.py all`; the `audit`
action accepts an original absolute `--output` and `--seal-sha256` without new
proof search or native execution. All 50 focused component/lower/admission/
process/lexer tests passed, along with documentation/index/diff checks.
Original generated evidence stays ignored until integration cleanup. Only
authored source, configuration, tests and these findings enter Git.
