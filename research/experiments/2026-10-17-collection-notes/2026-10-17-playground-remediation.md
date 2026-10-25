# Playground round 1 remediation

Status: implemented and accepted after native/static checks, fresh PocketIC
qualification and the focused performance preservation gate.

Baseline: `5077a883122b8e6cd2baac5c194d01a9e2fcbc00`.

Five independent app-authoring trials stopped at three distinct problems:
three agents could not find a complete standalone application build path; one
compiled a recursive opaque Folder contract and received E0391 cycles; one
found conflicting guidance on client-supplied RTree continuation bytes. Original
briefs, handoffs and the Folder reproduction remain in the ignored playground.
No complete application or runtime failure was claimed by those initial trials.

## Client-supplied continuations

The guide and World example disagreed about the trust boundary. Review found
that decoded frames already lose transient admission and independently check
allocation ownership/incarnation/extent when reached. Tree identity, revision,
query equality, rectangle filtering and per-call traversal limits remain required.
A supplied continuation is a position, never permission to access an index.

One actual gap was reproduced: up to 64 unrelated shallow frames could be decoded,
then grow past the cursor's encoding bound during traversal. Decoder validation
now requires strictly increasing frame depths. Valid DFS stacks have this property;
pop/restore/child pushes preserve it. Depths remain below 64, bounding future
stacks without a scan of the tree or an authentication registry.

The supported contract permits client-carried positions for independently
authorized queries. Forging positions may skip or repeat permitted results, but
must not authorize another resource, bypass filtering, cause unchecked reads or
escape result/node budgets. Documentation and tests distinguish these guarantees
from authenticity or guaranteed traversal completeness.

## Standalone application build

The example-only Candid selector and build loop are replaced by a shared
application build path. Its implementation resolves the user's manifest/package
and library target, builds descriptor code with matching features, generates Candid,
builds the canonical wasm64 profile, and prepares/checks the actual final module.
No handwritten interface or descriptor source is required from the app author.
The existing example workflow delegates to the same path.

A separate-workspace fixture intentionally has different package and library
names. Its feature changes alter the generated interface; V1/V2 also convert an
opaque stable counter child. Validation must cover real Candid/exports, preserved
state, new fields, repeated replacement and fresh V2 installation, as well as
compiler errors and safe output paths.

## Recursive owned module types

A finite runtime Folder tree can use a recursive Rust type. The old associated
schema/validation constants expanded that type indefinitely. The implementation
uses finite immutable type descriptors and build-time structural
hashing with ancestor backreferences. Descriptor addresses and Rust paths are
not persisted identities. Reference-depth analysis is separate: acyclic types
keep finite ranks; recursive types use the existing exact dynamic ownership
checks. This does not permit persistent ownership cycles or introduce tracing GC.

Qualification retains full object/canonical/collection representation and
revision sensitivity, eager invalid-contract rejection, module encapsulation,
shared aliases, subtree reclamation, moves and explicit composed upgrades.
Internal prototype contract identities changed; no compatibility reader or
migration for the superseded SDK representation is being added.

The original Knowledge Base reproduction now compiles unchanged. Static graph
traversal is bounded to 256 active descriptor edges and 16,384 visits, including
memo eligibility scans. These are upper bounds; compiler limits can reject a
program earlier. Concrete self/mutual recursion and generic containers around
concrete anchors are supported. Generic-only recursion without a concrete anchor
is not supported. Runtime ownership still forbids cycles and retains its existing
bounded checks for unranked reference graphs; no new graph traversal runs on
ordinary module access.

## Performance

The [matched performance gate](2026-10-17-playground-performance.md) passed:
1,092 cases, three trials, both storage placements, six collection families and
two sizes. Body and inner instructions, all 4,206 message positions and all
65,520 committed-memory comparisons match the published baseline exactly.
This is a focused preservation gate, not a repeat of the full 13-family suite.

Cursor deserialization adds at most 63 depth comparisons for its maximum
64-frame input. It adds no allocation, persistent read or normal traversal
check. The gate does not measure this serialized-cursor path or newly supported
recursive attachment scaling.

Separate warm-cache compile probes passed six cases, including self/mutual
recursion. A synthetic chain of 33 distinct authored types exceeded a 90-second
cap. That result concerns static type complexity, not a runtime Folder tree's
depth; it is recorded as an unresolved build-time scaling limitation.

## Evidence and acceptance

| Check | Result and evidence |
| --- | --- |
| Native/static integration | [1,285 successful Rust test executions](../../archive/artifacts/2026-10-17-playground-remediation/native/README.md), with three existing ignored doctests; 94 invalid codec programs rejected and seven valid controls compiled; 23 builder tests; Wasm authoring and SDK policy checks passed |
| Recursive fixture | [19 native tests](../../archive/artifacts/2026-10-17-playground-remediation/recursive-native/summary.json) cover V1/V2 behavior, shared lifetimes, rollback and structural contracts |
| External application build | [Separate-workspace, all-features build](../../archive/artifacts/2026-10-17-playground-remediation/standalone-external/report.json) passed, including literal app/output paths, unchanged sources, canonical profile and temporary-driver cleanup |
| Standalone and recursive canisters | [Four fresh Wasms](../../archive/artifacts/2026-10-17-playground-remediation/standalone/report.json) passed installation, changed-binary KEEP conversion, repeated/fresh V2, feature/interface checks, opaque recursive moves/sharing and late cycle-trap rollback |
| Existing applications | [Ten fresh Wasms](../../archive/artifacts/2026-10-17-playground-remediation/apps/verification.json) passed, including actual adversarial World cursors and async drain/upgrade checks |
| Store lifecycle | [Three fresh Wasms](../../archive/artifacts/2026-10-17-playground-remediation/lifecycle/summary.json) passed conversions, actual upgrade time slicing, late-failure rollback, mixed storage, cleanup and sparse addresses above 4 GiB |
| Collection lifecycle/conversion | [Twelve fresh Wasms, ten cases](../../archive/artifacts/2026-10-17-playground-remediation/new-collections/summary.json) passed retained/stable population, mutation, query discard, trap rollback, retry and KEEP/conversion checks |
| Performance | [Twelve benchmark Wasms](2026-10-17-playground-performance.md), 3,276 verified samples; all measured instruction and committed-memory comparisons unchanged |

The four correctness campaigns executed **29 fresh Wasms**. These are qualification
fixtures and existing examples, not five completed product applications. The
original playground handoffs remain intact; the original recursive reproduction
now compiles, and a follow-up onboarding review found the standalone command
discoverable. No application-specific domain behavior is inferred from these checks.

Native qualification corrected old compact-schema expectations, independently
recalculated a frozen wire header, restored meaningful derive-token assertions
and fixed test feature gating. Earlier attempts and exact adjustments are
preserved. The [final application delta](../../archive/artifacts/2026-10-17-playground-remediation/apps/final-test-only-source-delta.json)
and [standalone delta](../../archive/artifacts/2026-10-17-playground-remediation/standalone/final-test-only-source-delta.json)
prove post-measurement changes were test-only, including the derive's `cfg(test)`
section; runtime implementation bytes were not changed to obtain passing results.
The [final hygiene receipt](../../archive/artifacts/2026-10-17-playground-remediation/post-qualification-hygiene.json)
also records removal of one trailing blank line from the standalone fixture's
manifest, with identical parsed TOML, and a byte-preserving patch-file rename.

Remaining limits include the compile-time scaling case above, unmeasured recursive
attachment performance, and no failed recursive-conversion-specific fixture.
Generic actor conversion failure and complete retained Store/stable-image
rollback were exercised separately. External building also exposed a local Nix
`cc/collect2` limitation with spaces in `TMPDIR`; the successful proof used a
plain temporary path while retaining spaces in application and output paths.

[IC execution/security review](2026-10-17-playground-remediation-ic.md) records
platform-specific constraints and separates source observations from execution.
