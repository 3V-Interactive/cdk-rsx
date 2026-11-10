# Parallel verification

Proof components can be developed in separate factory worktrees and merged
after their contracts and implementation correspondence have been checked.
Use at most five active agents including the integration owner. Keep the SDK
pin fixed unless an implementation change is separately justified.

## Component boundaries

The continuation from factory `9d6587bf886e6223ada0abcfae68b2a9546f9336` uses SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3` and four workstreams:

| Workstream | Responsibility | Contract dependencies |
| --- | --- | --- |
| Lookup | Nearest head/end search and exact containing run | Scalar bit contracts, boundary summaries and concrete partition |
| Validation | Saved-image scanner establishes headers, ownership, partition and summaries | Raw reads and an explicit physical-page-count observation |
| Initialization | Initial formatting, reserved/protected runs and provider permission interface | Existing marker and narrowly stated provider primitives |
| Equality/release | Checked equality transfer and release preservation | Kani producer, model/compiler correspondence, then qualified lookup |

Each stream owns its new proof modules and a concise note beneath
`verification/docs/workstreams/`. Minimal module, runner and result-manifest
registrations can change in its branch. The integration owner resolves those
small shared edits and owns the maintained status summary.

Agree on shared contracts early. A provisional interface helps another agent
write its caller, but it is not a verified dependency. The caller's qualification
must include the actual checked producer or a clearly stated, separately
qualified cross-verifier boundary. Do not merge an assumed high-level algorithm
as though its implementation had been proved.

## Worktree isolation

Create branches from a recorded clean factory commit beneath ignored
`playground/verification-<date>/<component>/`. Immediately check that
`git rev-parse --show-toplevel` equals the intended new worktree path. The SDK
source at `cdk-rsx/` is already tracked in that worktree's unified commit.

The proof runners derive paths from their own checkout. Each worktree owns its
Cargo home, compiler target, Why3 configuration, solver cache, run directories
and leases. These mutable directories must not be shared between agents.
Creusot's source checkout is also private and must pass its ordinary revision,
clean-tree and lockfile checks.

The installed Nix verifier binaries and pinned compiler distributions may be
reused read-only. For this run, each worktree has its own Creusot source clone
and copied dependency registry, while its `nix-result` points to the same
immutable, hash-checked Nix installation. Kani/Verus/compiler installations are
read-only references. Do not run setup, update or install commands through a
shared installation. A new frontend patch is reviewed and built by its owner,
then distributed by its new immutable identity.

All solver output and staged production copies remain ignored. Source paths,
factory/SDK identities and exact inputs are recorded by each new run; a result
from the original checkout is not a fresh proof run in a worktree.

## Review and merge

1. Commit qualified proof source, fixtures, tool changes and concise findings.
   Record preconditions, trust, exact scope, commands, failures and remaining
   gaps in the component note. Do not commit generated evidence.
2. Review the contract against the production body. Check satisfiable inputs,
   boundary cases, intended negative failures and every imported guarantee.
   Saved-state validation must not assume the state it is supposed to validate.
3. Merge the branch here, retaining its commits. Resolve module/manifest edits
   as the union of reviewed components; do not retain abandoned adapters.
4. Run the combined proofs in the integration checkout with fresh staged
   inputs. Require complete result manifests, strict erasure and negative
   controls. Rerun frontend fixtures if the verifier or its patches changed.
   Run the runner tests, documentation checks and research-index check.
5. Stop the component's processes and confirm its leases are free. Preserve
   unique authored source and notes, verify the intended repository root and
   SDK state, then remove the worktree and merged branch. Delete generated run
   output; do not remove another process's live files or installed tool caches.

Production source remains unchanged in this round, so these proof branches do
not claim new runtime instruction or Wasm-size measurements.

## Earlier checkout cleanup

The inactive Tripwire receive checkout at commit
`49225d7fb8ce62d08006c3a9694dbb81c8c87186` was already an ancestor of the factory
base above, with no unique commits or tracked edits. Its only untracked file
was a generated freeze receipt; seven ignored files contained no authored
source. A process audit found no active user. Its worktree and merged branch
were removed; the authored source and report remain in factory history. The
SDK repository also contained a stale worktree registration for that deleted
checkout. After checking the SDK root and the missing target, a dry-run-listed
prune removed that registration only.


## Completed batch

All four workstreams were independently reviewed, committed and merged. The
SDK remains `757bf506bb84c6487d6b367d56bb7f7bed96aea3`.

| Component | Preserved source | Result |
| --- | --- | --- |
| Lookup | `d04ad4b5` | Nearest inclusive boundary and exact containing allocation, including adjacent same-owner runs |
| Initialization | `181c9c3c`, `1e73d045` | Unique physical resource interface, complete formatting/Control invariants and precise errors |
| Equality/release | `acb9c08b`, `cd4d3ae2`, `3f4e8458` | Fresh Kani-gated comparison imports; exact release acceptance iff and preservation |
| Validation | `4daa7e1d`, `cc7c3a3b`, `c399dc35` | Arbitrary saved-image validation iff complete invariants, with checked prefix and reachability helpers |

The final fresh integration run at factory
`3055228a61f24a93713692ddbf7b514c91df0c51` passed **101 proof files,
362 reported goals and 1,485 discharged solver leaves**, covering twenty actual
Pool methods. Complete report membership and every proof tree were checked;
strict production-body erasure and both standard negative controls passed.
The Run and Option model-mapping controls also rejected exactly their designated
faults; each consumer freshly qualified all three Kani equality harnesses and
their count-dropping negative control.
This final run needed no selective solver retry. Component notes separately
record the unchanged-VC retries used during development; successful solver
leaf counts vary with proof decomposition and are not a coverage metric.
The lifecycle lemma additionally proves that initialized images meet the
validator's saved-format contract, without a new assumption.

All 86 verification-runner regression tests pass. The final tool pin passes
20 logical frontend proof files and 14 designated rejections, five further for
translation/lifetime/pattern fixtures, and ten positive closure erasures with
eleven designated rejections. Independent review corrected captured-read timing,
lossy pattern handling and HIR ownership in the draft closure feature; the
runtime allocator source did not require a fix. For-loop changes preserve the
compiler's runtime structure instead of relaxing erasure equality. Source,
toolchain and model/target correspondence checks remain mandatory.

The four worktrees and their merged branches were removed only after checking
root identity, preserved commits/source, SDK state, inactive processes and
released leases. Identical tool mirrors and superseded private drafts were
accounted for. Generated run output was removed after these summaries; shared
verifier/compiler installations and their reusable build caches remain available.
No push, deployment or SDK implementation change was made. Claim/recovery,
physical provisioning/implementations and Wasm/IC execution remain outside this
batch; see [page authority](../../../verification/docs/page-authority.md) and the component notes.


## Second batch

The next continuation starts from factory
`ae1719f7` and SDK `757bf506bb84c6487d6b367d56bb7f7bed96aea3`.
Four isolated worktrees under ignored `playground/verification-20261104-02/`
own independent source checkouts, dependency homes, targets and solver caches.
Installed tools are shared read-only. The integration owner resolves common
registrations and rechecks the merged result.

| Component | Main target |
| --- | --- |
| Claim | Actual allocation search, absolute alignment, successful run invariants and exact growth/failure/zeroing effects |
| Recovery/accounting | Validation before mutation, Runtime-only reclamation, exact surviving runs and owner population |
| Allocation engine | Actual buddy bitmap transitions and split/coalesce/slot/bin contracts, with explicit source correspondence |
| Platform | Actual provider arithmetic, memory32/memory64 limits and precisely stated IC primitive assumptions |

A confirmed contract defect was reproduced before changing the SDK: `Backing`
left exact growth and failure atomicity implicit, while `claim` saves the
requested end rather than re-reading physical size. A permitted custom provider
that grew from one to three pages for a two-page request returned a run but left
saved count two, causing validation to reject. A provider that grew to three
pages and returned false left saved count one, also causing validation to reject.
The current Wasm and Vec providers already implement exact, failure-atomic
growth. The selected fix is to state those unsafe implementation obligations
explicitly and qualify their actual wrappers, preserving executable algorithms.
These reproductions do not establish a failure in the built-in providers.

The user authorized fixing confirmed bugs and reporting them. Runtime changes
still require appropriate correctness and performance qualification. Component
proofs must retain their actual source identities through any coordinated SDK
pin update; earlier results are not fresh qualification of changed source.
No generated run output is committed and no push is authorized.

The contract clarification is SDK commit
`ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209`, now selected by the factory.
Five assertions extend the existing native failure-preservation test; all ten
page-pool tests pass on the production compiler. The executable pre-test prefix
is identical after removing full-line comments (normalized SHA-256
`eb76cef56aa62df9ee90e37aa71c23296a920faffbcca03ae9832eed58b28d78`).
This change adds no production instruction or layout change. New component
qualification must use this SDK identity; earlier batch results above retain
their original identity. These commits remain local; no upload is authorized.

A second, concrete provider-construction bug was reproduced and fixed in SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, now selected by the factory. See the
[native image report](../../../verification/docs/workstreams/native-image.md): partial-page images were
accepted for retained initialization and could expose a preserved tail byte in
a new Store allocation. The repair rejects them before mutation. All 44
platform tests pass; the normal Wasm provider and allocation engine sources are
unchanged. Component results at the previous SDK identity retain that identity;
the final merged qualification must use this pin.

A final independent primitive review found a proof-admission gap: the pinned
control-page growth frame needed `page_count >= 1`, rather than only ownership
of a capacity buffer. Growth from count zero may zero its newly exposed control
page. The interface now states the intended exposed-page precondition explicitly;
empty-memory permission provisioning remains open and no runtime API changed.
The first integration attempt was stopped before completion to make this change
and is not counted as a qualified run. Only that owned verifier process group
was stopped, after checking its leader, descendants and dedicated group identity.
The final integration starts from the corrected interface.


## Second-batch integration

All four components are merged, preserving their commits:

| Component | Preserved commits | Qualified scope |
| --- | --- | --- |
| Claim | `ca94b975` | Actual allocation with exact metadata frames, alignment/growth effects and checked clients |
| Recovery/accounting | `7bcdc965`, `ecbd531f` | Actual validated reclamation, view transfers and exact per-page owner cardinality |
| Engine | `7d738d7d`, `4bdbfc51`, `9bd68222` | Four buddy and three local bin contracts; separately labeled unqualified span research |
| Platform | `037e6e53`, `275e5775` | Actual wrapper arithmetic under explicit Wasm primitive semantics, Run geometry and real wasm32 compilation |

The corrected fresh integration at factory `fc2548d6` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4` passes **148 complete proof files,
519 reported goals and 2,061 discharged solver leaves**, covering 25 actual
Pool methods. All registered reports and every imported goal were checked,
with strict original-body erasure and fresh seven-suite primitive/comparison
qualification. No selective solver retry or enlarged budget was needed.
The exposed-page admission correction is part of these exact inputs.

The three standard controls reject the altered owner query, altered allocation
count and false semantic postcondition. Frontend qualification at the unchanged
immutable `vh7k7r6hq1mxnba9hi589ajg1ciliw3c-creusot-wrapped` pin passes 22 logical
files and 17 designated rejections, five further translation fixtures, and the
separate ten positive / eleven negative closure-erasure cases. These do not
formally verify the verifier. All 96 merged tool-unit checks pass.

The engine source files are byte-identical across SDK `ff9fdbd3` and `409a7176`;
its earlier component qualifications retain their recorded SDK identity.
At the final SDK, the platform's eight positive harnesses / 28 covers, designated
negative and actual wasm32 compilation pass. The actual platform crate's 44 unit
tests pass on the pinned production compiler. No matched instruction or Wasm-size
measurement is claimed for the VecMemory initialization repair.

All four worktrees and their merged branches were removed after verifying
intended roots, preserved commits/source, clean SDK checkouts, no process
references and free leases. Authored failed span research is preserved separately;
solver timeouts are not successful proofs. The two accidental default Kani tool
installations were audited and removed without touching shared settings or the
SDK compiler. Safe tool help now runs through the isolated runner.

The maintained [page-authority scope](../../../verification/docs/page-authority.md) states the remaining
physical provisioning/relocation/payload, target semantics, full engine history,
caller liveness and search-completeness boundaries. No proof source enters
production Wasm. All changes remain local; no push or deployment was performed.

The final four cross-verifier model controls also rejected exactly the staged
Run, Option, bit-cardinality and ceil mappings. Together with the standard three,
all **seven** negative controls pass on the corrected combined source. Every
consumer refreshed its seven Kani suites; these are expected assertion/proof
failures, not accepted compilation errors or timeouts. The authored unsafe-growth
counterexamples were also rerun on the pinned production compiler and retain
their two intended Corrupt outcomes for deliberately unsupported providers.

After those summaries, 94 owned run-output/draft entries were removed following
process-reference and lease checks; installed verifier/compiler distributions
and reusable dependency caches were retained. The final native platform rerun
at SDK `409a7176` again passed all 44 unit tests with source hashes checked before
and after compilation/execution. Documentation checks pass with 1,254 local
links across 194 Markdown files, and research indexes are current.

## Third batch: foundation producers

The fresh [foundation review](../../../verification/docs/foundation.md) begins from factory
`5e04d6c3d868a88caa2e8e1172d24be8680fc5e8` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Its initial dependency map was
committed as factory `9386ed0117ed78188d05cfd4ce760c320bbe66d9` before branching.
Four worktrees under ignored `playground/verification-20261104-03/` have private
SDK checkouts at that pin, source mirrors, dependency homes, targets and solver
configuration/output. They reuse the existing immutable tools read-only and
do not run setup/update/install commands. Root plus four agents is the entire
active team; no nested agents are started.

| Worktree | Contract producer | Deliberately separate boundary |
| --- | --- | --- |
| `physical` | Actual unaligned word primitives, byte interpretation and exact range frames | Owned initialized window is not a proof of provider construction, global aliasing or growth permission transport |
| `buddy` | Actual span transitions and pointwise free-cell effects | Local effects are not yet an arbitrary-history allocator invariant |
| `slab` | Actual partial-list effects and existing-slab slot allocation | Span admission, payload initialization and exact live-release authority must still be established |
| `stable` | Actual full-domain capacity/growth arithmetic and stable adapter count semantics | An unchanged cache on a changed lease is not physical rollback; exclusive lease and IC primitives remain explicit |

Each stream qualifies a small source-linked checkpoint before expanding. Failed
or timed-out experiments remain unqualified and are summarized separately.
The integration owner reviews compatibility between exported contracts and
their consumers, checks negative controls and reruns the merged producers.
No runtime implementation edit or performance claim is planned for these
proof-only contracts. Confirmed SDK bugs still require a coordinated repair and
the usual qualification before the source pin changes.

## Third-batch integration

All four workstreams were reviewed and merged. The complete fresh integration
ran at factory `12a456de11866ae9e3e22f3ba2d7274394bedb83`, with unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Only documentation changed after
that qualification; production source, proof bodies and runner inputs retain
those checked identities.

| Component | Preserved commits | Qualified checkpoint |
| --- | --- | --- |
| [Physical bytes](../../../verification/docs/workstreams/physical.md) | `ebf07b609` | Four selected-body/native-window harnesses, 11 covers, exact endian negative; real provider permissions remain open |
| [Buddy](../../../verification/docs/workstreams/buddy.md) | `5e6c3779`, `d5ff8b78` | Two arbitrary-header split/selection checks, complete exhausted-provider branch, one seven-level coalescing witness; eight covers and two exact negatives |
| [Slabs](../../../verification/docs/workstreams/slab.md) | `a89e7cc1`, `1b13a470` | Six list checks for both supported policies/all classes, two ordinary-Heap class-zero slot checks; 28 covers and two exact negatives |
| [Stable capacity](../../../verification/docs/workstreams/stable.md) | `9038a2c2` | Full-domain constructor/growth and actual adapter count checks: four harnesses, 11 covers, two exact negatives |

The new qualified inventory totals **20 positive harnesses, 58 satisfied covers
and seven designated negative controls**. Every report is complete, every input
and staged-source gate passes, and every negative has exactly its intended
assertion failure. These are different scoped source assertions, fragments and
fixtures, not twenty newly proved complete allocator methods. Their native64
model, caller premises and physical/target limits are preserved in each note.
No selective retry or increased solver budget was needed in the integration.

The existing seven comparison/arithmetic Kani suites also pass freshly: equality,
its negative, Option equality, count-ones and its negative, ceil32 and its
negative. This checks that the common runner changes preserve those producers;
it is not a fresh run of all 148 earlier Creusot reports. The unchanged page-pool
contracts retain their previously recorded source qualification.

Independent review found one harness-scope defect: the exhausted-provider check
queried only the requested bin order while its prose claimed arbitrary slots.
The repaired check uses an independently quantified order and reaches a
noncoincident request/query cover. A slab fixture was also broadened from
second-node removal to preservation of an arbitrary opaque prefix head. Neither
change identified a production allocator defect.

The new stable contract experiment exposed a separate verifier qualification
gap, reproduced in the old span-contract demo. Internal clause-depth calls emit
missing-argument/nondeterministic-value warnings. Both green experimental
reports remain **unqualified for modular contract reuse**; the common runner
now prints `EXPERIMENTAL_UNQUALIFIED` for that demo. The integration confirms
that label and warning. No such backend argument warning appears in any of the
other 22 fresh runs. Direct assertion checks and the comparison/oracle bridge
do not use the affected experimental dispatch path; see [composition](../../../verification/docs/composition.md).

General coalescing, successful full-page acquisition and wider/Hinted slot
attempts hit their documented solver limits. They are not counted as proofs or
bugs. Useful research fixtures and concise failure notes remain; a larger
timeout is not a substitute for a resource invariant. No whole provider,
allocator-history, payload-ownership or Wasm/IC theorem is exported by this batch.

All **123 verification-runner unit tests** pass. Documentation and research
indexes pass. The [foundation map](../../../verification/docs/foundation.md) records the next producer and
consumer obligations through both memory branches, Store, upgrades, Ashroot,
Wire and execution. Production SDK source is unchanged, so no new instruction,
latency, memory or Wasm-size measurement is claimed and no proof code enters
the product build.

All four worktrees and merged branches were removed after intended-root,
ancestry, clean factory/SDK, process-reference and free-lease checks. Authored
source and findings are preserved; shared tool/compiler installations and useful
dependency caches remain. Generated integration output is removed after this
summary; no raw reports, receipts, staged SDK source or binaries are committed.

## Fourth batch: ownership producers and independent reviews

Started 4 November and continued 5 November 2026 from factory
`a4548fc13f84ffecc8c75446d3dd89b211802659`, with SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4` unchanged. Four isolated worktrees
under ignored `playground/verification-20261104-04/` separate two proof producers
from two independent reviews. Root plus four active workers, including the
external Claude process, is the concurrency ceiling; no nested agents run.

| Workstream | Scope |
| --- | --- |
| Provider | Derive native byte permissions from an actual exclusive Vec borrow; split root, provider control and payload, and connect actual page observations |
| Buddy | Check actual coalescing iterations and final insertion, then prove a general partition transition model with explicit source-refinement premises |
| Astra | `gpt-6-astra`, maximum reasoning effort; independent source, trust-boundary and report-gate audit |
| Claude | Explicit CLI model `claude-fable-5-1`, maximum effort; independent read-only review with Read/Glob/Grep only, no subagents or mutation tools |

The [Astra review](../reviews/astra-foundation-20261104.md), committed as
`36379f76`, identifies report-obligation inventory gaps, the full-control-page
permission's unresolved composition with live Store-root loans, and a Kani
installed-tool provenance gap. Its solver-free diagnostic reproduces acceptance
of omitted report obligations; it does not demonstrate that earlier complete
recorded proofs were false. Astra continues with source/task-derived report
inventory repairs; provider work incorporates the root/control split requirement.
Claude's review is tracked independently before recommendations are reconciled.

The first buddy source-step checkpoint is preserved as `6bb14421`. A mathematical
history theorem remains separate from proving whole production acquire/release,
page ownership, pointer validity or global bin membership. Native Vec byte
admission likewise must not be called a completed typed-word/Wasm constructor.

One tool-preparation defect was caught during the Verus model probe: an absent
1.99.1 pin in the shared proof Rustup home led to an implicit installation. The
probe emitted a missing-toolchain warning and was not accepted as qualified.
Each worktree now has a real private Rustup home with references to both existing
required toolchains. The newly created duplicate was removed after process/map
and ownership checks; the original compiler and shared settings were retained.
Its Nix loader patch differs from the original installation, so binary identity
was not inferred from equal version strings. Fresh baseline Verus checks pass
after returning to the original compiler. Root commit `addab171` adds a
pre-launch private-home/present-pin guard; only explicit owner setup can provision.

## Fourth-batch integration

The requested independent reviews ran as **Claude Fable 5.1 at max effort**
(the returned model identity was `claude-fable-5-1`) and **Astra at max reasoning
effort**. Both reviewed factory `a4548fc1` and SDK `409a7176` independently.
Their authored [Claude](../reviews/claude-foundation-20261105.md) and
[Astra](../reviews/astra-foundation-20261104.md) reports are retained. They did not
find a production allocator bug by inspection; source review is not solver
qualification. Root kept the real native byte-admission work rather than treating
a proposed trusted Wasm constructor as a verified ownership producer.

| Merged work | Preserved source | What it establishes |
| --- | --- | --- |
| [Native byte admission](../../../verification/docs/workstreams/provider-resource.md) | `5e729abc`, `9f16ab5f` | Actual VecBacking page observation with strict erasure; proof-side root/control/payload byte loans, root-preserving control mutation and final Vec rejoin |
| [Buddy induction](../../../verification/docs/workstreams/buddy-induction.md) | `6bb14421`, `70381c59`, `9b0578a3` | Four actual source/constant checks and a separate 17-obligation logical partition/history model; full production-loop/resource refinement remains open |
| [Source/task inventories](../../../verification/docs/report-inventory.md) | `cb0ce21c`, `c8fa52b4`, `a6593e15`, `98106388` | Kani requires source-bound assertions/covers and reachability; Creusot checks exact fresh generated goal sets including imports |
| [Tool content](../../../verification/docs/workstreams/kani-provenance.md) | `8a59bdc7`, `3b035cff` | Authenticated Kani release/model tree, pinned native Rust/launchers, before/after content rechecks and comparison-consumer binding |
| Frontend callers | `c1597854`, `f9103dc9` | Updated all logical fixture report callers to the fresh inventory API; closure fixtures retain their translation-only claim |

The complete integration source snapshot is factory
`7e4b318af15c9f90ed882edbd4f05a2f484ffe43` with SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Subsequent changes are documentation.
The full page-pool proof passed **148 reports, 519 independently enumerated goals
and 2,064 discharged leaves** with strict erasure and tool-content admission.
The native byte producer separately passed **seven reports, 32 generated goals
and 32 discharged leaves**. Its changed-body erasure control, false-root-frame
control and live-loan growth rejection each produced only its designated result.
This does not construct the existing typed-word `PhysicalState` or establish a
Wasm/world capability.

The refreshed native Kani matrix passed **43 positive harnesses, all 127 required
covers and 11 exact negative controls**. Every required authored semantic
assertion is present and successful, subject only to five explicit reviewed
specialization exclusions; generated safety checks retain their original strict
status checks. The separate buddy model passed **17 obligations** and its exact
reserved-alias negative. Those model theorems are conditional on footprint and
embedding premises; no source theorem is silently imported across verifiers.

The source manifests fix reviewed helper membership and clause identity; they
are not a verified Rust call graph. The fresh Coma inventory trusts the pinned
Why3/Coma VC generator and printer mapping. Kani admission authenticates all
120 archive-owned files, 85 selected native Rust inputs and two launchers,
without timestamps as evidence. Native/tool bootstrap trust and external host
libraries remain explicit. Proof machinery adds no runtime state or checks.

The full positive page-pool job's automatic control phase initially refused a
busy Kani lease held by the concurrent native matrix. No result from that refused
control attempt was accepted. The completed positive proof was retained; only
the remaining control commands were sequenced after the matrix, preserving the
one-owner rule and original proof budgets.

All three standard page-pool controls and all four comparison/count/rounding
model controls rejected exactly their intended fault, each with fresh seven-suite
Kani qualification. The last rounding control's retained report was rechecked
against its independently printed goal inventory, source/staged hashes, compiler
identities and producer ticket after the streaming terminal session ended.
The option/count/rounding controls recorded factory `fd9264f8`, whose only change
after the complete integration snapshot is the frontend qualification note.
No proof or runner input changed between those identities.

The combined runner suite passes all **169 tests**, including content-tampering,
source-obligation, imported-goal, and caller-regression controls. The reusable
omission diagnostic rejects both incomplete reports. The component frontend
qualification at `c1597854` passed 22 logical proof files and 17 designated
rejections, plus five translation-only functions; the separate closure fixture
passed ten strict erasures and eleven designated rejections. These component
observations retain that source identity, rather than being reported as a new
full frontend run in the combined checkout.

The principal remaining producers are: split/refine typed-word permissions for
root/control independence and real Wasm admission; export exact zero-request and
Store-initialization guarantees from `claim`; connect actual allocator control
flow, live counts, bins and provider effects to the checked partition model.
The reviewers' wasm32 high-word example remains a source-derived target
acceptance divergence, not an executed target repair. No SDK/runtime change or
new instruction/Wasm-size measurement is claimed by this batch.

The four initial worktrees and the later Kani-authentication worktree are removed,
with their commits merged here. Intended roots, SDK pins, ancestry, clean tracked
state, process references and free leases were checked before removal. All 101
owned generated run directories were deleted after preserving these findings;
installed verifier/compiler distributions and reusable dependency caches remain.
No raw reports, translations, receipts, copied SDK trees or binaries are committed.
Documentation links, research indexes and whitespace checks pass. No push or
deployment was made.

## Fifth batch: usable resources, initialization and allocator refinement

Starts 5 November 2026 from committed factory `d8227cc7` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Three isolated worktrees under ignored
`playground/verification-20261105-05/` address the three principal review gaps:

| Workstream | Required handoff |
| --- | --- |
| Physical resources | Construct and transport usable split typed permissions; preserve a live root loan and distinguish real native/Wasm admission from an assumed constructor |
| Store initialization | Export actual claim zero-request/growth cleanliness and initialized-payload guarantees, with physical byte semantics and trusted leaves stated separately |
| Allocator refinement | Relate actual acquire/release control flow, packed words, live counters and bin membership to the checked partition model |

Each worker owns proof code, reproducible runners and a concise component note.
No shared verifier/compiler installation is mutated or provisioned. Private
Rustup homes reference existing compiler distributions; source clones, mutable
Cargo homes, targets, solver caches and leases remain worktree-local. The root
owner resolves shared interfaces and qualifies the merged result before asking
Astra and Claude Fable 5.1, both at maximum effort, to independently review the
complete bottom-layer verification again. Their review baseline must be the
merged code, and their findings must distinguish checked producers from still
conditional ownership/target assumptions. No raw evidence is committed.

The user expanded this batch to smaller gaps as well. A fourth active worker
handles Kani diagnostic/status consistency and Verus function-report omissions.
Prepared `targets` and `stable-io` worktrees queue source-known configuration,
target-width acceptance, and stable read/write/import contracts as slots become
free. Root plus four workers remains the ceiling; no nested agents are launched.
Final independent reviews follow the complete merged batch, including these
smaller repairs. Tool frontend extensions, if needed for real source syntax,
must retain strict erasure and receive their own positive/negative fixtures;
only the integration owner builds/distributes a new immutable verifier pin.

### Smaller workstreams merged during batch five

These lanes were run in separate worktrees as slots became available. Their
commits are merged before the three larger handoffs finish; the final independent
reviews must include them, rather than reviewing only the principal producers.

| Component | Preserved commits | Qualified scope |
| --- | --- | --- |
| [Report and diagnostic gates](../../../verification/docs/workstreams/gate-hygiene.md) | `6f646ada`, `21fc8d08` | Required, hash-bound Kani logs; reject known backend argument warnings; require every local Verus theorem identity |
| [Target/configuration](../../../verification/docs/workstreams/targets-config.md) | `6ed57bdf`, `24e11bc6` | Native64/wasm32/wasm64 built-in configuration compilation, seven malformed configuration controls, three native proofs/eight covers, and the actual native/PocketIC high-word header comparison |
| [Stable byte access](../../../verification/docs/workstreams/stable-bytes.md) | `443c0e75`, `e3fa2915` | Six native harnesses/fourteen covers and the exact neighbor negative; full scalar bounds with explicitly bounded byte-effect windows |
| [Global bins/accounting](../../../verification/docs/workstreams/global-bins.md) | `296e73b7`, `7deed743`, `3ac21257`, `398c672f` | Both actual heap policies: nine native harnesses/twenty-eight covers, three exact native negatives, and twenty-three separate model obligations with two model negatives |

The target comparison establishes an acceptance difference, not a safety bug or
a general Wasm refinement. The bin/history model retains explicit admission and
native/model correspondence premises. None of these proof-only additions changes
the SDK implementation or claims a new performance measurement. Finished lane
worktrees and owned generated output were removed after preserving their notes,
checking commits and SDK state, and auditing processes and leases.

A fresh integration-checkout run at `c492eb25` repeats the bin, stable-byte and
target checks and their designated negatives in the table. Built-in configurations
again compile for native64, wasm32 and wasm64 under both feature variants; all
seven malformed-config controls reject. Actual native64 and isolated PocketIC
wasm32 executions reproduce the documented header difference. All 210 merged
runner tests pass. This checkpoint precedes the larger resource/initialization
merge and is not a fresh full Pool proof or final independent review.

Two further read-only diagnostic worktrees at `a82aa209` investigated the large
initialization/claim clients without edits, solver launches or new assumptions.
They found that the required header/reference facts were present but buried in
expanded byte views; checked sequence staging simplified that composition.
The native client needed explicit installer-success facts and a checked
relative-payload/absolute-image reindexing lemma. Claim needed min/prefix-window
normalization and conservative cleanliness weakening. The proof owners added
and independently checked those small producers before refreshing the large
consumers. These diagnostic reviews are separate from the requested final
maximum-effort Astra and Claude reviews.


### Qualified core and final integration preparation

The source commits through `6f45aa71`, the authored claim note `c93b57e6`, and
resource trust note `851a2739` are merged, preserving all component history.
SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4` is unchanged. The actual claim
producer passes one complete report, 52 freshly inventoried main/imported goals
and 400 closed leaves under the original five-second/depth-six settings and all
seven fresh native producer suites. Its complete source inventory has 179 files
and 657 goals. This is a component result; final merged proof/control replay is
still pending.

The last composition failures were solver presentation issues. An unconditional
checked tuple-sequence extensional-reflexivity lemma closes one report/goal/leaf;
the actual claim combines it with the already proved exact ordered event trace.
An exact owner-bitmap cutpoint exposes the existing source effect. Earlier
failed candidates and bounded diagnostics remain recorded in the
[initialization note](../../../verification/docs/workstreams/initialization-handoff.md). No postcondition,
algorithm, trusted equality law or physical premise was weakened.

The relocated integration checkout passes fresh SDK Cargo metadata and native
platform library compilation using the existing pinned production compiler.
The first offline build lacked a cached workspace registry entry; copying the
existing registry into its private Cargo home resolved it without downloading
or installing tools. The first merged unit run exposed a test-fixture setup bug:
numeric bridge tests assumed the ignored runs parent already existed. Creating
that fixture's parents makes the tests work in a fresh checkout. This changes
only the tests, not producer admission.

Both obsolete read-only diagnostic worktrees were removed after source/SDK,
clean-state, preserved ancestry and process command/cwd/maps/fd audits. Their
source and findings remain in the merged history. Active proof inputs, shared
tools and reusable caches were retained. Final maximum-effort independent
reviews have not started; the merged source will be frozen after the remaining
preflight checks. No push, deployment or performance measurement is claimed.

The fresh merged runner suite now passes all **250 tests**. Documentation checks
pass 1,414 local links in 217 Markdown files; research indexes and whitespace
checks pass. Both completed core worktrees and their merged branches/output were
removed after checking intended roots, clean SDK/source, preserved ancestry,
free leases and no process references. Only the integration checkout remains
for the fresh combined replay and independent final reviews.


### First frozen fifth-batch replay and review findings

At factory `c018e9da12b7da3fd40e4851c5fb9c62e6ca8c40` and SDK `409a7176`,
the complete registered page-pool run closed **179 files, 657 independently
inventoried main/imported goals and 2,610 leaves** on the former immutable `ap3`
frontend. All five resource controls, five standard controls and the explicit
payload-bound model control passed. Remaining old-tool phases were not run:
after the active control completed, the verified owner scheduler was stopped
before starting another phase. No active prover was killed or result relabelled.
This is a historical checkpoint, not final repaired-tool qualification.

The independent whole-layer reviews used Astra at maximum reasoning effort and
the actual Claude CLI at maximum effort, whose returned modelUsage key was
`claude-fable-5-1`. Both reviewed that same frozen factory/SDK source read-only.
They independently identified eager builtin indexed reads; Astra also identified
nested bounds-check timing and an equality/count producer provenance gap.
Owner-run native controls and strict-erasure probes confirmed both frontend
unexpected acceptances. Current scalar-index allocator consumers were not shown
to malfunction. The generic indexing qualification is superseded pending repair.

The provenance defect was independently reproduced through real report/log
validators. Repair `3b4f9b04` seals metadata and every compiled source, reconstructs
exact suite inputs, and updates the numeric/bin/partition consumers. Its 261
Python tests pass; native producer/consumer replay remains pending. Further gate
work inventories original compiler-generated trait obligations outside the
registered proof subtree, removes unaudited Result equality from owning witnesses,
automates all model controls and constrains local Why3 budgets. No generated
trait obligation is silently counted as proved or made trusted.

The reviewers also clarified that a pointwise ghost-cell loop contract needs a
universal strengthening or uniformity theorem for one whole-partition call.
Generic BorrowedBacking primitive-law correspondence remains reviewed TCB;
checked implication wrappers and actual Wasm/world/growth authority remain next
proof producers. No SDK implementation changed. Independent repair reviews and
fresh qualification will use their own later source/tool identities.


### Repaired frontend, admission and component qualification

The source audits exposed three actual erasure-checker correspondence defects:
an indexed read copied the base before an effectful index, nested indexing
omitted intermediate bounds-check timing, and an immediate permission dereference
dropped an effectful callee expression. Owner-run strict-erasure controls
reproduced the first two on `ap3` and the third on `dcjp`. These were verifier
defects; no SDK implementation change or allocator counterexample resulted.
The repaired immutable frontend is `6jsb7a72jzazhdgzpil4sh0w75lk8a70`.
The production compiler and prover binaries retain their previous pins.

At `a9fc1fa8`, fresh Index qualification closes 11 reports, 13 goals and 13
leaves, with 17 erasure rejections and its exact wrong-result logical control.
Perm qualification closes 10 reports, 30 goals and 30 leaves, with 25 erasure
rejections and the designated E0499 same-permission loan rejection. Their ten
translation-only cases each retain that scope. The base frontend closes all 23
logical producers, including generated `Clone_Tag`, with 17 rejection controls;
closure qualification passes ten erasures and eleven controls and remains
translation-only. Explicit fixture compilation roles keep translation-only
modules out of logical populations without weakening whole-crate inventory.
The [index](../../../verification/docs/workstreams/index-frontend.md) and
[permission-place](../../../verification/docs/workstreams/perm-place-frontend.md) notes preserve failed
qualification attempts and the final restrictions.

At `6020b7b6`, real strict translation of `cloned` and `from-elem` mutations
rejects precisely the actual unchecked helper sets at the designated existing
ownership witness. No solver is used to accept these admission controls.
Twenty original-derived files containing twenty-five goals remain explicitly
**unproved**. The two owning witnesses now match Result variants directly.
An exact twelve-helper manifest admits the reviewed structural operations in
this pinned translation; it is not a generic trait call-graph theorem.
The effective configuration directory, before/after tool/configuration identity,
complete staging and imported goal populations are checked consistently.

At `2e40898c`, fresh Index and Perm runs also compile and execute all three
native witnesses with the production compiler and exact output sentinels.
Source, staged executable, compiler and output identities are rechecked through
translation and proof. Initial compiler resolution and the wider compiler/runtime
closure remain explicit trust. The native witnesses establish finite observations,
not permission ownership or general target/compiler correctness.

The [component replay](../../../verification/docs/workstreams/component-replay-batch5.md) records all 24
successful phases at frozen factory `6020b7b6`, unchanged SDK `409a7176`, and the
repaired tool. It includes fresh native producer/consumer handoffs, actual
coalescing-loop qualification of 14 reports/73 goals/187 leaves with all five
controls, separate global-bin and partition models, local slab, stable and
target checks. Separate native zero-body qualification passes three reports,
eleven goals and eleven leaves plus both controls. Actual Wasm32 execution and
Wasm64 compilation retain their earlier identities and were not repeated here.

The independent maximum-effort [Astra repair reviews](../reviews/astra-foundation-repairs-batch5-20261105.md)
found the permission-callee defect and subsequently reviewed the composed
frontend, gates, fixture roles and native automation. The actual
`claude-fable-5-1` CLI at maximum effort repeated the whole-bottom-layer source
review at `9a1ce49d` and a final narrow addendum at `69a53281`; its
[authored reports](../reviews/claude-foundation-repairs-batch5-20261105.md) retain
both identities and supplied-versus-observed limits. No further concrete defect
remained in those deltas. One stale helper name in the gate documentation is
corrected. Suggested generic call-free syntax checks were left as the explicit
finite consumer/trusted-helper obligation rather than adding a new parser.

The repaired-tool complete core attempt at `6020b7b6` independently inventories
179 admitted reports and 655 main/imported goals. All 178 other reports close,
including actual claim and the native owning clients; the initializer leaves
one of 362 main leaves open. Complete report membership, all 655 goal identities,
staging, tool/configuration and native-producer rechecks pass before the
nonzero proof result is refused. This attempt is **not qualified**. The open
leaf aggregates ten actual header writes before the free-table loop. Its page
frames and write effects are present; checked proof structuring and a fresh
complete positive/control replay remain required before core acceptance.


### Final initializer producer and source freeze

At `29d92b04`, the actual initializer now qualifies seven namespace reports,
43 independently printed main/imported goals and 412 closed leaves under the
existing five-second/1000-MB profile and depth six. The repair adds a checked
pure sequence lemma for the same ten header writes; the caller separately
proves the physical-word and frozen-page links. Strict body erasure, seven
fresh native producer suites and all source/staged/import/tool/configuration
rechecks pass. Runtime calls, existing contracts and trust declarations are
unchanged. The [handoff note](../../../verification/docs/workstreams/initialization-handoff.md) preserves
the preceding failed candidates and the cancelled invocation that exposed the
old misleading scope name. Explicit initializer/handoff/claim scopes now select
and validate their stated populations; default `all` retains the full proof
and all eleven common controls.

The complete source inventory at that frozen commit is freshly enumerated as
**180 admitted files and 657 main/imported goals**, alongside the unchanged
twenty original-derived files/twenty-five **unproved** goals. Both requested
independent maximum-effort reviewers inspected this final proof/scope delta.
Astra found no concrete issue, and the actual `claude-fable-5-1` CLI at maximum
effort returned the same conclusion with authenticated model usage and unchanged
factory/SDK checks. Their source conclusions remain separate from solver
acceptance. The complete positive and control replay is still pending here.

All **312** integrated verification-tool unit tests pass. Fresh source/body/import
and complete verifier/configuration checks pass, as do relocated SDK metadata
and native platform-library compilation under the pinned production compiler.
The SDK is unchanged; no new runtime/performance measurement is claimed.
Completed review and obsolete core checkouts are removed after preserved source
ancestry, clean factory/SDK status, free leases and zero process command/cwd/maps/fd
references. Authored reports and notes retain useful findings; installed immutable
tools and reusable caches remain.


### Final accepted fifth-batch qualification

The full positive at factory `29d92b044390500f385f6a8516052210d1f7217e`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, closes **180 reports, 657 freshly
inventoried main/imported goals and 2,613 leaves**. Strict source erasure,
seven fresh native producer suites and complete source/staged/import/tool/config
rechecks pass. The immutable frontend is `6jsb7a72jzazhdgzpil4sh0w75lk8a70`;
the five-second/1000-MB profile and depth six are unchanged. Twenty
original-derived files containing twenty-five goals remain separately
**unproved** and outside the admitted closed report count.

All twenty required core controls pass, retaining their actual identities:

| Controls | Factory and result |
| --- | --- |
| Four common erased-body changes, false owner-chunk result, payload-bound and dirty-handoff models, ceiling and Option models | Nine exact rejections at `29d92b04` |
| Count and Run equality models | Two paired exact rejections at `a7bcc7d6`, each with two reports/two goals, one closed existing ceiling-producer leaf and one designated open anchor |
| Root frame, receiver count, receiver erasure, overlapping/duplicate ownership and both derived-helper admission mutations | All seven resource controls at `29d92b04`; each logical control leaves only its designated failure and closes every other required goal |
| Native zero false byte frame and changed fill byte | Both exact controls at `29d92b04`; the positive independently closes three reports/eleven goals/eleven leaves |

The count and Run-model controls initially emitted only their intended null
anchor, with no closed leaf; the strict gate correctly refused them. Repair
`a7bcc7d6` adds the unchanged existing ceiling producer to those two invocations.
Exact two-report inventories, all imported/support goals closed, nonzero proved
leaves, one designated open leaf, exit code one and the exact root diagnostics
remain mandatory. No global validator, false mutation, proof source, budget or
trusted declaration was weakened. Fresh default translation there reproduces
all 32 staged hashes and the complete printed goal populations of the full
`29d92b04` positive. Both requested maximum-effort reviewers inspected this final
host-only delta; Astra and the authenticated actual `claude-fable-5-1` CLI found
no material new admission issue. Their authored addenda remain source reviews.

Final formatting commit `c9e82b9d` removes spaces on one blank proof-source
line and one extra EOF blank line, plus Markdown hard-break whitespace and stale
qualification wording. It is a new source identity. Fresh strict translation,
seven native producer suites and the complete inventory pass. Only
`src/resource_admission.rs` and `src/copy_fill.rs` differ in the 32-entry staged
map, solely by those whitespace changes. **All 200 complete printed Why3 theory
files have identical raw content hashes to the qualified `29d92b04` run**:
no path, label, formula or whitespace normalization was needed. This establishes
the complete logical-task correspondence, rather than comparing only counts or
goal names. The original full prover result is not relabelled as a new run.

All **322** integrated tool tests pass. Source/body/import and complete
verifier/configuration validation, relocated SDK metadata and native platform
library compilation pass. The diff check is against the actual main baseline
`eddae5f2`, covering committed changes as well as the worktree. The
[component replay](../../../verification/docs/workstreams/component-replay-batch5.md) retains its separate
24 successful phases at `6020b7b6`; frontend and native witnesses retain their
`a9fc1fa8`/`2e40898c` identities. Actual PocketIC Wasm32 and Wasm64 compilation
remain earlier historical results, not fresh claims of this replay.

Remaining work is actual built-in provider/world and growth authority,
concrete-law implication wrappers, live payload/typed-callback transport,
complete buddy acquire/release and span ownership, general slab/free-chain and
release composition, and one exclusive stable domain for Hylix/Minima. Search
completeness and the documented partial-correctness/termination limits remain.
No SDK implementation, runtime layout or cost changed, and no push is authorized.

All completed component, core and independent-review worktrees and their merged
branches are removed. Before each removal the owner verified exact factory/SDK
roots, clean source, preserved ancestry, free leases and zero process
command/cwd/executable/maps/fd references. Only main and the integration checkout
remain for the final handoff. Obsolete owned reports, translations, transcripts,
binaries and temporary orchestration output are removed after authored summaries
and reusable test/proof source are preserved. Immutable installed tools, the Kani
archive and reusable Cargo/tool caches remain. No generated evidence is committed.
