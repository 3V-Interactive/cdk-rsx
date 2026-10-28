# Integrated compatibility qualification: IC/source peer review

2026-10-28. Reviewer `/root/kernel_ic_review`. Read-only review of the working
integration on `compatibility-qualification-20261028`, based on SDK
`b0fb29b2b99a7ea7b86408a11d6d219c7a5d45da`; exact reviewed files are pinned below.
No Cargo/build, product tests, server operation, cache mutation or product edit
was performed by this reviewer. This receipt currently covers source and fixture
design. Actual target/LTO/KEEP result reconciliation is pending root receipts.

**Source verdict: no remaining correctness blocker found in the reviewed code.**
The scoped implementation follows the intended boundary: build-host exact
implementation resolution, unchanged runtime physical/owner/root checks, and
explicit old/new qualification. It is not a semantic-equivalence prover or a
migration engine. The first split producer/declaration frame deliberately starts
a new prototype baseline; pre-inventory artifacts are not retroactively qualified.

## Runtime and alias boundaries

The resolver performs one exact `(context, scope, raw)` lookup and returns the
raw identity on a miss. There are no wildcard or recursive hash-chain lookups.
Caller eligibility is determined from the canonical physical SDK source path;
an offsite application cannot obtain an SDK-leaf scope by pointing at SDK files.
Registry selection is tracked for build invalidation but its content/path is not
a raw implementation fingerprint input.

The macro hashes each SDK leaf with the **raw producer** and actual selected
source bytes, then resolves that exact leaf. A producer approval cannot silently
approve changed SDK leaf bytes. Application source policies and declaration
policies do not look up their completed hashes: only the producer ingredient can
be resolved; actual external bytes/normalized declaration tokens remain in the
frame. The same-width `u64`→`i64` negative matters because physical kind/width
alone does not protect that change. Store owner `include_str!`, custom sources,
dependencies, physical graphs, encoded widths and saved per-slot semantic checks
remain outside the alias mechanism.

Compiler/ABI raw hashing retains actual compiler/driver/LLVM/std inputs, selected
flags, ABI source and resolver code. It also includes the canonical tooling
fingerprint. Only that completed raw source-class contribution is resolved.
Physical traversal/recipe, raw target/format guards and runtime catalog decisions
are unchanged. Source-policy/parser/compiler identities are therefore still
qualified inputs; their exact bytes have moved to raw provenance and scoped
approvals rather than disappearing.

No code/static/vtable/Runtime pointer becomes newly admissible. Existing
NyxusData exclusions remain essential. Identical fields/offsets do not establish
initialized-prefix, deallocation origin, generation exhaustion, encoding,
ordering or Drop equivalence; each review must preserve those read/write rules.

## Canonical build and inventory

The builder clears inherited compatibility selection, constructs an exact
context/payload, passes it only to the target build, and tracks selection inputs.
It extracts inventory from the actual raw Wasm using the recorded Wasm tool,
checks stripped-debug preservation when applicable, then compares prepared Wasm
inventory. It rejects malformed, conflicting, wrong-context, wrong-target or
unexpected effective identities. Compiler and producer records are mandatory.
Missing/stale constants cannot be repaired merely by editing a sidecar manifest.
Source-before/after, content freshness, copied sources and completion markers
remain in place, with registry/tooling rechecks after the build.

The conservative tooling fingerprint binds resolved registry source/checksum,
features/dependency edges, complete local producer/ABI/startup package inputs
(including tests/docs/assets), local helper closure, builder/environment helper
and resolver implementation. The earlier name/version-only context and
Rust-files-only helper scan gaps were closed. Registry/approval data and known
outputs/caches remain detached so approving the tested payload does not alter
the raw fingerprint it approves. Physical path origins are portable labels;
actual compiler raw flags still preserve path-remap differences.

**Inventory is policy-input evidence, not a complete physical graph report.**
`*.policies.json` contains emitted raw/effective policy identities. It does not
export every actual field/node/tag or the full root catalog digest. Actual target
equality in this initial mechanism comes from successful real KEEP through the
unchanged current-catalog admission guard in a no-predecessor/no-conversion
fixture, together with actual layout/meaning rejection probes. Host native Wire
metadata or equal policy inventories cannot substitute for that target gate.

The expression/associated-constant `#[used]` metadata design is plausible and
source-reviewed. Unit token inspection alone does not prove release/LTO emission;
root's actual canonical target builds must demonstrate those records survive and
match the constant values used. This review does not claim those builds ran yet.

## Qualification and approval integrity

`plan` pins completed canonical old/raw-candidate bundles and proposes only exact
eligible leaf/producer/compiler aliases. Candidate rebuild must retain the
planned source closure plus the exact staged alias file, preserve raw/context
inputs, and emit the baseline effective identities. Target/package/features/
geometry and scope changes cannot be normalized away by this tool.

`run` uses explicit reviewed suite commands and pins scripts/helpers, selected
executables, frozen old/new source closures and the exact IC server. The IC
result requires every named boolean, six exact artifact roles and ordered
old→new→new-writes→old stage identities. Negative layout/meaning/trap artifacts
must retain qualified SDK policy inventory; the unqualified negative must retain
the raw candidate inventory. This prevents a missing alias/context from posing
as independent physical/owner rejection.

The initial partial-report vulnerability was fixed before this receipt:
`verify_qualification` now re-derives the complete suite gate set, argv/contracts/
roles, candidate/negative paths, frozen input set, exact source/alias mapping and
artifact roles. Removing a mandatory gate or input cannot turn partial evidence
into approval. It rehashes results/logs/artifacts, checks the suite server and
stage identities, and verifies source closure again. The final tests include
these missing-gate/input, wrong-server/stage, wrong-negative-inventory and runner
mutation cases; their reported passing status belongs to root/tool owner, not a
rerun by this reviewer.

`approve` requires per-scope unchanged read and write interpretations plus an
explicit common-class invariant, performs live revalidation before/under the
publication lock, and pins report/review bytes across copying. Immutable record
copies precede atomic approved-index activation; failed republication preserves
an existing index. A failed/interrupted run publishes no new active alias.

Normal registry loading is intentionally **portable attestation validation**.
It rehashes committed compact alias/approval/qualification/review records and
joins alias hashes, changed scopes, target/artifact pins and explicit review.
It does not reopen `/dev/shm` logs, old worktrees or temporary Wasm. Full live
revalidation remains `verify --qualification`/approval work. The default checked-in
registry is empty, so no compatibility waiver is enabled by this feature alone.

The trusted suite and maintainer review remain a trust boundary: argv plus an
all-true JSON document cannot prove meaningful IC execution against a dishonest
runner. Native gate meaning is reviewed explicitly; imported helper/host dependency
closure must be included by the suite author. The coordinator cannot discover
arbitrary script imports or infer semantic truth from exit zero. The product docs
correctly describe this as local release evidence rather than remote attestation.

## Actual old/new fixture source

The root-owned lifecycle runner uses the composed Minima+Hylix fixture with the
same public schema and real management KEEP. It seeds 256 values on old code in
an earlier committed update, checks independent Minima/Hylix/blob oracles, then
checks unknown/physical/meaning rejection with unchanged snapshot and full stable
bytes. It upgrades to the exact new code, checks retained values/stable bytes,
performs a new-code mutation changing slot/collection/payload state, and checks
update plus late-restore trap rollback.

It then upgrades back to the original old Wasm, reads the new-written state,
performs fresh **old-code** writes/allocations with another independent oracle,
and upgrades forward again. This addresses the key asymmetric-reader/writer gap;
same-old-state reopen alone would not suffice. The fixture root must retain no
`previous` conversion escape hatch, so a successful forward/reverse KEEP is the
actual target equality test rather than schema conversion.

The native helper validates its SDK source membership and source hashes, selects
the recorded compiler/adjacent Cargo with matching compiler facts, explicitly
uses the recorded host target, clears inherited alias selection and enables
content freshness. It no longer relies on ambient Cargo/default wasm64 target.
Actual native and target executions are root-owned and remain pending here.

## Scope and documentation follow-ups

A shared identity asserts one common invariant for every supported writer, not
only the immediately tested pair. Old→new→old tests support this claim; they do
not prove arbitrary semantic equivalence or transitivity across all historical
class members. Existing prior-class coverage and source review remain necessary.
Incompatible layout or meaning is not approved; a failed gate remains unqualified,
without automatic migration or fallback decoding.

Clarify in living documentation that ordinary builder `compatibility.status =
"approved"` means it consumed approved **scoped implementation identities**.
It does not mean every whole application binary produced afterward equals an
approved candidate's exact Wasm hash or automatically passed its application
release gates. The exact tested old/new artifacts remain in the qualification
receipt. Unchanged qualified components can be reused under the same exact
context; changing application business code still needs its own applicable
validation. A new eligible implementation/context needs its own qualification.
Do not promise a per-binary release gate that the ordinary builder does not enforce.

Requested living-document precision: explicitly distinguish policy inventories
from full physical graph reports, and explain the actual KEEP guard as target
proof. The source review otherwise found the compatibility/upgrades/kernel/
building/testing descriptions consistent with the implementation and its
prototype reset, no runtime alternate-digest list, no migrations and preserved
source/compiler provenance.

## IC ordering and rollback

No runtime lifecycle path was edited. The canonical startup must continue to
check fixed bootstrap/clean marker before reset, replay fresh statics, admit the
compiled catalog before retained allocator/module pointers open, and publish the
target digest only after successful root restoration/binding. Old-code teardown,
no retained-to-Runtime references, provider recovery and frame-finish traps remain
requirements; qualification is not permission to bypass them.

Local IC source facts remain those cited in `ic-safety.md`: KEEP substitutes old
memories after pre_upgrade into a fresh executable; failed upgrade restores the
clean old canister's executable/native/stable state, with logs/accounting caveats.
No local journal is added. Dirty source HEAD49a947 and frozen measured server6a9a
remain distinct identities. Runtime conclusions await the exact root receipts.

## Reviewed source hashes

| SDK path | SHA256 |
| --- | --- |
| `ver1/compatibility/resolve.rs` | `669b6233ba496448f4fbe817eef715eb4c4f5357f5f5a16037e8a58a4f46ab80` |
| `ver1/compatibility/approved.json` | `5c791ab2540290622789915aab0c9f597213e0a6f308e92343951852b7ac4c37` |
| `ver1/crates/cdk-rsx-source-policy/src/lib.rs` | `54a753c4f37d9665acf34b17a41b3ee26ac5845ac3a7b2a86306c8286b450594` |
| `ver1/crates/cdk-rsx-memory-abi/build.rs` | `d77fba12f3f1c80c259e48d8be91fe83431721308b355d138e8320da0dfc42ae` |
| `ver1/crates/cdk-rsx-wasm/src/compatibility_inventory.rs` | `c2fef8fa30d1158d43a72569cbd5e5cfc71fa58c7928c66b5aa331815a8b2bc7` |
| `ver1/tools/compatibility.py` | `6fe682698d2cccf165a5a914a5456008801d33468e185a059bd3828229f39313` |
| `ver1/tools/build-app.py` | `8f29e663509e096e8ed165ab25f30882b06719ea90ffac48408547a3e1cdb29e` |
| `ver1/tools/qualify-compat.py` | `cc01dde3d376f2a16db0e8ac508aba82d2becdfaae779f9d7157b1d658db8248` |
| `ver1/crates/cdk-rsx-wasm/tests/test_qualify_compat.py` | `f89fc66ee3b180b4352bb36cc885645ffb031251211acb020746dcdef93ee452` |
| `ver1/crates/cdk-rsx-wasm/tests/compatibility.rs` | `75c60163a05287a3d4703d3b6a28dc73afefa78aff3defe1e28b910793178262` |

Root-owned fixture sources:

| Harness path | SHA256 |
| --- | --- |
| `tests/pocketic/compatibility-lifecycle.mjs` | `4597f8a95957ebfdc407d1e838369a18a97334ea33735d992b1b5621afe76c21` |
| `tests/pocketic/compatibility-native.py` | `ac91cbf53ad414f80a2ee01c408edeb8dedb1f6f04829505ec871c4b9eeae596` |
