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
closed cache admission and exact current source require a fresh cohort.

Open composition includes outer frontier/cursor/termination induction, arbitrary
Graph/reverse-index completeness, general Cascade/Restrict transition closure,
final intent filtering, complete sorted-group enumeration from a real planner,
author preview/clear purity and projection correspondence for arbitrary owners,
backend/allocator/Store/provider ownership and IC rollback. No journal,
multimessage migration or product runtime overhead was added.
