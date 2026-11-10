# Backend diagnostics and proof-report hygiene

Factory baseline `430ec47887efde032f48b5e6735d3697017f0758`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. SDK implementation and verifier
installations are unchanged. These are acceptance-code repairs, not new
allocator theorems or product instruction measurements.

## Kani diagnostics travel with their reports

The previous [reviews](../../../research/verification/reviews/astra-foundation-20261104.md) identified
inconsistent handling of the known backend warning `not enough arguments,
inserting non-deterministic value`. That warning says a backend call was
altered by inserting an invented argument. A successful report alone cannot
qualify such a run. Ordinary unrelated compiler warnings remain allowed.

The shared [run consumer](../../tools/kani.py) now requires both a regular
`result.json` and its regular `run.log`, rejects that exact warning after
normalizing whitespace, then applies the existing full source-obligation and
result checks. Common, physical, platform, stable and buddy-step runners all
use this consumer. The pure report checker remains available for solver-free
report fixtures; it is no longer an actual runner's final acceptance path.

Every [comparison producer](../../tools/equality_bridge.py) records both report
and log content hashes. Its consumer requires both identities, checks both
files again and reruns diagnostic/report validation at consumption. Removing
the log, changing even benign diagnostics or supplying the unsupported warning
with a newly matching log hash is rejected. The buddy logical-model runner
also keeps the source producers' diagnostic logs in its before/after content
checks. This remains owner-controlled file admission, not an adversarial
concurrent filesystem sandbox or a proof that no other verifier diagnostic
could ever affect correctness.

Research and experimental results use `EXPERIMENTAL_UNQUALIFIED`, including
registered `*-research` suites. Normal successes and designated counterexamples
retain their distinct status. Unregistered suites still fail before invoking a
verifier. Adding a source inventory does not itself qualify a research result.

## Verus local proof identities

Fresh actual Verus reports reproduced a smaller omission defect: deleting
`word_lemmas::allocated_popcount_prefix` or
`authority::covering_runs_overlap` from `func-details` was accepted despite the
unchanged success summary. This does not show that the real reports omitted
those functions or that an old theorem was false.

The existing reviewed required-name tuples now include every local proof
function and the recursive specification functions that generate termination
obligations: 15 identities for words, 12 for authority. Deleting any required
identity is rejected. Existing whole-crate, obligation-count, proof-note,
version and exact negative-diagnostic checks remain. This is an explicit
source-reviewed manifest, not an independent Verus VC generator or kernel.
Pure imported specifications and external verifier/model correctness retain
their existing trust boundaries.

## Checks

The solver-free regressions exercise benign warnings, wrapped backend warnings,
green reports and designated negatives with unsupported diagnostics, absent or
symlinked logs/reports, changed producer logs, missing log identities, consumer
rechecks, research labels and deletion of each required Verus function identity.

```sh
python3 -B tests/verification/run.py discover -p 'test_*.py'
python3 verification/tools/kani.py run ceil32 --timeout 90
python3 verification/tools/verus.py run --timeout 90
```

Fresh actual comparison qualification also runs all seven equality/count/rounding
producer suites, requires their positive and exact negative reports, then consumes
the complete ticket with log identities. The mathematical Verus suites retain
their separate scope; their source-identity record is not a production
correspondence proof. Generated output stays ignored and is removed after the
integration owner preserves these findings.

The component checks pass **181 runner tests**. The source producer and designated
rounding negative both pass under the common diagnostic gate. Fresh mathematical
Verus runs pass 32 word obligations and 12 authority obligations; the corresponding
negatives leave only their designated failure (31 and 11 discharged obligations).
No source-body or verifier implementation change was needed for these repairs.

The final comparison refresh at component commit `6f646ada` passes all seven
producer suites and consumes their complete log-bound ticket. The specialized
physical runner then passes its four native-window checks and exact endian
negative through the same shared diagnostic consumer. These runs retain their
source identities; they are not a fresh 148-report page-pool proof. The subsequent
test/notes change adds the independent source-declaration coverage check and does
not change producer or runner inputs.

## Final control, configuration and whole-crate goal gates

The Fable MAX source review of factory
`c018e9da12b7da3fd40e4851c5fb9c62e6ca8c40` identified omitted model controls,
local Why3 configuration drift and a goal-enumeration boundary that stopped at
`page_pool/proof`. This source repair follows the separate equality provenance
repair `3b4f9b04103ea896310e4abe535b77d2ebdecdeb`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4` is unchanged. No tool pin, proof
contract or solver budget changes here.

`creusot.py controls` now runs every erasure control, the semantic control and
every `MODEL_CONTROLS` entry, including `payload-bound-model` and
`dirty-handoff`. An ordinary proof run schedules the same complete controls;
individual `run --control NAME` remains available. Dispatcher tests cover both
entry paths and registration of another model control.

The effective Why3 configuration is retained in each caller's `binaries`
identity and revalidated after execution. The private auto-generated config is
admitted with exactly `[main]` values `magic=14`, `running_provers_max=32`,
`memlimit=1000`, `timelimit=5.0`; custom sections, incomplete configs, symlinks
and changed values fail. An initially absent file and subsequent normal
auto-generation have the same normalized identity. The fixed prover-command
config's content hash is also bound. Tracked Why3find settings remain 5 seconds,
depth 6; this gate does not increase time, depth or memory limits.

A follow-up audit of `0729dea0` found that frontend and closure cache setup
overrode `XDG_CONFIG_HOME` after obtaining that identity. Both now inherit the
gated base configuration directory while retaining private Cargo, target and
cache directories; no other caller overrides the effective configuration.
The closure runner also seals every staged Rust source, manifest, lock and
Why3find settings file, rechecking all completed variants plus original inputs
and the binary/configuration identity after each variant and finally. Six
solver-free controls cover the actual child environment, content/symlink drift,
changes to an earlier variant, and tool/configuration drift. Closure qualification
remains strict erasure translation only; renewed compiler qualification is pending.

Read-only `why3 prove --print-theory` on the frozen translation found **20**
Coma files and **25** goals outside the proof subtree, contrary to the review's
goal-free observation: four Clone goals; eight Debug goals, including imported
formatting preconditions; four Eq marker goals; five PartialEq body goals; and
four separately named `refines` goals. These are generated original-source
derives for Config, Owner, PoolError and Run. They were excluded by both the old
subtree enumeration and proof selection. They are not newly proved traits. In
particular, the `refines` formulas quantify a result without relating it to the
actual comparison body; they cannot replace the qualified equality producers.

The audit of all **179** checked Coma files found no direct local derive helper
imports or calls, but found two `eq_Result_unit_PoolError` imports/calls in the
native ownership witnesses. Their executable assertions now inspect the
Result variant with explicit matches, preserving their Ok-only check without
instantiating that comparison law. The existing six native-qualified comparison
wrappers remain the explicit Owner/Run/Option comparison boundary.

The shared inventory now task-prints every Coma in each caller's crate. The
page-pool and resource-control callers classify the exact 20 original-source
files and their 25 goals separately as **unproved original-source goals**.
Unknown outside files, extra or missing goals, and unchecked derived helpers
including container specializations in checked Coma fail admission. Other
callers admit no outside files. The entire crate stays in the before/after
content identity. Real task-printer controls reject omitted goals and extra
outside files, including goal-free files; no solver runs in these tests.

The current checked-source helper manifest admits exactly twelve full program
names involving Config, Owner, PoolError or Run: the reviewed structural
Result branches, residual conversions, error identity, Option observation and
move/fallback operations. New helpers, including `clone_Run`, `cloned_Run` and
`from_elem_Run`, require review; generated suffixes do not inherit admission.
Known dynamic Debug/PartialEq/Eq/Clone constructors involving those types also
fail, including logical constructor declarations. Logical DeepModel definitions
and unrelated scalar helpers remain separate. Rechecking all 179 frozen Coma
files still rejects exactly the two old Result comparisons described above.
This is a finite reviewed current-source/translation boundary bound by source,
stage and whole-crate hashes plus the manifest. The pinned helper naming uses
only the first relevant function type argument; it is not a generic
instantiation or call-graph proof and does not establish universal trait isolation.

The reusable `resource_admission.py cloned` and `from-elem` controls inject calls
inside the existing `actual_owner_witness`, preserving the method inventory.
They require successful strict translation, then whole-crate admission must
reject exactly the pair `clone_Run` and `cloned_Run`, or the single
`from_elem_Run`, in that witness's Coma file. Compile/erasure errors, another helper/path, unrelated goal failures or
missing rejection cannot qualify; neither control starts proof search. Both
are included in `all`. The from-elem vector is observed through its logical
length, keeping the designated runtime helper separate from a new `len_Run`
import. These source controls still require actual compiler qualification.

The frontend enum fixture has another generated producer:
`impl_Clone_for_Tag/clone.coma`. Read-only task printing of both enum variants
finds exactly `vc_clone_Tag`. Frontend proof/report scope now covers the whole
crate, including that checked Clone producer and every prefixed `proof/` client.
The wrong-tag control still permits only its designated open goal; Clone and
all other imported goals must close. No original derive is trusted or dropped
to achieve this scope. Fresh compiler/prover qualification remains pending.

Fresh translation must confirm that the two Result helpers disappear, and
fresh native producers and prover qualification must exercise the complete
controls under the repaired frontend. This checkpoint includes source and unit
checks plus read-only task printing; it claims no renewed allocator proof.
All **276** verification-tool unit tests pass, including **62** focused Creusot
tests. Documentation and research-index checks pass. Reproduce the source gate
checks with `python3 -B tests/verification/run.py discover -p 'test_*.py'`.

The checked-Coma leak audit also rejects local-type dynamic Debug/PartialEq/Eq/
Clone constructors, including the actual `dyn_Debug_of_ref_Option_Run` spelling.
Those constructors can conceal an unchecked derived method behind dispatch;
ordinary unrelated scalar Debug and closure helpers remain admitted. The new
control extends the exact pinned naming guard, not a general Rust call graph.

## Repaired-tool qualification checkpoints

The [parallel report](../../../research/verification/qualifications/batches1-5.md) records fresh four-suite frontend and
closure qualification at `a9fc1fa8`, both real derived-helper admission controls
at `6020b7b6`, and automated native witness/Index/Perm qualification at
`2e40898c`. Generated `Clone_Tag` is included and proved. Successful component
replays at `6020b7b6` also exercise the strict whole-crate inventory and repaired
native handoffs; see the [component audit](component-replay-batch5.md).

The final initializer/scope repair at `29d92b04` has a freshly printed complete
inventory of 180 admitted files/657 main-imported goals, plus twenty original-derived
files/twenty-five goals separately **unproved**. The older 179-file counts above
refer to their historical source populations. Full core/control replay remains
pending at this checkpoint. All 312 integrated verification-tool unit tests pass;
source/body/import and complete tool/configuration validation also pass.

## Open-only model-control reports

At factory `29d92b044390500f385f6a8516052210d1f7217e`, with unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, the count-model and Run equality-model
controls each emitted exactly their intended null main goal and no closed
leaves. The existing negative validator correctly refused both. The ceiling
and Option-model controls passed their original single-file gates.

Only those two observed open-only controls now select the unchanged existing
`counting/ceil32_model_checked` producer in the same prove invocation as their
false anchor. Consumption uses the existing negative-directory validator:
exactly those two reports must exist, every support/imported goal must close,
precisely the designated main leaf remains open, and total closed leaves must
be positive. Paired controls additionally require exit code 1, exactly one
designated `Goal Coma` diagnostic, the single-unproved-file error and its known
Why3find launcher-failure trailer, with no unrelated compiler/tool errors.

No proof source, false mutation, trusted leaf, verifier budget, global report
validator or main positive branch changes. The existing ceiling producer is an
independent arithmetic check, not an added tautology. Other model controls keep
their existing single-file selection and admission. Forty-eight source-only
unit tests cover selection in both stages, exact report/import populations,
process/root diagnostics and unchanged rejection rules.

Fresh qualification at runner source
`a7bcc7d609ad4cdc908f9c513850bb041027dd04`, unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, and immutable tool
`6jsb7a72jzazhdgzpil4sh0w75lk8a70` passes. The default translation first refreshes
all seven native bridge suites and passes strict erasure and the complete
180-file/657-goal inventory, with twenty original-derived files/twenty-five
goals separately unproved. Its exact 32-file staged hash map and every printed
goal-file/name set match the full positive run at `29d92b04`; that earlier full
proof retains its source identity and was not rerun under this control-only
runner change.

Both paired controls then refresh their own seven native producer suites and
complete source inventory. Count and equality each admit exactly two reports,
two goals, one closed ceiling-producer leaf and one designated open leaf, with
exit code 1 and only the expected root failure diagnostics. Independent report
consumption confirms these populations. Each staged map differs from the
default only by its exact authored false-model mutation in `counting.rs` or
`equality.rs`. Source and tool inputs stayed unchanged throughout all three
jobs. These are qualified rejection controls, not proofs of the false models
or new allocator/runtime guarantees.

The final complete acceptance combines the full `29d92b04` positive
(180 reports/657 goals/2,613 leaves), nine common controls there, these two
paired controls at `a7bcc7d6`, all seven resource controls and both native-zero
controls. All 322 integrated tool tests pass. Formatting follow-up `c9e82b9d`
passes fresh strict translation/native producers and reproduces every one of
the 200 complete printed theory files byte-for-byte. Exact source identities,
including the unproved original-derived population, remain in the
[parallel report](../../../research/verification/qualifications/batches1-5.md).
