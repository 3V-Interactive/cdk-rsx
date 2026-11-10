# Sixth-batch result admission repairs

Starting factory `f1aa554f1d755f3e5e83de12e1420d634a7e9476`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. These are host runner repairs for
[Astra findings F1/F2](../../../research/verification/reviews/astra-foundation-batch6-20261105.md). Product
implementation, proof Rust, frontend patches, solver configuration and budgets
are unchanged. This work does not add a theorem or enlarge any admitted scope.

## Sealed original receipts

The small standard-library-only [receipt helper](../../tools/run_receipt.py)
retains the original serialized input bytes in memory. Before accepting a run,
it requires that `inputs.json` is a regular nonsymlink file with those exact
bytes, both checkout HEADs match, and the factory and SDK are clean. Stage
inventories retain their original hashes and reject missing, changed or
symlinked files, including symlinked intermediate directories.

The helper is mandatory in native provider growth/resource/zero, Wasm authority,
stable leases, stable I/O and retained-region formal runs, and the shared core
and resource-admission runners. Each captures the helper itself among its
source inputs. Existing source, tool, configuration, obligation, cover,
translation and complete-report rechecks remain in place. Retained-region
native compiler controls keep their existing separate regular-file artifact
checks; their final `native.json` is a summary, not the formal input receipt.

Qualification now requires clean frozen source at entry and recheck, including
the shared Kani producer runner. There is no dirty-checkout qualification
adapter. This tightens the earlier native-provider allowance for an unchanged
dirty factory. Proof-side and runtime algorithms remain unchanged.

## Independent fatal diagnostics

The shared Kani consumer rejects anchored compiler/backend errors, thread panic
headers, crash/signal diagnostics and JSON compiler errors beside otherwise
complete positive or designated-negative reports. ANSI escapes are normalized.
Ordinary warnings, symbolic property descriptions mentioning panic, and Kani's
expected assertion-failure presentation remain allowed. The existing known
missing-argument backend warning remains fatal.

The three native provider report consumers now require the actual exit status
and complete diagnostic log. Semantic negatives require exit one, exactly their
named main-goal diagnostic, and exactly the two expected why3find root errors.
Other compiler/prover fatal diagnostics are refused. Positive reports require
exit zero and no root errors. Complete report and imported-goal checks and the
single designated open leaf are unchanged. Default dispatch tests retain every
required semantic, erasure and loan control.

These checks are host-side admission hardening, not a proof of the compilers,
verifiers, host filesystem or adversarial concurrent filesystem behavior.

## Regression coverage and replay

Pure tests use current actual product paths and each runner's real staging.
They cover missing/changed/symlinked receipts and stage inputs, identical-byte
symlinks, staged-directory symlinks, wrong declared identities, clean HEAD moves
with unchanged source/staging, and dirty factory/SDK capture and consumption.
Owned temporary Git repositories exercise identity/status mutations without
altering the real checkout. Fatal diagnostics are tested beside complete
source-derived positive and designated-negative report populations. Existing
mocked backend tests forward actual Git identity reads instead of inventing a
receipt identity.

Reproduction uses the existing isolated pinned tools; setup/install/update and
raw Kani invocation are unnecessary:

```sh
PYTHONPATH=verification/tools python3 -m unittest discover -s verification/tools -p 'test_*.py'
python3 verification/tools/native_provider_growth.py all
python3 verification/tools/provider_resource.py all
python3 verification/tools/provider_zero.py all
python3 verification/tools/wasm_authority.py all
python3 verification/tools/stable_leases.py
python3 verification/tools/stable_io.py
python3 verification/tools/retained_regions.py
python3 verification/tools/resource_admission.py all
python3 verification/tools/creusot.py controls
```

Fresh fixed-source results and their exact identity will be recorded after the
source commit. Earlier component qualifications retain the identities in their
own workstream notes; this repair does not retrospectively relabel them.

An intermediate `38efb2575559faed14e70ae4588269959f0183b6` replay passed
all four new Kani matrices, three native provider matrices and 399 Python tests.
Its first core bridge was refused before translation: a newly added redundant
`factoryStatus` field did not match the bridge's intentionally exact native
producer schema. The producer keeps that exact schema and enforces clean
factory status at entry, capture and recheck. The common receipt separately
records both statuses. A staging regression now checks the exact emitted
producer metadata keys. This failed bridge attempt is not a core proof pass;
the repaired source requires a new frozen replay.

## Frozen full pipeline qualification

All full proof pipelines below ran with clean factory
`f4c23a0af699f1dd6878d9fbcfcce6a0cc596cb9` and the SDK identity above.
The source commit preceded these runs. Default solver limits and existing
logical contracts, role flags, assumptions, exclusions and finite bounds were
preserved.

| Completed pipeline | Actual positive population | Required controls |
| --- | --- | --- |
| Wasm authority | 2 harnesses, 20 satisfied covers | 2 exact negatives |
| Stable leases | 4 harnesses, 11 satisfied covers | 2 exact negatives |
| Stable I/O | 4 harnesses, 10 satisfied covers | 3 exact negatives |
| Retained regions | 7 harnesses, 20 satisfied covers | 3 exact negatives; native callback executes and 3 exact lifetime compile failures |
| Native growth | 5 reports, 23 goals, 23 closed leaves | semantic and erasure |
| Native provider resource | 7 reports, 32 goals, 32 closed leaves | semantic, erasure and borrow |
| Native zero | 3 reports, 11 goals, 11 closed leaves | semantic and erasure |
| Full core/resource positive | 180 reports, 657 goals, **2,615 closed leaves** | all 7 resource controls and all 11 core controls below |

The four Kani component matrices total 17 positive harnesses and 61 mandatory
covers, plus ten exact negative controls. The native positive matrices total
15 reports/66 goals/66 closed leaves. These are existing scoped contracts
replayed through stronger host gates, not new logical coverage. Twenty original
source files/twenty-five goals remain explicitly unproved. The previous
historical full-core leaf count was 2,613; the actual fresh solver result is
2,615. Different proof splitting does not enlarge the theorem set.

The full positive output is `creusot-20261105T144844Z-0ec9a8a4`. Its backend
printed `Proved (180 files)` and the normal consumer accepted exit zero after
all receipt, source, staged-input, tool, bridge, complete-goal and complete-report
rechecks. The integration owner independently compared it with the earlier
frozen baseline: **all 32 staged hashes and all 200 complete printed Why3 theory
raw hashes are identical**, without normalization. Theory equality and this
actual solver completion are separate observations.

Resource default dispatch completed all seven controls with exit zero. Root
and count each retain exactly one designated open goal; their actual closed
leaf counts are 322 and 317 respectively. The last two controls are authoring
admission rejections, not proofs of a false proposition.

| Resource control | Actual output ID |
| --- | --- |
| root | `resource-20261105T151018Z-root-d6181985` |
| count | `resource-20261105T151333Z-count-3be8318e` |
| erasure | `resource-20261105T151644Z-erasure-48bd2ddf` |
| overlap | `resource-20261105T151650Z-overlap-ea4764d5` |
| duplicate | `resource-20261105T151656Z-duplicate-0071dd13` |
| cloned | `resource-20261105T151701Z-cloned-17606ead` |
| from-elem | `resource-20261105T151717Z-from-elem-1b7996eb` |

All eleven core controls also completed with CLI exit zero and their exact
expected rejection marker. Two additional owned worktrees ran disjoint control
sets at the same frozen `f4c23a0a` identity, using private caches and existing
immutable tools. Each control freshly refreshed all seven native producer
suites. The 77 resulting producer records repeat the same seven import scopes;
they are not 77 distinct new proofs.

| Core control | Actual output ID |
| --- | --- |
| claim-zero-omission | `creusot-20261105T150439Z-e21ef81f` |
| claim-zero-erasure | `creusot-20261105T150633Z-489cf061` |
| erasure | `creusot-20261105T150750Z-7eba9b72` |
| claim-erasure | `creusot-20261105T150907Z-29da506e` |
| semantic | `creusot-20261105T151024Z-97de55d6` |
| count-model | `creusot-20261105T151246Z-395d6e28` |
| payload-bound-model | `creusot-20261105T150436Z-0e03d055` |
| dirty-handoff | `creusot-20261105T150737Z-f74fbfa2` |
| ceil-model | `creusot-20261105T151010Z-cf5d6463` |
| equality-model | `creusot-20261105T151223Z-9cb11dbc` |
| option-equality-model | `creusot-20261105T151437Z-dacca41a` |

The complete **399 Python tests pass** at `f4c23a0a` (205.917 seconds).
Documentation checks pass 1,500 local links in 233 Markdown files, and research
indexes are current. All logical Rust, SDK bytes, frontend patches, tool pins,
solver configuration and assertion manifest remain byte-unchanged from the
starting identity.

## Later diagnostic-only qualification

After the frozen pipelines completed, the integration review identified Cargo's
known JSON wrapper, `reason: "compiler-message"` with a nested `message.level`.
Classifier source `7fb7c8c05bc062ba7579828473d7b14e9cb5a1cb` now recognizes
that wrapper in both Kani and native provider diagnostic gates. It does not
recursively search arbitrary symbolic messages. Complete positive/negative
regressions reject nested `error`, `fatal` and `ice`, while allowing a nested
warning and unrelated symbolic JSON. Dispatch tests cover both no-argument and
explicit `all` native entry points.

All **91 focused admission tests pass** at this later source (37.622 seconds).
Its diagnostic/report consumers were applied to the actual completed `f4`
report/log populations: 37 Kani populations, comprising the component matrix
and three refreshes of the seven import suites, and six native
positive/semantic populations. All 43 original populations were admitted; all
43 benign warning/opaque-wrapper variants were admitted; all **301 fatal-log
mutations were rejected** (259 Kani, 42 native), including Cargo wrapper errors.
Copies used for tamper checks were temporary; original receipts/logs/reports
were not rewritten.

This is a **classifier-only admission replay**, not a fresh full pipeline or
solver run at `7fb7c8c0`. Factory/source closure changed, so the normal sealed
`f4` receipts cannot be claimed to verify under the later HEAD. Full proof and
receipt qualification retains the exact `f4` identity above. The integration
owner's later combined tests and source/theory comparisons are separate checks.

## Bounded helper assertion audit

A read-only audit of completed retained reports in six areas (stable I/O,
leases, retained regions, Wasm authority, allocation facade and slab allocation)
found zero unregistered authored assertion-macro properties among 465 emitted
macro-property instances across 23 run populations. Repeated harness/helper
instances are not distinct logical assertions. Compiler overflow/index checks
also have category `assertion`; panic-forbidden-call sentinels can report
`Success`, expressing checked panic absence. Blindly demanding `Unreachable`
would misclassify these real reports.

This is a bounded audit against the current pinned sources and emitted
populations. It is not general helper discovery, call-graph completeness or a
new future-authoring enforcement mechanism. The reviewed finite manifest and
its authoring obligations remain in force. No runtime state or proof framework
was added to make this claim.

## Compiler-control and remaining logical-control closure

A later independent caller audit found the same diagnostic omission in
compiler-failure controls: matching the expected erasure/borrow error still
allowed an appended compiler panic or LLVM failure. Source
`93233e11d11e4daf4b65e64f090a34c5542cc177` adds a shared fatal screen in the
already-captured `creusot.py`. Each caller first authorizes its exact ordinary
error population, then screens every remaining diagnostic. ANSI normalization,
raw Rust JSON and the known Cargo wrapper are included; arbitrary symbolic JSON
is not recursively searched.

Core and native erasure contexts share an exact designated-target guard.
Compiler controls require integer exit one, including the frontend entry point.
Provider/resource borrow guards retain their source-location and original-error
checks. All **141 focused tests pass** at this source (22.103 seconds), including
seven new complete-context/pipeline regressions. Seven fresh compiler-only
controls also pass their ordinary runner receipt/source/tool checks and CLI
exit zero. These invoke strict translation/compile rejection, not SMT search.

| Fresh compiler control | Actual output ID at `93233e11` |
| --- | --- |
| native growth erasure | `native-growth-20261105T153956Z-erasure-278dec0c` |
| native provider erasure | `provider-20261105T153957Z-erasure-d504f496` |
| native provider borrow | `provider-20261105T153958Z-alias-88bebd2f` |
| native zero erasure | `zero-20261105T154000Z-erasure-de4ae8ec` |
| resource erasure | `resource-20261105T154001Z-erasure-e72ea531` |
| resource overlapping loan | `resource-20261105T154007Z-overlap-a18ae522` |
| resource duplicate loan | `resource-20261105T154012Z-duplicate-9410605e` |

The seven original `f4` compiler logs and these seven fresh logs were reconsumed
under their specific guards and the frontend diagnostic grammar. All fourteen
baselines and ANSI/benign variants were admitted; **308 appended fatal
mutations were rejected** across the two consumers. No removed child-worktree
log was silently reconstructed or claimed to have been reconsumed.

The completed caller audit also identified adjacent logical-control sites and
nonzero compiler-exit guards. Source
`c0fe75d1be7c8e85155512d9fe0deceb1659d14f` centralizes logical rejection as
`require_logical_rejection(log, exit_code, main_goal)`: integer exit one, exactly
one named main, exactly the two expected why3find root errors, and the fatal
screen. Core semantic/model, resource root/count, indexed and frontend logical
controls and native semantic diagnostics use it. Indexed/closure compilation
uses the exact-exit frontend guard. Target-config compilation retains its
specific constant-evaluation error, authorizes only its ordinary headers, then
uses its already-captured Kani diagnostic screen. No new cross-target execution
or qualification is claimed. The integration owner separately wires the newer
allocator/buddy rejection helper to this same logical guard.

All **150 focused tests pass** at `c0fe75d1` (22.486 seconds). They include a
complete paired-model report population with two closed support leaves and one
designated open leaf, wrong exits, extra/wrong main diagnostics, malformed root
summaries, and independent fatal mutations. The shared guard also reconsumed
five retained actual `f4` native/resource logical logs: all baselines and
ANSI/benign variants were admitted, and all **55 fatal mutations were rejected**.

The `c0` logical-log checks and the historical-log part of the `932` checks are
**diagnostic-only replays**. Original `f4` proof/receipt identities remain
unchanged; there is no fresh full pipeline, solver result, or normal old-receipt
closure inferred at either later source. The seven fresh compiler-only `932`
results are separately identified above. Core control logs from removed A/B
worktrees are represented by their recorded historical qualification and exact
IDs, not a later replay claim. Product/proof Rust, staged algorithms, tools,
solver budgets, manifest and SDK remain unchanged.
