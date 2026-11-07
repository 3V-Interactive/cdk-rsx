# Relationship deletion, batch 12

This lane checks two separate actual-source contracts: the planner's `SetNull`
arm preserves its metadata invariant, and a supplied sorted deletion plan drives
one complete grouped nullable-row prepare/commit suffix. It does not compose a
complete arbitrary-graph planner theorem with physical database ownership.
Factory baseline `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; product source is unchanged.
The prior [planner scope](planner-batch7.md) and
[scalar-index scope](ashroot-integrity-batch11.md) retain their separate limits.

## Planner metadata contract

`tools/relationship_delete.py` extracts the complete actual `DeleteRule::SetNull`
arm from `ashroot/src/planner.rs`. Only four free lexical bindings become fields
of `NullState`; reversing that substitution recovers the original bytes. The
checked shadow uses the exact actual `charge` body through a separately checked
helper. Strict compiler `#[erasure]` checks both executable bodies. Unchecked
targets appear only in the erased linkage, never as executable checked callees.

The initial state satisfies `affected = |visited union null_rows|`, every intent
names a nullable row, and counters fit their current limits. The current
`SetNull` target is outside `visited`, after the caller's successful liveness and
deleted-row checks. For arbitrary finite metadata cardinality, the checked arm:

- inserts each distinct `(table, key, index)` intent once; duplicate intents are
  idempotent;
- increments affected rows only for a first nullable identity, preserving the
  visited/nullable union count and wellformed intents;
- charges exactly two logical intent records and, only for a new nullable row,
  one row identity; checks representable arithmetic and row/byte bounds;
- characterizes success/refusal exactly, and preserves this arm's state on its
  own `Error::Limit` return.

The last frame condition is local to this arm. Whole-planner errors may retain
private partial bytes/frontier updates: actual charging can precede a later
reserve refusal. Database no-write preflight is a separate contract. Graph
observations and callback effects require their own laws.

Lower premises are the reviewed B9 standard-container finite-set/order and
`DeepModel` behavioral laws, lawful actual Eq/Ord correspondence, injective
models for `K`, `RowId<K>` and `Nullify<K>`, and a representable-size inequality.
Logical row identity includes both table and primary key. An explicitly checked
lemma discharges the three injectivity premises for `u8` and the source-field
models. A constructive actual-container caller then inserts two field intents
for one row in table 1 while table 0 has the same arbitrary primary byte. It
proves affected rows 2, nullable rows 1, intents 2 and exact logical bytes. That
caller still requires its representable-size inequality; native layout facts do
not discharge that formal premise.

The independent translation census distinguishes four checked programs and 35
raw goals from 47 original-derived programs with 82 explicitly unproved goals.
Unchecked clone/eq/cmp/partial_cmp/fmt helpers are forbidden in checked program
imports. This is not a verification of the Rust comparator implementations,
standard-tree internals, allocator, outer incoming callback or complete planner.
Unused foreign Store error payloads are inert type context, with no ABI claim.

## Grouped surviving-row contract

The source specialization selects the complete actual `Head::prepare_nulls`,
`erase`, `remove_null_old`, `apply_nulls` methods and nullable `Database::delete`
suffix, including preparation before `gate.begin`, all erasures, all old-index
removals, all new-index installation and normal `gate.finish`. It also selects
actual Cons/Nil nullable preview/clear folds, Foreign/SetNull behavior and Unique
prepare/batch-validate/remove-old/commit-new bodies. Every selected fragment is
hashed; each typed/static substitution has a positional inverse to original
bytes. The dynamic table dispatch is specialized to one concrete static table.

The finite lower seam has three primary rows and three indexes: two nullable
foreign references and one unique scalar projection. Scalar rows are Copy and
resource-free. Short actual RefCell borrows implement backend callback access.
Ordered row/index storage, affected membership and the temporary new-key owner
map obey explicit finite logical laws. Source deletion-set observations are
projected to a supplied unique sorted sequence; these are conditional backend,
set/map and author-hook laws, not a physical Store/std-tree refinement.

The successful case supplies one deleted row and a sorted complete two-index
intent group for one survivor. The pure validator rejects a partially cleared
row, and its partial unique projection would collide with the untouched third
row. Actual preparation previews both clears together, includes both deleted
and edited keys in the affected set, and permits reuse of the deleted row's
unique key. Eight read-only phase assertions establish complete grouping and
preparation before the existing native gate, then erase, then all remove-old,
then apply-new. Literal helper-call erasure recovers the source suffix. Observers
create no gate, delta, plan, memory permission or mutation authority.

The successful harness checks 18 authored assertions and one reachable cover,
including the untouched complete neighbor and arbitrary row payloads. Two
separate refusal cases check three assertions and one reachable cover each:

- a final unique key owned by an unaffected row is refused during preparation;
- two separately prepared survivors proposing the same previously free key are
  refused by global batch validation.

Both refusal scopes preserve complete primary/index state and return before
`gate.begin`. They do not require private planning-budget rollback. Successful
phase observers and mutation paths are not claimed reachable in those scopes.
No arbitrary number of rows/tables/indexes, owning row, index-backend physical
ownership or failure after commit begins is proved by these finite cases.

## Native comparison and controls

A separate pinned product build executes five complete actual public Nyxus
Database/planner tests with actual SDK Store cleanup. They cover simultaneous
clear/deleted-key reuse, unaffected-owner refusal, global new-key collision,
`SetNull` followed by later Cascade, and immediate Restrict on an already visited
identity. The Cascade test confirms final intents disappear while logical plan
work remains charged. Restrict is intentionally immediate, including visited
rows; no SQL final-state restriction interpretation is imposed. Native tests
exercise finite concrete cases and do not promote the formal lower seams to a
full physical database theorem.

Exact negative controls are a false unchanged-byte claim for a fresh field on an
already nullable row, a false constructive-client affected count, and a false
`nullified == 2` endpoint for two intents on one survivor. Each requires exactly
one designated logical/assertion failure with all other admitted obligations
passing. A changed SetNull executable body must fail the real strict compiler
erasure check. Two additional controls mutate the actual group loop or remove a
phase observer; canonical specialization admission must reject them. Those two
are source-admission controls, not compiler-erasure proofs.

The runner independently reconstructs full source/import populations, exact
staged bytes, scope, target, argv, cwd, complete deterministic child environment,
tool identities, actual integer exits and ordinary budgets. It checks physical
Cargo source/build/config populations, ancestor/private Cargo configuration
absence, and the sole provisioned SDK Rustup link. Generated Why3 memo caches
must be absent initially; exact closed-schema path populations, format pin and
all final hashes are sealed. Audit reads those caches without updating them.

Kani keeps default safety checks, global unwind 4 and a 90-second harness cap.
Why3 retains 5 seconds/depth 6; no proof cap was increased. The default coherent
run contains eleven artifacts: four Kani, four deductive, two source-admission
controls and one native five-case population. Reproduce using:

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/relationship_delete.py all
PYTHONPATH=verification/tools python3 -B -m unittest -q test_relationship_delete
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

## Qualified original cohort

The qualified producer is factory
`22bcb4c54521ea63e35e920cfab1c0dd5603baf1` with the unchanged SDK pin above.
It ran the default eleven-artifact command in the isolated relationship-delete
worktree with shell login `true` and actual outer exit `0`. Each original
receipt binds its own complete child environment, argv, cwd, tools, sources and
stage; all recorded process exits are integers. Original map
`verification/tmp/relationship-delete-final-map-22bcb4c54.json` has SHA-256
`cc721a1bbecd12642c4a23cc71413e4e41ef05a578926b26a64aff68bfb4a478`.

Self-admission and the independent root audit (session `99878`) pass all eleven
originals. The independent audit held the real lease and checked the complete
source union, clean factory/SDK identities, fresh raw Coma goal inventories,
closed version/memo cache populations, native inputs and authored Kani
obligations. Source, checkout, inputs, original seals and map were unchanged
afterward. This notes-only closure does not reinterpret those receipts as a
build from its later documentation commit.

- The deductive positive has actual translation/prover exits `0/0`: four checked
  files, 35 raw goals and 76 proved leaves. The separate 47 original-derived
  programs/82 goals remain unproved and excluded from checked imports.
- The semantic and client negatives have actual exits `0/1`, respectively 79
  and 95 proved leaves, each with exactly one designated open leaf. The real
  compiler erasure control has actual translation exit `1` specifically at
  `proof::null_step_checked`; no prover is invoked for that control.
- Kani positive grouped commit checks 18 authored assertions and one reachable
  cover; each refusal checks three assertions and one reachable cover, all with
  actual exit `0`. The count negative has actual exit `1`, exactly 18 passing
  assertions, one designated failing assertion and one reachable cover.
- Both canonical source-admission controls reject their exact mutations. The
  five exact native tests pass, with all ten recorded native processes exiting
  `0`. These finite native results retain their separate scope.
- All 32 focused admission tests pass; root independently replayed the tests at
  `9d9659098`. Documentation links, research-index and whitespace checks pass.

All eleven original completion seals are retained here; artifact names are
under the original `verification/tmp/` output root.

| Artifact | Completion SHA-256 |
| --- | --- |
| `relationship-delete-grouped-a314805f` | `65fd5f2c9e392c2df787a173aa551e89732ed5389ba0d7fe99359d66e40e066a` |
| `relationship-delete-native-c14c8680` | `8eace3d01ed0f93a7002702845e8b9d7f3dbc91f53e16a3cfe4849c7bcb92792` |
| `relationship-delete-group-body-b54dcd08` | `3eddf7c161cb9fad0af0d7e6517e8380b2366c674554712499ed48bb5130e8ca` |
| `relationship-delete-phase-erasure-30aba19e` | `85d7e88754995052dc4092a97810de9f5f318dd816ff2e3daea400ca1e5b9008` |
| `relationship-delete-nullable-positive-f13a0bf8` | `873e5dfc4968b2b6c8759613c8ba52887d533bc9a7b23f89d64eee16cabccb69` |
| `relationship-delete-nullable-semantic-64a66a45` | `9dc7e14eeefda8ceca99fd5410fd27179068f43a044d6951e63a38d02e5efefd` |
| `relationship-delete-nullable-client-negative-70d41abf` | `eda269bd70b27ab0ae2bb2c65fcc0381ecc7dcd208d7035e604d50dae17a2e7f` |
| `relationship-delete-nullable-erasure-d28457d8` | `259e845d52a7b01f725679525a029a518df9dee3cd13015c436ac92cc15b30af` |
| `relationship-delete-grouped-unaffected-d3c58c59` | `1448d95703c3850c94d53dac56dcb884e0394b8b16f11b74a9b19dbf8ae1ace3` |
| `relationship-delete-grouped-collision-9bde3297` | `b600b7b88e00fb824c3f14155078b2147b51aefedd962d54c9e90413e3c3b26f` |
| `relationship-delete-grouped-negative-525e761f` | `3a520fa5f436462f4421e211de58681f108ac2b56f0010eb7d075014928744e7` |

## Retained boundaries and diagnostic history

The smallest actual complete incoming-callback/standard-container repro remains
selectable as `null-step-research`, outside the default cohort. At clean
`c86289346`, compilation succeeded but ordinary CBMC reached 90 seconds without
an admitted theorem. No larger cyclic/full-graph rerun or cap increase followed.
A first grouped pilot at `670c2e80c` reached a proof-only bulk-equality `memcmp`
unwind boundary; scalar field observations removed that incidental witness
operation while preserving all target bodies and the global unwind cap.

Deductive pilots at `5c27abb1447b0b64ec37ddbd56e12899bca9560e` and
`1b97b2f0c2141fe321eea6d26b0f16994d52b206` had actual translation/prover exits
0/0 with respectively 33 goals/74 proved leaves and 35 goals/76 proved leaves,
but their wrappers refused the then-unclassified generated Why3 cache. They
remain historical diagnostics, never fresh qualified receipts. Superseded
branch pilots live only in Git history. The current checked u8 injection lemma,
closed cache admission and exact source were qualified in the fresh original
cohort above; the earlier wrapper refusals remain historical.

Open composition includes outer frontier/cursor/termination induction, arbitrary
Graph/reverse-index completeness, general Cascade/Restrict transition closure,
final intent filtering, complete sorted-group enumeration from a real planner,
author preview/clear purity and projection correspondence for arbitrary owners,
backend/allocator/Store/provider ownership and IC rollback. No journal,
multimessage migration or product runtime overhead was added.
