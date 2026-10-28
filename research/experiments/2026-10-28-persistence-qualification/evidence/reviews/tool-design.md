# Build-time compatibility qualification: smallest practical tool

Read-only design review, 2026-10-28. SDK inspected at
`/srv/shared/code/newstack/cdk-rsx`. No product edits, compilation, native tests,
Wasm builds, servers or qualification runs were performed. This is a proposed
protocol, not a compatibility approval.

## Recommendation

Add one SDK-owned Python coordinator, `ver1/tools/qualify-compat.py`, with three
commands: `plan`, `run`, `approve`. Extend the existing canonical builder and
Wasm tool to emit/validate exact policy inventories and consume an immutable
scoped alias payload. Keep approval evidence separate from that payload. Do not
add a runtime catalog allowlist, another migration mechanism, a generic plugin
system or a second Wasm parser.

An alias states interpretation equivalence, not merely a successful forward
upgrade. Equal persisted identities admit both directions and compose
transitively across all implementations sharing that identity. Consequently,
old→new KEEP alone cannot justify an asymmetric reader/writer change. Require
old→new→old after new writes as a normal gate, plus explicit review of the
equivalence class. A one-way extension belongs under a distinct contract;
physical/schema changes are outside this tool.

## Existing boundaries to reuse

- `cdk-rsx-source-policy/src/lib.rs`: `source_policy!` hashes normalized explicit
  production sources plus the macro's own production implementation and manifest.
  `declaration_policy!` also includes that recipe. Both currently emit only a
  `[u8; 32]` expression; there is no compiled policy inventory today.
- `cdk-rsx-memory-abi/build.rs`: `COMPILER_SOURCE_CLASS` includes rustc, driver,
  LLVM, complete rust-src, target/configuration/flags, and exact ABI/derive/profile
  recipe sources. It is not just a compiler version string.
- `memory-abi/src/catalog.rs`: the compiler/source class is folded separately
  from `Physical::digest()`, interpretation digests, owner semantics and explicit
  policies. Preserve that separation. `Physical::digest()` and its recipe/version
  must never be replaced by aliases.
- `cdk-rsx-macros/src/root.rs`: catalog equality is checked before retained
  pointers open; publication follows successful restoration. Leave this runtime
  decision unchanged. Root `previous` declarations are not a kernel waiver.
- `ver1/tools/build-app.py`: already freezes full locked metadata/source inputs,
  creates fresh native Wire metadata, checks matching feature sets, prepares the
  actual Wasm and publishes a completion marker last under destination locks.
- `cdk-rsx-wasm/src/lib.rs`: already parses with wasmparser, preserves ordinary
  raw custom sections through preparation and rejects duplicate reserved metadata.
  Extend its metadata inspection rather than scanning Wasm in Python.
- `wasm/src/origin.rs`: debug stripping must preserve every non-DWARF section.
  Policy inventory should receive the same raw/stripped/prepared preservation
  check. Existing `*.memory.json` describes platform geometry and startup guards;
  it is not a retained-object physical layout report.

## Identity model and registry

Use an explicit stable logical scope for each SDK interpretation recipe, e.g.
`cdk-rsx-engine-hylix/arena`. A scope is owned by an eligible SDK package/recipe,
not by a filename line number, absolute build path or author-supplied arbitrary
catalog hash. A reviewed SDK-owned scope table determines alias eligibility.
Application `declaration_policy`, memory-version files, owner `sources`, custom
application semantic dependencies and measured physical facts are ineligible.
Reject attempts to add them; do not silently ignore such rows.

Each applicable lookup is exact: `(kind, scope, qualification context, raw)`.
Kinds initially need only SDK implementation source, source-policy recipe, and
compiler/ABI qualification class. Context pins matching memory profile/target,
resolved features and interpretation-relevant configuration. An approval for
wasm64 must not authorize wasm32. Compiler raw hashes include exact binaries,
rust-src and configuration, including flags; a compiler-path/version name is not
the key. Approved recipe identity does not authorize a different macro/parser
implementation by name alone.

An immutable semantic payload can be as small as:

```json
{
  "format": "cdk-rsx-compat-aliases-v1",
  "entries": [
    {
      "kind": "sdk-source",
      "scope": "cdk-rsx-engine-hylix/arena",
      "context": "sha256 of exact target/features/semantic configuration",
      "raw": "new actual raw digest",
      "identity": "old actual effective identity"
    }
  ]
}
```

Unknown raw digests remain their own identities. No wildcard, version range,
prefix matching, implicit hash chain or transitive runtime lookup. Resolve a new
row directly to the baseline artifact's already effective identity, validate its
anchored provenance, and reject conflicting identities for the same key.
Canonical ordering and duplicate rejection keep the payload reproducible.

Separate the normalizer recipe from the declaration being normalized. A
qualified recipe identity may enter the declaration hash framing, but the exact
selected declaration tokens still enter it unchanged; never alias a complete
application declaration hash. This requires reviewing the normalization recipe
itself and negative tests that mutate declarations/semantics under an active
recipe alias. The current macro combines these inputs, so this split is actual
implementation work, not a configuration change.

Compiler-class aliases replace only the source-qualification component. Retain
all physical facts, structural labels, tag values, geometry/format guards and
owner semantics in the catalog exactly as measured. Changing traversal/order or
`RECIPE_VERSION` such that the physical digest changes must still reject. The
tool must not normalize that mismatch away to obtain a passing upgrade.

## Actual-artifact inventory

Emit versioned bounded records into a private Wasm custom section, e.g.
`icp:private cdk-rsx-policy-inputs`. Each record identifies kind/scope/context,
raw digest, effective identity, and source-policy recipe raw/effective identity
where relevant. Include compiler qualification records from the build script.
Keep paths/provenance in the manifest/source archive; logical scope, not an
absolute path, is the stable identity. Frame fields unambiguously, reject
conflicting duplicate records, and sort/deduplicate only after parsing.

The record must be emitted with the exact literal selected by the macro/build
script, in the same compilation, rather than recomputed from whichever checkout
the qualification tool happens to see. The builder extracts inventory from raw
and prepared artifacts with its recorded Wasm tool and emits a hashed
`*.policies.json` sidecar. It verifies correspondence with the staged alias
payload. A present JSON file without matching actual-Wasm metadata is not proof.

An expression macro needs a deliberately tested emission mechanism: a `#[used]`
section static inside an expression/associated const may be discarded or never
code-generated for unused/generic constants. Qualify real release/LTO, used and
unused macros, generics, shared helpers, stripped debug and both Wasm targets.
No proc-macro mutable global inventory files: expansion parallelism, incremental
reuse and dependencies make those an unreliable artifact census.

Inventory of all emitted recipes can conservatively include unused policies;
do not advertise it as the exact admitted carrier closure without a typed
root-closure link. Missing records for alias uses or inconsistent raw/identity
pairs must fail the build. Do not accept first/last duplicate record wins.

Current pre-inventory artifacts cannot produce this proof retroactively. Start
v1 with inventory-capable frozen baseline artifacts. If qualification must cover
an already frozen older artifact, require a separately reviewed bootstrap:
archive its exact sources/recipes/toolchain, obtain the old compiled values
without changing its interpretation inputs, retain the untouched deployed bytes,
and prove the actual old→new catalog transition. Do not attach invented metadata
to old Wasm and relabel it as emitted proof. A rebuilt baseline whose new
instrumentation changed the self-hashed recipe is not that original baseline.

## Minimal CLI and immutable reports

`plan --baseline OLD.manifest.json --candidate NEW.manifest.json --scope S
--output NEWDIR` verifies both raw-inventory builds, reports exact component
differences, and writes an immutable `plan.json` and proposed alias payload.
Repeated explicit scopes select reviewed implementation changes. It refuses
aliases for physical/owner semantic inputs and records the full source/compiler/
target receipts. Reported declaration/layout differences are blockers; absence
of such a report is not proof of target equality. The unchanged actual target
admission check during `run` still enforces physical equality. Do not treat
host reflection or `*.memory.json` geometry as that proof. Old artifact bytes
and candidate unaliased inventory remain separately labelled, even if later
staged effective identities match.

`run --plan PLAN --suite SUITE --output NEWDIR` uses frozen source/toolchain
roots and isolated leased build targets. The suite is one small versioned JSON
document with explicit native command argv arrays and typed lifecycle runner
argv/artifact-role bindings. Reuse canonical builders and existing host/session
helpers. No shell command strings, import-by-name plugins, discovery of arbitrary
test scripts or trusting exit zero alone. Pin runner bytes and require each
runner's known result/check schema and exact prepared artifact hashes.

Run builds the candidate with the proposed semantic payload in quarantine,
checks emitted raw/effective inventory, executes the native and actual IC gates,
and writes `qualification.json` plus immutable logs/receipts, including failures.
Do not put proposed aliases into the approved registry or create a release
completion marker during this phase. Final source/registry/runner hashes must
match the initial freeze. A changed source or fixture invalidates the run.

`approve --qualification REPORT --review REVIEW --registry REGISTRY` requires all
mandatory gates, exact artifact/source hashes and a structured explicit review
of interpretation invariants, reviewer identity and affected scope. The review
must not say only "tests passed": cover layout assumptions, initialization and
ownership, generation/reuse, ordering/encoding, stale capabilities, read/write
semantics, teardown/recovery and any compiler/standard-library assumptions that
changed. Missing/failed/unsupported target or gate means no approval.

Approval is a separate immutable envelope referencing the alias payload, plan,
artifacts, gate results and review by hash. Publish an approved index/marker last
under the builder's existing locking/staging discipline. Refuse different bytes
at frozen paths. An interrupted run, failed negative, missing review or stale
report cannot leave an active alias or stale successful marker.

Do not rebuild different "release" bytes after testing. Promote the exact
quarantined prepared artifacts with a detached approval receipt. The inventory
embeds raw/effective identities and the semantic payload hash, not approval
status or an evidence/report hash that only exists after execution. Existing
prepared bytes can then be verified as the bytes approved and tested.

## Avoid circular fingerprints

The semantic alias payload must not contain its own digest, prepared artifact
hash, qualification report or approval envelope. Those are detached provenance.
The build receipt hashes all of them in the appropriate later phase.

Do not hash registry contents, approval state, output paths or report identities
into source-policy recipe inputs, declarations or `COMPILER_SOURCE_CLASS`.
Otherwise approving the tested payload changes the very raw identity being
approved. The resolver implementation itself remains a source-qualified input;
changes to that implementation need qualification like any other recipe change.

Pass registry selection through explicitly tracked build inputs. Track both its
path/environment selection and file contents for cache invalidation, and record
them in the canonical source receipt, even though they are not raw semantic
hash inputs. In particular, do not put a proposal/report hash into
`CARGO_ENCODED_RUSTFLAGS`: the current compiler-class recipe hashes those flags.
Swapping registry files at old mtimes and reusing a warm Cargo target must alter
the actual compiled emitted identity or reject; a manifest claiming the new
registry while the artifact still contains the old selection must fail.

## Gates and meaningful negatives

At minimum for every approved matching target/profile and affected family:

1. Native SDK/focused tests and policy-freshness tests from frozen old/new roots,
   including recorded actual constants/inventories. Native layout checks are
   native evidence, not proof of a Wasm layout.
2. Install the original old prepared artifact; populate actual typed state in
   earlier committed calls, including ownership/free-list/generation/cache cases.
   Upgrade that canister to the exact proposed new artifact with real KEEP;
   compare every relevant value and carrier identity, then perform fresh writes
   and another KEEP. Never replace this with new→same-new qualification.
3. Change both native and stable state then trap; verify old state/bytes and fresh
   usability. Include a late admitted restore trap and old-code rollback.
4. Change an owner declaration/custom semantic contract and a concrete physical
   layout under the same active alias payload; both must reject before retained
   interpretation, leaving old values/code usable. Also reject wrong memory
   profile, incompatible saved codec and undeclared new raw implementation.
5. New→old after new allocations/writes, and an earliest-class-member test for
   accumulated aliases, consistent with the reviewed equivalence guarantee.

Existing Shop directory, composed Minima+Hylix, Hylix owner conversion and full
orchestration lifecycle fixtures can supply owner-specific suites; the SDK tool
does not own those application sources. Refactor their runners to accept an
explicit old and new artifact role before claiming old→new coverage. Current
same-artifact KEEP results cannot be relabelled as that transition.

Tool negatives should include: wrong scope/context, app declaration alias
attempt, duplicate/conflicting rows, unanchored identity, raw hash one-bit edit,
missing/truncated/tampered inventory, unrelated package copying a scope,
malformed section, unknown normalizer recipe, stale cache/registry swap, changed
runner/artifact/source after freeze, forged partial result, a failure after
staging, missing review and interrupted approval publication. An all-true JSON
file from an unpinned runner is not an attestation. Checksums establish integrity
and identity, not semantic truth or malicious-compiler resistance.

## Small implementation split

First implement exact alias payload parsing/resolution and emitted source
inventory, then builder inspection/provenance with no alias enabled by default.
Next add the one coordinator and a narrow source-compatible implementation
change suite; compiler qualification is a separately reviewed recipe kind with
the same protocol. Preserve target physical admission throughout. The initial
suite should demonstrate both a real compatible old→new transition and the
meaningful rejection cases before any broad SDK/compiler approval is published.
